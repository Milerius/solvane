mod roster;

use super::*;

const REGISTER: &str = "POST /api/auth/register";
const LOGIN: &str = "POST /api/auth/login";
const LOGOUT: &str = "POST /api/auth/logout";
const REALMS: &str = "GET /api/realms";
const SELECT: &str = "POST /api/auth/realm";

fn signup() -> Value {
    json!({"username":"Mira_7", "email":"mira@example.org", "password":"sun spots"})
}

#[tokio::test]
async fn registration_without_a_valid_guest_starts_a_separate_account() -> TestResult {
    let app = crate::routes();
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    let malformed = "Authorization: Bearer invalid\r\n";
    let created = request(&app, REGISTER, malformed, &signup(), 200).await?;
    assert_ne!(created.body["account_id"], guest.body["account_id"]);
    assert_eq!(created.body["characters"], json!([]));
    let other = json!({"username":"Second","password":"password"});
    let header = created.authorization()?;
    let second = request(&app, REGISTER, &header, &other, 200).await?;
    assert_ne!(created.body["account_id"], second.body["account_id"]);
    assert_eq!(second.body.get("email"), Some(&Value::Null));
    let session = request(&app, SESSION, &header, &Value::Null, 200).await?;
    assert_eq!(session.body, created.body);
    Ok(())
}

#[tokio::test]
async fn legacy_epoch_zero_expires_and_is_revoked_alongside_v2() -> TestResult {
    let app = crate::routes();
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    // Signed separately with the test server key for account 1.
    let token = "AQAAAAAAAAAB__________8VHuX80CPKFjFn8PPM7hSMHW9fQMjcwSm1Gwz_MQSb_Q";
    let expired = "AQAAAAAAAAABAAAAAAAAAAWHAJhZZYG4vqurtNY3diART4dLPGFYJFtezjq9DiL3uA";
    let header = format!("Authorization: Bearer {token}\r\n");
    let stale = format!("Authorization: Bearer {expired}\r\n");
    request(&app, SESSION, &stale, &Value::Null, 401).await?;
    let old = request(&app, SESSION, &header, &Value::Null, 200).await?;
    assert_eq!(old.body["account_id"], guest.body["account_id"]);
    request(&app, LOGOUT, &guest.authorization()?, &Value::Null, 200).await?;
    request(&app, SESSION, &header, &Value::Null, 401).await?;
    request(&app, REALMS, &header, &Value::Null, 401).await?;
    Ok(())
}

#[tokio::test]
async fn revoked_authorization_cannot_downgrade_to_anonymous_world_socket() -> TestResult {
    use tokio_tungstenite::{
        client_async,
        tungstenite::{Error, client::IntoClientRequest},
    };
    let app = crate::routes();
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    request(&app, LOGOUT, &guest.authorization()?, &Value::Null, 200).await?;
    let token = guest.body["session_token"]
        .as_str()
        .ok_or("no session token")?;
    let (client, server) = duplex(8192);
    let listener = tokio::spawn(async move { axum::serve(Loopback(Some(server)), app).await });
    let mut req = "ws://localhost/ws/world".into_client_request()?;
    req.headers_mut()
        .insert(header::AUTHORIZATION, format!("Bearer {token}").parse()?);
    let result = client_async(req, client).await;
    listener.abort();
    assert!(
        matches!(result, Err(Error::Http(reply)) if reply.status() == StatusCode::UNAUTHORIZED)
    );
    Ok(())
}

#[tokio::test]
async fn password_sessions_survive_restart_and_logout_rejects_all_old_tokens() -> TestResult {
    use tokio_tungstenite::tungstenite::Error;
    let dir = TestDir::create()?;
    let registered = request(&dir.app()?, REGISTER, "", &signup(), 200).await?;
    assert_eq!(registered.body["is_guest"], false);
    assert_eq!(registered.body["username"], "Mira_7");
    assert_eq!(registered.body["email"], "mira@example.org");
    assert_eq!(registered.body.get("preferred_realm"), Some(&Value::Null));
    assert!(!registered.body.to_string().contains("password"));
    let app = dir.app()?;
    let header = registered.authorization()?;
    let session = request(&app, SESSION, &header, &Value::Null, 200).await?;
    assert_eq!(session.body, registered.body);
    let mut credentials = json!({"identifier":"MIRA_7", "password":"bad password"});
    request(&app, LOGIN, "", &credentials, 401).await?;
    credentials["password"] = json!("sun spots");
    let login = request(&app, LOGIN, "", &credentials, 200).await?;
    assert_eq!(login.body["account_id"], registered.body["account_id"]);
    assert!(!login.body.to_string().contains("password"));
    let logout = request(&app, LOGOUT, &header, &Value::Null, 200).await?;
    assert_eq!(logout.body, json!({"logged_out": true}));
    request(&app, LOGOUT, &header, &Value::Null, 401).await?;
    request(&app, SESSION, &login.authorization()?, &Value::Null, 401).await?;
    let app = dir.app()?;
    request(&app, SESSION, &header, &Value::Null, 401).await?;
    let Err(err) = bound_socket(app.clone(), &registered).await else {
        return Err("revoked session accepted".into());
    };
    assert!(
        matches!(err.downcast_ref::<Error>(), Some(Error::Http(reply))
        if reply.status() == StatusCode::UNAUTHORIZED)
    );
    credentials["identifier"] = json!("MIRA@EXAMPLE.ORG");
    let fresh = request(&app, LOGIN, "", &credentials, 200).await?;
    assert_eq!(fresh.body["account_id"], registered.body["account_id"]);
    request(&app, SESSION, &fresh.authorization()?, &Value::Null, 200).await?;
    let (mut socket, listener) = bound_socket(app, &fresh).await?;
    socket.close(None).await?;
    listener.abort();
    Ok(())
}

#[tokio::test]
async fn guest_upgrade_preserves_earned_rewards_and_rejects_reuse() -> TestResult {
    let auth = Arc::new(Auth::in_memory());
    let app = crate::routes_with_auth(auth.clone());
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    auth.accounts
        .db
        .award_party(vec![(CharId(1), AccountId(1))], 120, 45, RegionId::Solmere)
        .await?;
    let header = guest.authorization()?;
    let before = request(&app, SESSION, &header, &Value::Null, 200).await?;
    let upgraded = request(&app, REGISTER, &header, &signup(), 200).await?;
    assert_eq!(upgraded.body["account_id"], guest.body["account_id"]);
    assert_eq!(upgraded.body["is_guest"], false);
    assert_eq!(upgraded.body["characters"], before.body["characters"]);
    assert_eq!(upgraded.body["characters"][0]["kamas"], 45);
    request(&app, SESSION, &upgraded.authorization()?, &Value::Null, 200).await?;
    request(&app, SESSION, &header, &Value::Null, 401).await?;
    request(&app, GUEST, "", &guest.body, 401).await?;
    let mut duplicate = signup();
    duplicate["username"] = json!("mira_7");
    duplicate["email"] = Value::Null;
    request(&app, REGISTER, "", &duplicate, 409).await?;
    duplicate["username"] = json!("other");
    duplicate["email"] = json!("MIRA@example.org");
    request(&app, REGISTER, "", &duplicate, 409).await?;
    Ok(())
}

#[tokio::test]
async fn logout_between_verification_and_character_save_prevents_the_write() -> TestResult {
    let auth = Arc::new(Auth::in_memory());
    let app = crate::routes_with_auth(auth.clone());
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    let token = guest.body["session_token"]
        .as_str()
        .ok_or("missing token")?;
    let mut headers = HeaderMap::new();
    headers.insert(header::AUTHORIZATION, format!("Bearer {token}").parse()?);
    let body = json!({"char_id":1, "name":"Lost", "appearance_bytes":LOOK});
    // A verified token may wait behind a logout for the same owner.
    let guard = auth.edit_lock(AccountId(1)).lock().await;
    let (edit, epoch) = tokio::join!(
        biased;
        character(State(auth.clone()), headers, Method::PUT, Ok(Json(body))),
        async {
            let epoch = auth.accounts.db.revoke_sessions(AccountId(1)).await;
            drop(guard);
            epoch
        }
    );
    assert_eq!(epoch, Ok(1));
    assert_eq!(edit.err(), Some(INVALID_SESSION));
    let saved = auth.accounts.db.active_character(AccountId(1)).await?;
    assert_eq!(saved.name, "Guest");
    Ok(())
}

#[tokio::test]
async fn logout_disables_guest_recovery_and_retry_cookies() -> TestResult {
    let app = crate::routes();
    let body = json!({"request_id":123});
    let guest = request(&app, GUEST, "", &body, 200).await?;
    let header = guest.authorization()?;
    let cookie = guest.cookie.split_once(';').ok_or("missing cookie")?.0;
    request(&app, LOGOUT, &header, &Value::Null, 200).await?;
    for route in [SESSION, CHAT, SEND, CREATE, CRAFT, SELECT] {
        request(&app, route, &header, &body, 401).await?;
    }
    request(&app, GUEST, "", &guest.body, 401).await?;
    let retry = request(&app, GUEST, &format!("Cookie: {cookie}\r\n"), &body, 200).await?;
    assert_ne!(retry.body["account_id"], guest.body["account_id"]);
    Ok(())
}

#[tokio::test]
async fn realm_selection_is_durable_and_retries_reuse_the_same_starter() -> TestResult {
    let dir = TestDir::create()?;
    let app = dir.app()?;
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    let header = guest.authorization()?;
    let select = json!({"realm_id":"vespera"});
    request(&app, SELECT, "", &select, 401).await?;
    request(&app, SELECT, &header, &json!({"realm_id":"fake"}), 400).await?;
    let listing = request(&app, REALMS, "", &Value::Null, 200).await?.body;
    assert_eq!(listing["realms"].as_array().ok_or("no directory")?.len(), 3);
    assert_eq!(listing["realms"][0]["your_characters"], 0);
    assert_eq!(listing["realms"][0]["recommended"], true);
    assert_eq!(listing["realms"][1]["ruleset"], "pioneer");
    assert_eq!(listing["realms"][2]["desc_key"], "realm_kaelis_desc");
    let (first, retry) = tokio::join!(
        request(&app, SELECT, &header, &select, 200),
        request(&app, SELECT, &header, &select, 200)
    );
    let chosen = first?.body;
    assert_eq!(chosen, retry?.body);
    assert_eq!(chosen["preferred_realm"], "vespera");
    assert_eq!(chosen["active_char_id"], 2);
    assert_eq!(chosen["characters"][1]["realm_id"], "vespera");
    assert_eq!(
        chosen["characters"][1]["appearance_bytes"][0],
        ClassId::AEGISWARDEN.0
    );
    let app = dir.app()?;
    let repeated = request(&app, SELECT, &header, &select, 200).await?.body;
    assert_eq!(chosen, repeated);
    let listing = request(&app, REALMS, &header, &Value::Null, 200)
        .await?
        .body;
    assert_eq!(listing["selected_realm"], "vespera");
    assert_eq!(listing["realms"][0]["your_characters"], 1);
    assert_eq!(listing["realms"][1]["your_characters"], 1);
    assert_eq!(listing["realms"][2]["your_characters"], 0);
    let back = request(&app, SELECT, &header, &json!({"realm_id":"orelia"}), 200).await?;
    assert_eq!(back.body["active_char_id"], 1);
    let (mut socket, listener) = bound_socket(app.clone(), &guest).await?;
    verify_saved_join(&mut socket, "Guest", [1, 1, 0, 0]).await?;
    let live = request(&app, REALMS, "", &Value::Null, 200).await?.body;
    assert_eq!(live["realms"][0]["online_count"], 1);
    assert_eq!(live["realms"][1]["online_count"], 0);
    socket.close(None).await?;
    listener.abort();
    Ok(())
}

#[tokio::test]
async fn a_new_account_can_enter_kaelis_and_its_live_count_stays_local() -> TestResult {
    let app = crate::routes();
    let account = request(&app, REGISTER, "", &signup(), 200).await?;
    let header = account.authorization()?;
    let selected = request(&app, SELECT, &header, &json!({"realm_id":"kaelis"}), 200).await?;
    assert_eq!(selected.body["active_char_id"], 1);
    assert!(selected.body.get("password_hash").is_none());
    let (mut socket, listener) = bound_socket(app.clone(), &account).await?;
    verify_saved_join(&mut socket, "Mira_7", [1, 1, 0, 0]).await?;
    let live = request(&app, REALMS, &header, &Value::Null, 200)
        .await?
        .body;
    assert_eq!(live["realms"][0]["online_count"], 0);
    assert_eq!(live["realms"][2]["online_count"], 1);
    assert_eq!(live["realms"][2]["population"], "low");
    assert_eq!(live["realms"][2]["your_characters"], 1);
    let create = json!({"request_id":7,"name":"Hero","appearance_bytes":LOOK});
    let extra = request(&app, CREATE, &header, &create, 200).await?;
    assert_eq!(extra.body["realm_id"], "kaelis");
    socket.close(None).await?;
    listener.abort();
    Ok(())
}

#[tokio::test]
async fn empty_realm_selection_survives_reload_and_creation_uses_the_preference() -> TestResult {
    let dir = TestDir::create()?;
    let app = dir.app()?;
    let account = request(&app, REGISTER, "", &signup(), 200).await?;
    let header = account.authorization()?;
    let malformed = json!({"realm_id":"vespera","create_starter":"false"});
    request(&app, SELECT, &header, &malformed, 400).await?;
    let select = json!({"realm_id":"vespera","create_starter":false});
    let empty = request(&app, SELECT, &header, &select, 200).await?.body;
    assert_eq!(empty["preferred_realm"], "vespera");
    assert_eq!(empty["characters"], json!([]));
    assert_eq!(empty.get("active_char_id"), Some(&Value::Null));
    assert_eq!(empty["active_char_by_realm"], json!({}));
    assert_eq!(empty["max_characters_per_realm"], 5);
    let app = dir.app()?;
    assert_eq!(
        request(&app, SESSION, &header, &Value::Null, 200)
            .await?
            .body,
        empty
    );
    let create = json!({"request_id":1,"name":"Lune","appearance_bytes":LOOK});
    let hero = request(&app, CREATE, &header, &create, 200).await?.body;
    assert_eq!(hero["realm_id"], "vespera");
    let chosen = request(&app, SELECT, &header, &select, 200).await?.body;
    assert_eq!(chosen["active_char_id"], hero["char_id"]);
    assert_eq!(chosen["active_char_by_realm"]["vespera"], hero["char_id"]);
    assert_eq!(chosen["characters"], json!([hero]));
    Ok(())
}

#[tokio::test]
async fn explicit_realms_allow_five_heroes_each_and_retries_at_capacity() -> TestResult {
    let app = crate::routes();
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    let header = guest.authorization()?;
    let mut create =
        json!({"realm_id":"fake","request_id":1,"name":"Hero 1","appearance_bytes":LOOK});
    assert_eq!(
        request(&app, CREATE, &header, &create, 400).await?.body,
        "unknown_realm"
    );
    for realm in ["vespera", "kaelis"] {
        create["realm_id"] = json!(realm);
        let first = request(&app, CREATE, &header, &create, 200).await?.body;
        assert_eq!(first["realm_id"], realm);
        assert_eq!(first["appearance_bytes"], json!(LOOK));
        let mut next = create.clone();
        for key in 2..=6 {
            next["request_id"] = json!(key);
            next["name"] = json!(format!("Hero {key}"));
            if key == 6 {
                assert_eq!(
                    request(&app, CREATE, &header, &next, 409).await?.body,
                    "roster_full"
                );
            } else {
                let hero = request(&app, CREATE, &header, &next, 200).await?;
                assert_eq!(hero.body["realm_id"], realm);
            }
        }
        assert_eq!(
            request(&app, CREATE, &header, &create, 200).await?.body,
            first
        );
    }
    let saved = request(&app, SESSION, &header, &Value::Null, 200)
        .await?
        .body;
    assert_eq!(saved["active_char_id"], 1);
    assert_eq!(
        saved["active_char_by_realm"],
        json!({"orelia":1,"vespera":6,"kaelis":11})
    );
    let listing = request(&app, REALMS, &header, &Value::Null, 200)
        .await?
        .body;
    assert_eq!(listing["realms"][1]["your_characters"], 5);
    assert_eq!(listing["realms"][2]["your_characters"], 5);
    Ok(())
}
