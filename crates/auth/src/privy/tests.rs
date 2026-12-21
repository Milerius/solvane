use super::*;
use crate::crypto::base64url_encode;
use ring::{
    rand::SystemRandom,
    signature::{ECDSA_P256_SHA256_FIXED_SIGNING, EcdsaKeyPair, KeyPair},
};
use serde_json::{Value, json};

struct Provider(EcdsaKeyPair);

impl Provider {
    fn new() -> Self {
        let rng = SystemRandom::new();
        let alg = &ECDSA_P256_SHA256_FIXED_SIGNING;
        let bytes = EcdsaKeyPair::generate_pkcs8(alg, &rng).unwrap();
        Self(EcdsaKeyPair::from_pkcs8(alg, bytes.as_ref(), &rng).unwrap())
    }
    fn key(&self) -> Value {
        let pk = self.0.public_key().as_ref();
        json!({"kid":"k", "alg":"ES256", "use":"sig", "kty":"EC", "crv":"P-256",
            "x":base64url_encode(&pk[1..33]), "y":base64url_encode(&pk[33..])})
    }
    fn trusted(&self) -> PrivyJwks {
        PrivyJwks::parse("game", json!({"keys":[self.key()]}).to_string().as_bytes()).unwrap()
    }
    fn jwt(&self, header: &Value, claims: &Value) -> String {
        let encode = |v: &Value| base64url_encode(v.to_string().as_bytes());
        let signed = format!("{}.{}", encode(header), encode(claims));
        let sig = self
            .0
            .sign(&SystemRandom::new(), signed.as_bytes())
            .unwrap();
        format!("{signed}.{}", base64url_encode(sig.as_ref()))
    }
}

fn claims() -> Value {
    json!({"iss":"privy.io","aud":"game","exp":1200,"iat":997,
           "sub":"did:privy:user-123","nbf":1000,"sid":"session-1"})
}
fn header() -> Value {
    json!({"alg":"ES256","typ":"JWT","kid":"k"})
}

#[test]
fn signed_privy_access_requires_exact_claims_key_algorithm_and_purpose() {
    let signer = Provider::new();
    let trust = signer.trusted();
    let token = signer.jwt(&header(), &claims());
    assert_eq!(
        trust.verify(&token, None, 1000).unwrap().subject(),
        "did:privy:user-123"
    );
    assert!(trust.verify(&token, None, 1200).is_err());
    assert!(trust.verify(&token, None, 999).is_err());
    assert!(
        Provider::new()
            .trusted()
            .verify(&token, None, 1000)
            .is_err()
    );
    for bad in ["", "x", "a.b.", "a..b.c", &token[1..], &"s".repeat(16_385)] {
        assert!(trust.verify(bad, None, 1000).is_err());
    }
    for (field, value) in [
        ("iss", json!("other")),
        ("aud", json!("other")),
        ("exp", Value::Null),
        ("iat", json!(1040)),
        ("sub", json!("did:privy:")),
        ("sub", json!("other")),
        ("token_use", json!("identity")),
        ("wallet_address", json!("0x1234")),
        ("linked_accounts", json!("[]")),
        ("provider", json!("other")),
        ("sid", json!("")),
        ("email", json!([])),
    ] {
        let mut bad = claims();
        bad[field] = value;
        assert!(
            trust
                .verify(&signer.jwt(&header(), &bad), None, 1000)
                .is_err(),
            "{field}"
        );
    }
    for (field, value) in [
        ("alg", "none"),
        ("alg", "HS256"),
        ("alg", "ES384"),
        ("kid", "z"),
        ("jku", "https://foreign.invalid"),
        ("typ", "id_token"),
    ] {
        let mut bad = header();
        bad[field] = json!(value);
        let result = trust.verify(&signer.jwt(&bad, &claims()), None, 1000);
        if field == "kid" {
            assert!(matches!(result, Err(InvalidProof::UnknownKey)));
        } else {
            assert!(matches!(result, Err(Invalid)));
        }
    }
}

#[test]
fn separate_identity_proof_must_match_the_subject_and_cannot_replace_access() {
    let signer = Provider::new();
    let trust = signer.trusted();
    let jwt = |claims: &Value| signer.jwt(&header(), claims);
    let access = jwt(&claims());
    let mut profile = claims();
    let address = format!("0x{}", "Fe".repeat(20));
    let mut links = vec![
        json!({"type":"wallet","chain_type":"ethereum","address":address}),
        json!({"type":"email","address":"mira@example.org"}),
    ];
    for provider in PROVIDERS {
        links.push(json!({"type":format!("{provider}_oauth"),"subject":"77"}));
    }
    profile["linked_accounts"] = json!(json!(links).to_string());
    let proof = trust.verify(&access, Some(&jwt(&profile)), 1000).unwrap();
    let other = Provider::new();
    assert!(
        trust
            .verify(&access, Some(&other.jwt(&header(), &profile)), 1000)
            .is_err()
    );
    assert!(trust.verify(&access, Some("bad-token"), 1000).is_err());
    assert_eq!(proof.social().len(), 6);
    assert_eq!(proof.wallet(), Some(address.to_ascii_lowercase().as_str()));
    assert_eq!(proof.email(), Some("mira@example.org"));
    assert!(trust.verify(&jwt(&profile), None, 1000).is_err());
    for (k, v) in [
        ("sub", "did:privy:other"),
        ("sid", "other"),
        ("linked_accounts", "["),
        ("linked_accounts", r#"[{"type":"google_oauth"}]"#),
    ] {
        let mut bad = profile.clone();
        bad[k] = json!(v);
        assert!(trust.verify(&access, Some(&jwt(&bad)), 1000).is_err());
    }
}

#[test]
fn jwks_rejects_ambiguous_unusable_or_secret_keys() {
    let key = Provider::new().key();
    let invalid = |v: Value| PrivyJwks::parse("game", v.to_string().as_bytes()).is_err();
    assert!(invalid(json!({"keys":[key,key]})));
    assert!(invalid(json!({"keys":[]})));
    assert!(PrivyJwks::parse("  ", b"{}").is_err());
    assert!(PrivyJwks::parse("game", &vec![b' '; 65_537]).is_err());
    assert!(invalid(json!({"keys": vec![key.clone(); 33]})));
    for ops in [json!([]), json!(["sign"]), json!(["verify", "deriveKey"])] {
        let mut bad = key.clone();
        bad["key_ops"] = ops;
        assert!(invalid(json!({"keys":[bad]})));
    }
    for (k, v) in [
        ("alg", "ES384"),
        ("crv", "P-384"),
        ("use", "enc"),
        ("kty", "RSA"),
        ("d", "secret"),
        ("kid", ""),
        ("x", "short"),
        ("y", "?"),
    ] {
        let mut bad = key.clone();
        bad[k] = json!(v);
        assert!(invalid(json!({"keys":[bad]})));
    }
}

#[test]
fn malformed_profiles_unverified_email_and_partial_provider_proofs_cannot_create_links() {
    let signer = Provider::new();
    let trust = signer.trusted();
    let jwt = |claims: &Value| signer.jwt(&header(), claims);
    let mut access = claims();
    access["email"] = json!("untrusted@example.org");
    let token = jwt(&access);
    assert_eq!(trust.verify(&token, None, 1000).unwrap().email(), None);
    let mut profile = claims();
    let many = vec![json!({"type":"unknown"}); 65];
    for bad in [
        json!(many),
        json!([{"type":"email","address":"missing-domain"}]),
        json!([{"type":"email","address":"@example.org"}]),
        json!([{"type":"email","address":"name@@example.org"}]),
        json!([{"type":"email","address":"name@example..org"}]),
        json!([{"type":"email"}]),
        json!([{"type":"wallet","chain_type":"ethereum"}]),
        json!([{"type":"wallet","chain_type":"ethereum","address":"0xABC"}]),
        json!([{"type":"google_oauth","subject":"id with spaces"}]),
        json!([{"type":"apple_oauth","subject":""}]),
    ] {
        profile["linked_accounts"] = json!(bad.to_string());
        assert!(matches!(
            trust.verify(&token, Some(&jwt(&profile)), 1000),
            Err(Invalid)
        ));
    }
    profile["linked_accounts"] = json!("[]");
    profile["token_use"] = json!("access");
    assert!(trust.verify(&token, Some(&jwt(&profile)), 1000).is_err());
    for (provider, id) in [
        (Value::Null, json!("subject")),
        (json!("steam"), Value::Null),
        (json!("steam"), json!("")),
        (json!("foreign"), json!("id")),
    ] {
        access["provider"] = provider;
        access["provider_subject"] = id;
        assert!(trust.verify(&jwt(&access), None, 1000).is_err());
    }
}

#[test]
fn signed_links_prefer_the_embedded_evm_wallet_and_deduplicate_verified_social_accounts() {
    let signer = Provider::new();
    let trust = signer.trusted();
    let mut access = claims();
    access["provider"] = json!("discord");
    access["provider_subject"] = json!("489");
    access["email"] = json!("verified@example.org");
    access["email_verified"] = json!(true);
    let mut profile = claims();
    let embedded = format!("0x{}", "fE".repeat(20));
    let external = format!("0x{}", "01".repeat(20));
    let links = json!([
        {"type":"discord_oauth","subject":"489"},
        {"type":"wallet","address":"sol","chain_type":"solana"},
        {"type":"wallet","address":external,"chain_type":"ethereum"},
        {"type":"wallet","address":embedded,"chainType":"ethereum","walletClientType":"privy"},
        {"type":"wallet","address":external,"chain_type":"ethereum"},
        {"type":"other_oauth","subject":"unknown"}
    ]);
    profile["linked_accounts"] = json!(links.to_string());
    let proof = trust
        .verify(
            &signer.jwt(&header(), &access),
            Some(&signer.jwt(&header(), &profile)),
            1000,
        )
        .unwrap();
    assert_eq!(proof.social(), &[("discord", "489".into())]);
    assert_eq!(proof.wallet(), Some(embedded.to_ascii_lowercase().as_str()));
    assert_eq!(proof.email(), Some("verified@example.org"));
}
