use super::support::{Fixture, Result, closed, join};
use auth::crypto::base64url_encode;
use ring::{
    rand::SystemRandom,
    signature::{ECDSA_P256_SHA256_FIXED_SIGNING, EcdsaKeyPair, KeyPair},
};
use serde_json::{Value, json};
use std::time::{SystemTime, UNIX_EPOCH};

const APP: &str = "local-launcher";
const PROVIDERS: &str = "/api/auth/providers";
const LOGIN: &str = "/api/auth/privy";
const LINK: &str = "/api/auth/link";

struct Issuer(EcdsaKeyPair);

impl Issuer {
    fn new() -> Result<Self> {
        let rng = SystemRandom::new();
        let kind = &ECDSA_P256_SHA256_FIXED_SIGNING;
        let key = EcdsaKeyPair::generate_pkcs8(kind, &rng).map_err(|_| "fixture key")?;
        Ok(Self(
            EcdsaKeyPair::from_pkcs8(kind, key.as_ref(), &rng).map_err(|_| "signer")?,
        ))
    }

    fn jwks(&self) -> String {
        let point = self.0.public_key().as_ref();
        json!({"keys":[{"alg":"ES256","kid":"primary","kty":"EC","crv":"P-256",
            "x":base64url_encode(&point[1..33]),"y":base64url_encode(&point[33..])}]})
        .to_string()
    }

    fn token(&self, user: &str, links: Option<Value>) -> Result<String> {
        let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
        let header = json!({"kid":"primary","alg":"ES256","typ":"JWT"});
        let mut claims = json!({"iss":"privy.io","iat":now,"nbf":now,"exp":now+300,
            "sub":format!("did:privy:{user}"),"aud":APP,"sid":"session-1"});
        if let Some(links) = links {
            claims["linked_accounts"] = json!(links.to_string());
        }
        let encode = |v: Value| base64url_encode(v.to_string().as_bytes());
        let signed = format!("{}.{}", encode(header), encode(claims));
        let raw = self
            .0
            .sign(&SystemRandom::new(), signed.as_bytes())
            .map_err(|_| "fixture signature")?;
        Ok(format!("{signed}.{}", base64url_encode(raw.as_ref())))
    }
}

#[tokio::test]
async fn signed_launcher_profile_upgrades_live_guest_and_links_all_six_providers() -> Result {
    let fixture = Fixture::new()?;
    let issuer = Issuer::new()?;
    let jwks = issuer.jwks();
    let settings = [
        ("PRIVY_APP_ID", APP),
        ("SOLVANE_PRIVY_JWKS_JSON", jwks.as_str()),
        ("PRIVY_APP_SECRET", "private_setting_never_serve"),
    ];
    let server = fixture.start_with(true, &settings)?;
    let strip = server.json(PROVIDERS, "", None).await?;
    assert_eq!(strip["privy_enabled"], true);
    assert_eq!(strip["privy_app_id"], APP);
    assert_eq!(strip["dev_mode"], false);
    assert!(!strip.to_string().contains("private_setting_never_serve"));
    let guest = server.guest().await?;
    let mut socket = server.socket(&guest).await?;
    join(&mut socket).await?;
    let mut links = vec![json!({"type":"email","address":"mira@example.org"})];
    for provider in auth::privy::PROVIDERS {
        assert_eq!(strip[provider], true);
        links
            .push(json!({"type":format!("{provider}_oauth"),"subject":format!("user-{provider}")}));
    }
    let wallet = format!("0x{}", "Fe".repeat(20));
    links.push(json!({"type":"wallet","chain_type":"ethereum","wallet_client_type":"privy","address":wallet}));
    let claims = json!({"access_token":issuer.token("mira",None)?,
        "identity_token":issuer.token("mira",Some(json!(links)))?,
        "guest_upgrade":true,"provider":"steam","wallet_address":wallet});
    let upgraded = server.json(LOGIN, &guest, Some(claims)).await?;
    closed(&mut socket).await?;
    assert_eq!(upgraded["account_id"], 1);
    assert_eq!(upgraded["is_guest"], false);
    assert_eq!(upgraded["wallet_address"], wallet.to_lowercase());
    let token = upgraded["session_token"].as_str().ok_or("no session")?;
    let identities = upgraded["identities"].as_array().ok_or("missing links")?;
    assert_eq!(identities.len(), 7);
    for provider in auth::privy::PROVIDERS {
        assert!(identities.iter().any(|id| id["provider"] == provider));
    }
    assert_eq!(server.http(PROVIDERS, &guest, None).await?.status(), 401);
    let links = server.json(PROVIDERS, token, None).await?;
    assert_eq!(links["identities"], upgraded["identities"]);
    let extra = json!({"access_token":issuer.token("second",None)?});
    let linked = server.json(LINK, token, Some(extra.clone())).await?;
    assert_eq!(linked["account_id"], 1);
    assert_eq!(linked["identities"].as_array().ok_or("no links")?.len(), 8);
    drop(server);
    let reopened = fixture.start_with(true, &settings)?;
    let signed_in = reopened.json(LOGIN, "", Some(extra)).await?;
    assert_eq!(signed_in["identities"], linked["identities"]);
    assert_eq!(signed_in["account_id"], 1);
    Ok(())
}

#[tokio::test]
async fn foreign_signatures_and_profile_mismatches_cannot_claim_a_wallet_or_revoke_a_guest()
-> Result {
    let fixture = Fixture::new()?;
    let issuer = Issuer::new()?;
    let server = fixture.start_with(
        true,
        &[
            ("SOLVANE_PRIVY_APP_ID", APP),
            ("SOLVANE_PRIVY_JWKS_JSON", &issuer.jwks()),
        ],
    )?;
    let guest = server.guest().await?;
    let access = issuer.token("mira", None)?;
    let address = format!("0x{}", "ab".repeat(20));
    let identity = issuer.token(
        "other",
        Some(json!([{"type":"wallet","address":address,
        "chain_type":"ethereum"}])),
    )?;
    for (proof, status) in [
        (
            json!({"access_token":Issuer::new()?.token("mira",None)?}),
            401,
        ),
        (
            json!({"access_token":access,"identity_token":identity}),
            401,
        ),
        (json!({"access_token":access,"wallet_address":address}), 400),
        (
            json!({"access_token":access,"email":"other@example.org"}),
            400,
        ),
    ] {
        assert_eq!(
            server.http(LINK, &guest, Some(proof)).await?.status(),
            status
        );
    }
    let fresh = server.json("/api/auth/session", &guest, None).await?;
    assert_eq!(fresh["is_guest"], true);
    assert_eq!(fresh["identities"], json!([]));
    assert_eq!(fresh["wallet_address"], Value::Null);
    Ok(())
}
