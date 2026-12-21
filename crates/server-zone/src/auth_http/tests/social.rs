use super::*;
use auth::crypto::base64url_encode;
use ring::{
    rand::SystemRandom,
    signature::{ECDSA_P256_SHA256_FIXED_SIGNING, EcdsaKeyPair, KeyPair},
};
use serde_json::json;

const LOGIN: &str = "POST /api/auth/privy";
const LINK: &str = "POST /api/auth/link";
const PROVIDERS: &str = "GET /api/auth/providers";
const APP: &str = "solvane-test";

struct Issuer(EcdsaKeyPair);

impl Issuer {
    fn new() -> Self {
        let rng = SystemRandom::new();
        let alg = &ECDSA_P256_SHA256_FIXED_SIGNING;
        let key = EcdsaKeyPair::generate_pkcs8(alg, &rng).unwrap();
        Self(EcdsaKeyPair::from_pkcs8(alg, key.as_ref(), &rng).unwrap())
    }

    fn jwks(&self, kid: &str) -> String {
        let pk = self.0.public_key().as_ref();
        json!({"keys":[{"kty":"EC","crv":"P-256","kid":kid,"alg":"ES256",
            "x":base64url_encode(&pk[1..33]),"y":base64url_encode(&pk[33..])}]})
        .to_string()
    }

    fn access(&self, kid: &str, user: &str, fields: Value) -> String {
        let header = json!({"kid":kid, "alg":"ES256"});
        let mut claims = json!({"iss":"privy.io","aud":APP,"sub":format!("did:privy:{user}"),
            "sid":"session-1","exp":now().unwrap()+1000});
        let Value::Object(extra) = fields else {
            panic!("JWT fields must be an object")
        };
        claims.as_object_mut().unwrap().extend(extra);
        let encode = |v: Value| base64url_encode(v.to_string().as_bytes());
        let signed = format!("{}.{}", encode(header), encode(claims));
        let sig = self
            .0
            .sign(&SystemRandom::new(), signed.as_bytes())
            .unwrap();
        format!("{signed}.{}", base64url_encode(sig.as_ref()))
    }

    fn app(&self, db: DbReactor) -> io::Result<Router> {
        let mut auth = Auth::new(db, b"test", None);
        auth.privy =
            jwks::Privy::configure(Some(APP.into()), Some(self.jwks("primary")), None, false)?;
        Ok(crate::routes_with_auth(Arc::new(auth)))
    }
}

#[tokio::test]
async fn invalid_persisted_privy_owner_fails_closed_instead_of_provisioning() -> TestResult {
    let dir = TestDir::create()?;
    let db = dir.db()?;
    let issuer = Issuer::new();
    let app = issuer.app(db.clone())?;
    let sql = dir.connection()?;
    sql.execute_batch(
        "PRAGMA foreign_keys=OFF;
        INSERT INTO account_identities(account_id,provider,provider_subject,linked_at_ms)
        VALUES(-1,'privy','did:privy:offline',0);",
    )?;
    let body = json!({"access_token": issuer.access("primary", "offline", json!({}))});
    request(&app, LOGIN, "", &body, 503).await?;
    assert_eq!(
        sql.query_row("SELECT COUNT(*) FROM accounts", [], |row| row
            .get::<_, usize>(0))?,
        0
    );
    sql.execute("DELETE FROM account_identities WHERE account_id=-1", [])?;
    assert_eq!(
        request(&app, LOGIN, "", &body, 200).await?.body["account_id"],
        1
    );
    db.close().await?;
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn only_signed_subjects_spend_their_own_budget_before_provisioning() -> TestResult {
    let (guard, receiver) = tokio::sync::oneshot::channel::<()>();
    let clock = tokio::task::spawn_blocking(move || receiver.blocking_recv());
    let issuer = Issuer::new();
    let db = DbReactor::in_memory()?;
    let app = issuer.app(db.clone())?;
    let access = |user| json!({"access_token":issuer.access("primary",user,json!({}))});
    let forged = json!({"access_token":Issuer::new().access("primary","Mira",json!({}))});
    request(&app, LOGIN, "", &forged, 401).await?;
    // A real token with a bad unsigned hint can consume only its own quota.
    for _ in 0..16 {
        let mut bad = access("Mira");
        bad["provider"] = "steam".into();
        request(&app, LOGIN, "", &bad, 400).await?;
    }
    let limited = request(&app, LOGIN, "", &access("Mira"), 429).await?;
    assert_eq!(limited.body, "rate_limited");
    let other = request(&app, LOGIN, "", &access("mira"), 200).await?;
    assert_eq!(other.body["account_id"], 1);
    tokio::time::advance(std::time::Duration::from_secs(2)).await;
    let renewed = request(&app, LOGIN, "", &access("Mira"), 200).await?;
    assert_eq!(renewed.body["account_id"], 2);
    drop(guard);
    assert!(clock.await?.is_err());
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn verified_provisioning_is_atomic_and_replays_across_reopen() -> TestResult {
    let dir = TestDir::create()?;
    let issuer = Issuer::new();
    let app = issuer.app(dir.db()?)?;
    let strip = request(&app, PROVIDERS, "", &Value::Null, 200).await?.body;
    assert_eq!(strip["providers"], json!(auth::privy::PROVIDERS));
    assert_eq!(strip["privy_enabled"], true);
    assert_eq!(strip["privy_app_id"], APP);
    assert_eq!(strip["identities"], json!([]));
    let address = format!("0x{}", "Fe".repeat(20));
    let token = issuer.access(
        "primary",
        "mira",
        json!({
            "provider":"discord", "provider_subject":"1234", "wallet_address":address,
            "email":"mira@example.org","email_verified":true,
        }),
    );
    let body = json!({"access_token":token,"provider":"discord","wallet_address":address});
    let (a, b) = tokio::join!(
        request(&app, LOGIN, "", &body, 200),
        request(&app, LOGIN, "", &body, 200)
    );
    let a = a?;
    let b = b?;
    assert_eq!(a.body["account_id"], 1);
    assert_eq!(a.body["is_guest"], false);
    assert_eq!(a.body["account_id"], b.body["account_id"]);
    assert_eq!(a.body["identities"], b.body["identities"]);
    assert_eq!(
        a.body["identities"][0]["provider_subject"],
        "did:privy:mira"
    );
    assert_eq!(a.body["identities"][0]["email"], "mira@example.org");
    assert_eq!(a.body["identities"][1]["provider"], "discord");
    assert_eq!(a.body["wallet_address"], address.to_ascii_lowercase());
    let app = issuer.app(dir.db()?)?;
    let header = a.authorization()?;
    let profile = request(&app, PROVIDERS, &header, &Value::Null, 200)
        .await?
        .body;
    assert_eq!(profile["identities"], a.body["identities"]);
    assert_eq!(profile["wallet_address"], a.body["wallet_address"]);
    assert_eq!(
        request(&app, SESSION, &header, &Value::Null, 200)
            .await?
            .body,
        a.body
    );
    let collision = issuer.access(
        "primary",
        "other",
        json!({"wallet_address":address.to_ascii_lowercase()}),
    );
    request(&app, LOGIN, "", &json!({"access_token":collision}), 409).await?;
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    assert_eq!(guest.body["account_id"], 2);
    request(&app, LINK, &guest.authorization()?, &body, 409).await?;
    request(&app, SESSION, &guest.authorization()?, &Value::Null, 200).await?;
    Ok(())
}

#[tokio::test]
async fn privy_guest_upgrade_fences_old_session_and_link_never_trusts_browser_hints() -> TestResult
{
    let issuer = Issuer::new();
    let app = issuer.app(DbReactor::in_memory()?)?;
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    let header = guest.authorization()?;
    let body = json!({"access_token":issuer.access("primary", "guest", json!({}))});
    request(&app, LINK, "", &body, 401).await?;
    request(&app, LOGIN, "", &json!({"access_token":"invalid"}), 401).await?;
    for (field, hint) in [
        ("provider", "google"),
        ("wallet_address", "invalid"),
        (
            "wallet_address",
            "0x1234567890123456789012345678901234567890",
        ),
    ] {
        let mut forged = body.clone();
        forged[field] = json!(hint);
        request(&app, LINK, &header, &forged, 400).await?;
    }
    let upgraded = request(&app, LOGIN, &header, &body, 200).await?;
    assert_eq!(upgraded.body["account_id"], guest.body["account_id"]);
    assert_eq!(upgraded.body["characters"], guest.body["characters"]);
    assert_eq!(upgraded.body["is_guest"], false);
    request(&app, SESSION, &header, &Value::Null, 401).await?;
    let extra = issuer.access(
        "primary",
        "additional",
        json!({"provider":"apple","provider_subject":"sub"}),
    );
    let proof = json!({"access_token":extra, "provider":"apple"});
    let linked = request(&app, LINK, &upgraded.authorization()?, &proof, 200).await?;
    let login = request(&app, LOGIN, "", &proof, 200).await?;
    assert_eq!(login.body["account_id"], guest.body["account_id"]);
    assert_eq!(login.body["identities"], linked.body["identities"]);
    assert_eq!(login.body["identities"].as_array().unwrap().len(), 3);
    Ok(())
}

#[tokio::test]
async fn disabled_privy_and_insecure_or_incomplete_configuration_fail_closed() -> TestResult {
    let app = crate::routes();
    let strip = request(&app, PROVIDERS, "", &Value::Null, 200).await?.body;
    assert_eq!(strip["privy_enabled"], false);
    assert_eq!(strip["privy_app_id"], Value::Null);
    request(&app, LOGIN, "", &json!({"access_token":"test"}), 503).await?;
    for url in [
        "http://127.0.0.1/",
        "http://example.org",
        "https://foo@example.org",
        "bad",
    ] {
        assert!(jwks::Privy::configure(Some(APP.into()), None, Some(url.into()), true).is_err());
    }
    assert!(jwks::Privy::configure(None, Some("{}".into()), None, false).is_err());
    assert!(jwks::Privy::configure(Some("a/b".into()), None, None, true).is_err());
    assert!(
        jwks::Privy::configure(
            Some(APP.into()),
            Some("{}".into()),
            Some("https://keys.example".into()),
            true
        )
        .is_err()
    );
    assert!(jwks::Privy::configure(Some(APP.into()), None, None, true)?.is_some());
    Ok(())
}

#[tokio::test]
async fn social_collision_rolls_back_the_did_wallet_and_guest_epoch_together() -> TestResult {
    let issuer = Issuer::new();
    let db = DbReactor::in_memory()?;
    let app = issuer.app(db.clone())?;
    let social = json!({"provider":"steam","provider_subject":"subject-01"});
    let first = json!({"access_token":issuer.access("primary", "first", social.clone())});
    request(&app, LOGIN, "", &first, 200).await?;
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    let a = AccountId(guest.body["account_id"].as_u64().ok_or("missing guest")?);
    let header = guest.authorization()?;
    let mut notices = db.revocations();
    let mut fields = social;
    let address = format!("0x{}", "ab".repeat(20));
    fields["wallet_address"] = json!(address);
    let conflict = json!({"access_token":issuer.access("primary", "second", fields)});
    request(&app, LINK, &header, &conflict, 409).await?;
    assert_eq!(db.identities(a).await?, []);
    assert_eq!(db.session_epoch(a).await?, 0);
    assert!(notices.try_recv().is_err());
    let valid = json!({"access_token":issuer.access("primary", "second",
        json!({"wallet_address":address,"provider":"steam","provider_subject":"subject-02"}))});
    let ok = request(&app, LINK, &header, &valid, 200).await?;
    assert_eq!(ok.body["wallet_address"], address);
    assert_eq!(notices.try_recv()?, (a, 1));
    let wrong = json!({"access_token":issuer.access("primary", "second",
        json!({"wallet_address":format!("0x{}", "01".repeat(20))}))});
    request(&app, LINK, &ok.authorization()?, &wrong, 409).await?;
    let links = db.identities(a).await?;
    assert_eq!(links.len(), 2);
    assert_eq!(links[0].wallet_address.as_deref(), Some(address.as_str()));
    let trust = auth::privy::PrivyJwks::parse(APP, issuer.jwks("primary").as_bytes()).unwrap();
    let token = issuer.access("primary", "third", json!({}));
    let signed = trust.verify(&token, None, now().unwrap()).unwrap();
    assert_eq!(
        db.privy_account(signed, Some((a, 0)), 1).await,
        Err(StoreError::UnknownAccount)
    );
    assert_eq!(db.identities(a).await?, links);
    let mut invalid = valid;
    invalid["guest_upgrade"] = json!(true);
    request(&app, LOGIN, &ok.authorization()?, &invalid, 401).await?;
    Ok(())
}

#[tokio::test]
async fn remote_trust_refuses_redirects_failed_responses_and_oversized_documents() -> TestResult {
    let server = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let url = format!("http://{}/jwks", server.local_addr()?);
    let signer = Issuer::new();
    let access = signer.access("k1", "mira", json!({}));
    let responses = [
        ("302 Found\r\nLocation: /forbidden", signer.jwks("k1")),
        ("503 Unavailable", signer.jwks("k1")),
        ("200 OK", " ".repeat(65_537)),
        ("200 OK", "malformed".into()),
    ];
    for (status, data) in responses {
        let verifier =
            jwks::Privy::configure(Some(APP.into()), None, Some(url.clone()), false)?.unwrap();
        let reply = async {
            let (mut client, _) = server.accept().await?;
            let mut input = [0; 1024];
            let _ = client.read(&mut input).await?;
            let head = format!(
                "HTTP/1.1 {status}\r\nConnection: close\r\nContent-Length: {}\r\n\r\n",
                data.len()
            );
            client.write_all(head.as_bytes()).await?;
            client.write_all(data.as_bytes()).await
        };
        let (result, sent) = tokio::join!(verifier.verify(&access, None), reply);
        sent?;
        assert!(matches!(
            result,
            Err((StatusCode::SERVICE_UNAVAILABLE, "privy_unavailable"))
        ));
        assert!(verifier.verify(&access, None).await.is_err());
    }
    Ok(())
}

#[tokio::test]
async fn remote_jwks_is_single_flight_rotates_and_expires_closed() -> TestResult {
    let server = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let url = format!("http://{}/jwks", server.local_addr()?);
    let issuer = Issuer::new();
    let rotated = Issuer::new();
    let responses = [issuer.jwks("k1"), rotated.jwks("k2")];
    let fetches = Arc::new(AtomicU64::default());
    let hits = fetches.clone();
    let listener = tokio::spawn(async move {
        for data in responses {
            let (mut client, _) = server.accept().await.unwrap();
            let mut input = [0; 1024];
            let _ = client.read(&mut input).await.unwrap();
            hits.fetch_add(1, Ordering::Relaxed);
            let http = format!(
                "HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{data}",
                data.len()
            );
            client.write_all(http.as_bytes()).await.unwrap();
        }
    });
    let verifier = jwks::Privy::configure(Some(APP.into()), None, Some(url), false)?.unwrap();
    let first = issuer.access("k1", "mira", json!({}));
    let second = rotated.access("k2", "mira", json!({}));
    let (a, b) = tokio::join!(verifier.verify(&first, None), verifier.verify(&first, None));
    assert!(a.is_ok() && b.is_ok());
    assert!(verifier.verify(&second, None).await.is_err());
    assert_eq!(fetches.load(Ordering::Relaxed), 1);
    tokio::time::pause();
    tokio::time::advance(std::time::Duration::from_secs(31)).await;
    tokio::time::resume();
    assert!(verifier.verify(&second, None).await.is_ok());
    listener.await?;
    assert_eq!(fetches.load(Ordering::Relaxed), 2);
    assert!(verifier.verify(&first, None).await.is_err());
    assert!(verifier.verify(&second, None).await.is_ok());
    tokio::time::pause();
    tokio::time::advance(std::time::Duration::from_secs(601)).await;
    tokio::time::resume();
    assert!(verifier.verify(&second, None).await.is_err());
    Ok(())
}
