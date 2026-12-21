//! Admission and identity failures must not downgrade authorization or write state.
use super::*;
use auth::crypto::{base64url_encode, sha256};
use kernel::AccountId;
use tokio::sync::mpsc;

const REGISTER: &str = "POST /api/auth/register";
const RESET: &str = "POST /api/auth/reset-password";

#[tokio::test]
async fn upgrade_rechecks_a_logout_committed_after_middleware_authorization() -> TestResult {
    use tokio_tungstenite::tungstenite::Error;
    let auth = Arc::new(Auth::in_memory());
    let app = crate::routes_with_auth(auth.clone());
    let guest = request(&app, GUEST, "", &json!({}), 200).await?;
    let token = guest.body["session_token"].as_str().ok_or("no session")?;
    let account = auth.verify(token).await.map_err(|_| "invalid guest")?;
    auth.accounts.db.revoke_sessions(account.id).await?;
    // Enter at the upgrade handler to exercise the second epoch fence.
    let (tx, mut rx) = mpsc::channel(1);
    let app = Router::new()
        .route("/ws/world", axum::routing::get(crate::world_ws::upgrade))
        .with_state((tx, auth));
    let Err(error) = bound_socket(app, &guest).await else {
        return Err("revoked session was admitted".into());
    };
    assert!(
        matches!(error.downcast_ref::<Error>(), Some(Error::Http(r)) if r.status()==StatusCode::UNAUTHORIZED)
    );
    assert!(rx.try_recv().is_err());
    Ok(())
}

#[test]
fn identity_timestamps_and_conflicts_stay_in_the_storage_and_wire_domains() {
    use std::time::{Duration, UNIX_EPOCH};
    assert_eq!(
        timestamp_ms(UNIX_EPOCH - Duration::from_nanos(1)),
        Err(UNAVAILABLE)
    );
    assert_eq!(
        timestamp_ms(UNIX_EPOCH + Duration::from_micros(1_234_567)),
        Ok(1234)
    );
    if let Some(after) = UNIX_EPOCH.checked_add(Duration::from_millis(1 << 63)) {
        assert_eq!(timestamp_ms(after), Err(UNAVAILABLE));
    }
    for (error, key) in [
        (
            StoreError::AccountAlreadyRegistered,
            "account_already_registered",
        ),
        (StoreError::RewardOverflow, "reward_overflow"),
    ] {
        assert_eq!(store_error(error), (StatusCode::CONFLICT, key));
    }
}

#[tokio::test]
async fn post_verification_revocation_rejects_registration_and_password_login() -> TestResult {
    let auth = Arc::new(Auth::in_memory());
    let app = crate::routes_with_auth(auth.clone());
    let signup = json!({"username":"Warden","password":"testing-only-1"});
    let account = request(&app, REGISTER, "", &signup, 200).await?;
    let token = account.body["session_token"].as_str().ok_or("no session")?;
    let (id, epoch) = auth
        .accounts
        .db
        .authenticate_session("Warden".into(), "testing-only-1".into())
        .await?;
    auth.verify(token).await.map_err(|_| "not authorized")?;
    let new_epoch = auth.accounts.db.revoke_sessions(id).await?;
    assert_eq!(auth.account_at(id, epoch).await, Err(INVALID_SESSION));
    assert_eq!(
        auth.account_at(id, new_epoch)
            .await
            .map_err(|_| "wrong epoch")?
            .id,
        id
    );
    let mut headers = HeaderMap::new();
    headers.insert(header::AUTHORIZATION, format!("Bearer {token}").parse()?);
    let body = json!({"username":"NewHero","password":"testing-only-2"});
    let reply = identity::register(State(auth.clone()), headers, Ok(Json(body))).await;
    assert_eq!(reply.unwrap_err(), INVALID_SESSION);
    assert_eq!(auth.accounts.db.session_epoch(id).await?, new_epoch);
    let expired = SessionSigner::new(sha256(b"test-only")).mint(id, 1);
    let header = format!("Authorization: Bearer {expired}\r\n");
    for uri in ["GET /api/spells", "GET /health", "GET /api/realms"] {
        request(&app, uri, &header, &Value::Null, 401).await?;
    }
    Ok(())
}

#[tokio::test]
async fn malformed_bearers_guest_recovery_and_failed_reset_cannot_change_credentials() -> TestResult
{
    let auth = Arc::new(Auth::in_memory());
    let app = crate::routes_with_auth(auth.clone());
    request(&app, GUEST, "", &json!(["not an object"]), 400).await?;
    let mut signup = json!({"username":"Warden","password":"testing-only-1","email":42});
    for email in [json!(false), json!("not a mail address")] {
        signup["email"] = email;
        let failure = request(&app, REGISTER, "", &signup, 400).await?;
        assert_eq!(failure.body, "invalid_email");
    }
    signup["email"] = Value::Null;
    let registered = request(&app, REGISTER, "", &signup, 200).await?;
    let header = registered.authorization()?;
    request(&app, GUEST, "", &registered.body, 401).await?;
    for value in ["Basic xyz", "Bearer a b", "Bearer a,b", "Bearer"] {
        let invalid = format!("Authorization: {value}\r\n");
        request(&app, SESSION, &invalid, &Value::Null, 401).await?;
    }
    let body = json!({"current_password": "testing-only-1","new_password":"x"});
    let weak = request(&app, RESET, &header, &body, 400).await?;
    assert_eq!(weak.body, "weak_password");
    let wrong = json!({"current_password":"no match", "new_password":"testing-only-2"});
    request(&app, RESET, &header, &wrong, 401).await?;
    assert_eq!(
        request(&app, SESSION, &header, &Value::Null, 200)
            .await?
            .body,
        registered.body
    );
    let account = AccountId(registered.body["account_id"].as_u64().ok_or("no owner")?);
    assert_eq!(auth.accounts.db.session_epoch(account).await?, 0);
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn login_budget_applies_before_password_work_and_logout_remains_independent() -> TestResult {
    let auth = Arc::new(Auth::in_memory());
    let app = crate::routes_with_auth(auth.clone());
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    for _ in 0..16 {
        assert!(auth.accounts.runtime.login(" SAGE ").is_ok());
    }
    let body = json!({"identifier":"sage", "password":"testing-only"});
    let reply = request(&app, "POST /api/auth/login", "", &body, 429).await?;
    assert_eq!(reply.body, "rate_limited");
    request(
        &app,
        "POST /api/auth/logout",
        &guest.authorization()?,
        &Value::Null,
        200,
    )
    .await?;
    Ok(())
}

#[tokio::test]
async fn missing_account_and_writer_failure_are_distinct_from_anonymous_requests() -> TestResult {
    let auth = Arc::new(Auth::in_memory());
    let app = crate::routes_with_auth(auth.clone());
    let token = SessionSigner::new(sha256(b"test-only")).mint(AccountId(999), u64::MAX);
    let header = format!("Authorization: Bearer {token}\r\n");
    request(&app, "GET /api/spells", &header, &Value::Null, 401).await?;
    let body = json!({"request_id":101});
    let guest = request(&app, GUEST, "", &body, 200).await?;
    let cookie = guest.cookie.split(';').next().ok_or("cookie required")?;
    auth.accounts.db.clone().close().await?;
    request(
        &app,
        "GET /api/auth/providers",
        &guest.authorization()?,
        &Value::Null,
        503,
    )
    .await?;
    let error = request(&app, GUEST, &format!("Cookie: {cookie}\r\n"), &body, 503).await?;
    assert_eq!(error.body, "accounts_unavailable");
    Ok(())
}

#[tokio::test]
async fn malformed_equipment_commands_are_rejected_without_changing_the_sheet() -> TestResult {
    let app = crate::routes();
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    let header = guest.authorization()?;
    let equip = "POST /api/character/equip";
    for body in [
        json!({"char_id":1,"character_id":1,"slot":"weapon","item_id":null}),
        json!({"character_id":1,"slot":"weapon"}),
        json!({"character_id":1,"slot":"weapon","item_id":99}),
        json!({"character_id":1,"slot":"weapon","item_id":null,"expected_version":"-1"}),
        json!({"character_id":1,"slot":"weapon","item_id":null,"request_id":"0"}),
        json!({"character_id":1,"slot":"weapon","item_id":null,"is_admin":true}),
    ] {
        request(&app, equip, &header, &body, 400).await?;
    }
    let body = json!({"character_id":1,"slot":"weapon","item_id":null,"request_id":"1"});
    request(&app, equip, &header, &body, 409).await?;
    request(
        &app,
        "POST /api/character/equip/preview",
        &header,
        &body,
        400,
    )
    .await?;
    assert_eq!(
        request(&app, SESSION, &header, &Value::Null, 200)
            .await?
            .body,
        guest.body
    );
    request(&app, "GET /api/dungeons", &header, &Value::Null, 200).await?;
    request(&app, "GET /api/locales/zz.json", "", &Value::Null, 404).await?;
    let claim = json!({"character_id":999,"achievement_id":"solmere"});
    request(&app, "POST /api/achievements/claim", &header, &claim, 404).await?;
    Ok(())
}

#[tokio::test]
async fn malformed_roster_requests_require_a_live_session_and_leave_the_roster_intact() -> TestResult
{
    let app = crate::routes();
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    let header = guest.authorization()?;
    for route in [
        CREATE,
        EDIT,
        "POST /api/character/select",
        "POST /api/character/delete",
    ] {
        request(&app, route, "", &Value::Null, 401).await?;
        let rejected = request(&app, route, &header, &Value::Null, 400).await?;
        assert_eq!(rejected.body, "invalid_character_request");
    }
    let unchanged = request(&app, SESSION, &header, &Value::Null, 200).await?;
    assert_eq!(unchanged.body, guest.body);
    Ok(())
}

#[tokio::test]
async fn a_receipt_response_retains_its_committed_sheet_if_a_second_transaction_wins_the_read()
-> TestResult {
    let auth = Auth::in_memory();
    let db = &auth.accounts.db;
    let (a, id) = db.create_guest(1, "Aster".into(), [0; 12], None).await?;
    let before = db.character_sheet(a, id).await?;
    db.story_action(a, id, |hero| {
        hero.processed_txs.push("next_receipt".into());
        hero.kamas += 20;
        Ok(())
    })
    .await?;
    let after = db.character_sheet(a, id).await?;
    assert_ne!(before.processed_txs, after.processed_txs);
    for expected in [before, after] {
        let response = auth
            .sheet(a, &expected)
            .await
            .map_err(|_| "missing sheet")?;
        assert_eq!(response["kamas"], expected.kamas);
    }
    db.clone().close().await?;
    Ok(())
}

#[tokio::test]
async fn room_commands_fail_closed_on_overload_canceled_receipt_and_epoch_mismatch() -> TestResult {
    let db = DbReactor::in_memory()?;
    let seed = base64url_encode(&sha256(b"mock production key"));
    let auth = Arc::new(Auth::configured(
        Accounts::new(db.clone()),
        keys::Keys::configure(Some("prod"), None, Some(&seed), None)?,
        None,
        None,
    ));
    let (tx, mut rx) = mpsc::channel(1);
    let app = crate::router(auth, tx.clone());
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    let header = guest.authorization()?;
    db.story_action(AccountId(1), CharId(1), |hero| {
        hero.level = 5;
        Ok(())
    })
    .await?;
    let craft = json!({"character_id":1,"recipe_id":"tonic_sundew","station_id":0});
    let stats = json!({"character_id":1,"stat":"initiative","points":1});
    let text = json!({"text":"the north gate"});
    let routes = [
        (CRAFT, &craft),
        (SEND, &text),
        ("POST /api/character/stats", &stats),
        ("GET /api/realms", &Value::Null),
    ];
    tx.try_send(Event::Leave(100))?;
    for (path, body) in routes {
        request(&app, path, &header, body, 503).await?;
    }
    assert!(matches!(rx.try_recv(), Ok(Event::Leave(100))));
    for (path, body) in routes {
        let (reply, ()) = tokio::join!(request(&app, path, &header, body, 503), async {
            drop(rx.recv().await);
        });
        reply?;
    }
    let (failure, ()) = tokio::join!(request(&app, CRAFT, &header, &craft, 401), async {
        let Some(Event::Craft { reply, .. }) = rx.recv().await else {
            panic!("expected craft")
        };
        assert!(reply.send(Err("invalid_session")).is_ok());
    });
    assert_eq!(failure?.body, "invalid_session");
    assert_eq!(
        request(&app, CHAT, &header, &Value::Null, 200).await?.body,
        json!([])
    );
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn realm_population_thresholds_derive_from_per_realm_counts() -> TestResult {
    let (tx, mut rx) = mpsc::channel(1);
    let app = crate::router(Arc::new(Auth::in_memory()), tx);
    let (reply, ()) = tokio::join!(
        request(&app, "GET /api/realms", "", &Value::Null, 200),
        async {
            let Some(Event::Bots(None, reply)) = rx.recv().await else {
                panic!("directory request")
            };
            assert!(
                reply
                    .send(Crowd {
                        count: 0,
                        total_online: 128,
                        server_tick_us: 0,
                        online_by_realm: [("orelia", 31), ("vespera", 17), ("kaelis", 80)]
                            .into_iter()
                            .collect()
                    })
                    .is_ok()
            );
        }
    );
    let rows = reply?.body;
    assert_eq!(rows["realms"][0]["population"], "low");
    assert_eq!(rows["realms"][2]["population"], "high");
    let (reply, ()) = tokio::join!(
        request(&app, "GET /api/realms", "", &Value::Null, 200),
        async {
            let Some(Event::Bots(None, reply)) = rx.recv().await else {
                panic!("directory request")
            };
            assert!(
                reply
                    .send(Crowd {
                        count: 0,
                        total_online: 111,
                        server_tick_us: 0,
                        online_by_realm: [("orelia", 32), ("vespera", 79)].into_iter().collect()
                    })
                    .is_ok()
            );
        }
    );
    let rows = reply?.body;
    assert_eq!(rows["realms"][0]["population"], "medium");
    assert_eq!(rows["realms"][1]["population"], "medium");
    Ok(())
}
