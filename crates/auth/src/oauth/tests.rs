use super::*;
use serde_json::{Value, json};

const BINDING: &[u8; 32] = &[2; 32];
const HEADER: &str = r#"{"alg":"RS256","kid":"test-key","typ":"JWT"}"#;

fn request() -> GoogleAuthRequest<'static> {
    GoogleAuthRequest {
        client_id: "client+id",
        redirect_uri: "https://game.example/cb?lang=fr&ui=é",
        browser_binding: BINDING,
        now_secs: 100,
    }
}

fn parameter<'a>(url: &'a str, key: &str) -> Result<&'a str, OAuthError> {
    url.split_once('?')
        .ok_or(OAuthError::InvalidConfiguration)?
        .1
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find_map(|(name, value)| (name == key).then_some(value))
        .ok_or(OAuthError::InvalidConfiguration)
}

fn flow() -> Result<(GoogleCallback, Value), OAuthError> {
    let mut tracker = OAuthStateTracker::new(100);
    let url = tracker.begin_with_entropy(request(), &[4; 32])?;
    let callback = tracker.consume(parameter(&url, "state")?, BINDING, 105)?;
    let claims = json!({
        "iss": "https://accounts.google.com", "aud": "client+id", "exp": 200,
        "sub": "1234", "email": "hero@example.org", "name": "Ana 星",
        "nonce": parameter(&url, "nonce")?,
    });
    Ok((callback, claims))
}

fn jwt(header: &str, claims: &Value) -> String {
    format!(
        "{}.{}.{}",
        base64url_encode(header.as_bytes()),
        base64url_encode(claims.to_string().as_bytes()),
        base64url_encode(b"fixture")
    )
}

#[test]
fn rfc7636_appendix_b() {
    let entropy = [
        116, 24, 223, 180, 151, 153, 224, 37, 79, 250, 96, 125, 216, 173, 187, 186, 22, 212, 37,
        77, 105, 214, 191, 240, 91, 88, 5, 88, 83, 132, 141, 121,
    ];
    let verifier = pkce_verifier(&entropy);
    assert_eq!(verifier, "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk");
    assert_eq!(
        pkce_s256(&verifier),
        "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
    );
}

#[test]
fn redirect_encodes_parameters_and_keeps_verifier_secret() -> Result<(), OAuthError> {
    let mut tracker = OAuthStateTracker::new(10);
    let url = tracker.begin_with_entropy(request(), &[4; 32])?;
    assert!(url.starts_with("https://accounts.google.com/o/oauth2/v2/auth?"));
    assert_eq!(parameter(&url, "client_id")?, "client%2Bid");
    assert_eq!(
        parameter(&url, "redirect_uri")?,
        "https%3A%2F%2Fgame.example%2Fcb%3Flang%3Dfr%26ui%3D%C3%A9"
    );
    assert_eq!(parameter(&url, "response_type")?, "code");
    assert_eq!(parameter(&url, "scope")?, "openid%20email%20profile");
    assert_eq!(parameter(&url, "code_challenge_method")?, "S256");
    let state = parameter(&url, "state")?;
    assert_ne!(state, parameter(&url, "nonce")?);
    let callback = tracker.consume(state, BINDING, 109)?;
    assert_eq!(
        parameter(&url, "code_challenge")?,
        pkce_s256(callback.code_verifier())
    );
    assert!(!url.contains(callback.code_verifier()));
    assert!(!url.contains(&base64url_encode(BINDING)));
    Ok(())
}

#[cfg(unix)]
#[test]
fn os_random_flows_are_independent() -> Result<(), OAuthError> {
    let mut tracker = OAuthStateTracker::new(10);
    let first = build_google_auth_url(&mut tracker, request())?;
    let second = build_google_auth_url(&mut tracker, request())?;
    for key in ["state", "nonce", "code_challenge"] {
        assert_ne!(parameter(&first, key)?, parameter(&second, key)?);
    }
    Ok(())
}

#[test]
fn unknown_wrong_browser_and_replayed_state_fail() -> Result<(), OAuthError> {
    let mut tracker = OAuthStateTracker::new(10);
    let url = tracker.begin_with_entropy(request(), &[4; 32])?;
    let state = parameter(&url, "state")?;
    assert_eq!(
        tracker.begin_with_entropy(request(), &[4; 32]),
        Err(OAuthError::DuplicateState)
    );
    assert_eq!(
        tracker.consume("unknown", BINDING, 102).err(),
        Some(OAuthError::UnknownState)
    );
    assert_eq!(
        tracker.consume(state, &[3; 32], 102).err(),
        Some(OAuthError::UnknownState)
    );
    tracker.consume(state, BINDING, 103)?;
    assert_eq!(
        tracker.consume(state, BINDING, 104).err(),
        Some(OAuthError::UnknownState)
    );
    Ok(())
}

#[test]
fn expiry_consumes_state_and_invalid_deadlines_fail_closed() -> Result<(), OAuthError> {
    let mut tracker = OAuthStateTracker::new(10);
    let url = tracker.begin_with_entropy(request(), &[4; 32])?;
    let state = parameter(&url, "state")?;
    assert_eq!(
        tracker.consume(state, BINDING, 110).err(),
        Some(OAuthError::ExpiredState)
    );
    assert_eq!(
        tracker.consume(state, BINDING, 111).err(),
        Some(OAuthError::UnknownState)
    );
    for ttl in [0, u64::MAX] {
        assert_eq!(
            OAuthStateTracker::new(ttl).begin_with_entropy(request(), &[4; 32]),
            Err(OAuthError::InvalidConfiguration)
        );
    }
    Ok(())
}

#[test]
fn nonce_deadline_survives_consumption_during_slow_exchange() -> Result<(), OAuthError> {
    let (callback, mut claims) = flow()?;
    claims["exp"] = json!(500);
    assert_eq!(
        callback.validate_id_token(&jwt(HEADER, &claims), 200, |_| true),
        Err(OAuthError::ExpiredState)
    );
    Ok(())
}

#[test]
fn verifies_original_jws_input_and_recovers_profile() -> Result<(), OAuthError> {
    let (callback, claims) = flow()?;
    let token = jwt(HEADER, &claims);
    let (input, _) = token.rsplit_once('.').ok_or(OAuthError::MalformedToken)?;
    let identity = callback.validate_id_token(&token, 199, |signature| {
        signature.kid == "test-key"
            && signature.signing_input == input.as_bytes()
            && signature.signature == b"fixture"
    })?;
    assert_eq!(identity.sub(), "1234");
    assert_eq!(identity.email.as_deref(), Some("hero@example.org"));
    assert_eq!(identity.name.as_deref(), Some("Ana 星"));
    Ok(())
}

#[test]
fn callback_links_the_signed_in_guest_and_recovers_their_character()
-> Result<(), Box<dyn std::error::Error>> {
    use crate::{AccountStore, SessionSigner};

    let signer = SessionSigner::new([7; 32]);
    let mut store = AccountStore::new();
    let guest = store.create_guest()?;
    let token = signer.mint(guest, 150);
    let character = store.create_character(guest, 5, "Lune", [0; 12])?;
    let (callback, claims) = flow()?;
    let identity = callback.validate_id_token(&jwt(HEADER, &claims), 120, |signature| {
        signature.kid == "test-key" && signature.signature == b"fixture"
    })?;
    let session = signer.verify(&token, 120)?;
    store.link_google(session.account_id, &identity)?;
    let recovered = store.sign_in_google(&identity)?;
    let account = store.account(recovered).ok_or("missing account")?;
    assert_eq!(account.id, guest);
    assert_eq!(account.characters.len(), 1);
    assert_eq!(account.characters[0].id, character);
    Ok(())
}

#[test]
fn accepts_google_legacy_issuer_and_absent_profile() -> Result<(), OAuthError> {
    let (callback, mut claims) = flow()?;
    claims["iss"] = json!("accounts.google.com");
    let object = claims.as_object_mut().ok_or(OAuthError::MalformedToken)?;
    object.remove("email");
    object.remove("name");
    let identity = callback.validate_id_token(&jwt(HEADER, &claims), 199, |_| true)?;
    assert_eq!(identity.email, None);
    assert_eq!(identity.name, None);
    Ok(())
}

#[test]
fn invalid_signature_or_malformed_jws_never_authenticates() -> Result<(), OAuthError> {
    let (callback, claims) = flow()?;
    let token = jwt(HEADER, &claims);
    assert_eq!(
        callback.validate_id_token(&token, 110, |_| false),
        Err(OAuthError::InvalidSignature)
    );
    for malformed in [
        String::new(),
        "a.b.c".to_owned(),
        format!("{token}.extra"),
        jwt(r#"{"alg":"none","kid":"x"}"#, &claims),
        jwt(r#"{"alg":"HS256","kid":"x"}"#, &claims),
        jwt(HEADER, &json!([])),
        "a".repeat(TOKEN_BYTES_MAX + 1),
    ] {
        assert_eq!(
            flow()?.0.validate_id_token(&malformed, 110, |_| true),
            Err(OAuthError::MalformedToken)
        );
    }
    Ok(())
}

#[test]
fn rejects_incorrect_or_missing_claims() -> Result<(), OAuthError> {
    for (field, value, error) in [
        (
            "iss",
            json!("accounts.google.com.evil"),
            OAuthError::InvalidIssuer,
        ),
        ("aud", json!("wrong"), OAuthError::InvalidAudience),
        ("azp", json!("wrong"), OAuthError::InvalidAudience),
        ("exp", json!(150), OAuthError::ExpiredToken),
        ("nonce", json!("wrong"), OAuthError::InvalidNonce),
        ("sub", json!(""), OAuthError::InvalidProfile),
        ("sub", json!("a".repeat(256)), OAuthError::InvalidProfile),
        ("email", json!("wrong"), OAuthError::InvalidProfile),
        ("name", json!("Bad\nName"), OAuthError::InvalidProfile),
        ("name", json!(true), OAuthError::MalformedToken),
    ] {
        let (callback, mut claims) = flow()?;
        claims[field] = value;
        assert_eq!(
            callback.validate_id_token(&jwt(HEADER, &claims), 150, |_| true),
            Err(error)
        );
    }
    for field in ["iss", "aud", "exp", "nonce", "sub"] {
        let (callback, mut claims) = flow()?;
        claims
            .as_object_mut()
            .ok_or(OAuthError::MalformedToken)?
            .remove(field);
        assert_eq!(
            callback.validate_id_token(&jwt(HEADER, &claims), 150, |_| true),
            Err(OAuthError::MalformedToken)
        );
    }
    Ok(())
}
#[test]
fn pending_google_states_are_bounded_and_do_not_disclose_the_secret() -> Result<(), OAuthError> {
    let mut tracker = OAuthStateTracker::new(60);
    for i in 0..PENDING_MAX {
        let seed = sha256(&i.to_be_bytes());
        tracker.begin_with_entropy(request(), &seed)?;
    }
    let result = tracker.begin_with_entropy(request(), &[0; 32]);
    assert_eq!(result, Err(OAuthError::Capacity));
    assert_eq!(
        OAuthError::Capacity.to_string(),
        "Google authorization failed (Capacity)"
    );
    Ok(())
}
