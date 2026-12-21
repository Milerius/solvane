//! Google authorization code flow with PKCE and browser-bound, single-use state.
//!
//! The server exchanges the code with Google using the consumed verifier. The
//! application supplies RS256 verification against trusted Google keys. This
//! module performs no HTTP requests and never authenticates an unsigned payload.

use crate::crypto::{base64url_decode, base64url_encode, constant_time_eq, hmac_sha256, sha256};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fmt;

const PENDING_MAX: usize = 1024;
const TOKEN_BYTES_MAX: usize = 16_384;

/// Authorization failures contain no bearer credentials or profile data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OAuthError {
    /// No secure random bytes were available.
    EntropyUnavailable,
    /// Missing client configuration, zero TTL or time overflow.
    InvalidConfiguration,
    /// Too many flows are currently awaiting a callback.
    Capacity,
    /// Entropy repeated an in-flight state.
    DuplicateState,
    /// State was unknown, already consumed or bound to another browser.
    UnknownState,
    /// State consumption or nonce validation reached the flow deadline.
    ExpiredState,
    /// The token has invalid framing, encoding, header or JSON.
    MalformedToken,
    /// The trusted Google signature verifier rejected this token.
    InvalidSignature,
    /// The issuer is outside Google's documented issuer set.
    InvalidIssuer,
    /// The audience or authorized presenter is wrong for this client.
    InvalidAudience,
    /// The token has reached its exclusive expiration time.
    ExpiredToken,
    /// The token belongs to another authorization flow.
    InvalidNonce,
    /// The subject or optional profile claims are invalid.
    InvalidProfile,
}

impl fmt::Display for OAuthError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Google authorization failed ({self:?})")
    }
}

impl std::error::Error for OAuthError {}

/// Encodes 256 bits of fresh cryptographic randomness as a 43-character PKCE verifier.
#[must_use]
pub fn pkce_verifier(entropy: &[u8; 32]) -> String {
    base64url_encode(entropy)
}

/// Computes the RFC 7636 S256 challenge for a PKCE verifier.
#[must_use]
pub fn pkce_s256(verifier: &str) -> String {
    base64url_encode(&sha256(verifier.as_bytes()))
}

/// Server configuration and browser context for one authorization request.
#[derive(Clone, Copy)]
pub struct GoogleAuthRequest<'a> {
    /// Google OAuth client ID.
    pub client_id: &'a str,
    /// Registered callback URI from trusted server configuration.
    pub redirect_uri: &'a str,
    /// Random session binding from a secure cookie, kept out of the redirect.
    pub browser_binding: &'a [u8; 32],
    /// Current Unix timestamp in seconds.
    pub now_secs: u64,
}

/// Secrets recovered once by the initiating browser's callback handler.
pub struct GoogleCallback {
    client_id: String,
    nonce: String,
    code_verifier: String,
    expires_at_secs: u64,
}

struct Pending {
    binding_hash: [u8; 32],
    callback: GoogleCallback,
}

/// Server-side registry of pending authorization attempts.
pub struct OAuthStateTracker {
    ttl_secs: u64,
    pending: BTreeMap<String, Pending>,
}

/// Registers an authorization attempt and returns Google's redirect URL.
///
/// Uses the operating system random source shared with session issuance.
pub fn build_google_auth_url(
    tracker: &mut OAuthStateTracker,
    request: GoogleAuthRequest<'_>,
) -> Result<String, OAuthError> {
    let entropy = crate::crypto::random_bytes().ok_or(OAuthError::EntropyUnavailable)?;
    tracker.begin_with_entropy(request, &entropy)
}

fn percent_encode(value: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut encoded = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            encoded.push(char::from(byte));
        } else {
            encoded.push('%');
            encoded.push(char::from(HEX[usize::from(byte >> 4)]));
            encoded.push(char::from(HEX[usize::from(byte & 15)]));
        }
    }
    encoded
}

impl OAuthStateTracker {
    /// Sets the validity window in seconds. Zero disables new attempts.
    #[must_use]
    pub const fn new(ttl_secs: u64) -> Self {
        Self {
            ttl_secs,
            pending: BTreeMap::new(),
        }
    }

    /// Builds a redirect using a fresh, secret 32-byte OS random seed per call.
    /// Never reuse a seed, including after a state expires or is consumed.
    pub fn begin_with_entropy(
        &mut self,
        request: GoogleAuthRequest<'_>,
        entropy: &[u8; 32],
    ) -> Result<String, OAuthError> {
        let GoogleAuthRequest {
            client_id,
            redirect_uri,
            browser_binding,
            now_secs,
        } = request;
        if self.ttl_secs == 0 || client_id.trim().is_empty() || redirect_uri.trim().is_empty() {
            return Err(OAuthError::InvalidConfiguration);
        }
        let expires_at_secs = now_secs
            .checked_add(self.ttl_secs)
            .ok_or(OAuthError::InvalidConfiguration)?;
        self.pending
            .retain(|_, entry| entry.callback.expires_at_secs > now_secs);
        if self.pending.len() >= PENDING_MAX {
            return Err(OAuthError::Capacity);
        }
        // Separate labels keep the verifier secret even though state and nonce are public.
        let state = base64url_encode(&hmac_sha256(entropy, b"google/state"));
        if self.pending.contains_key(&state) {
            return Err(OAuthError::DuplicateState);
        }
        let nonce = base64url_encode(&hmac_sha256(entropy, b"google/nonce"));
        let code_verifier = pkce_verifier(&hmac_sha256(entropy, b"google/pkce"));
        let url = format!(
            "https://accounts.google.com/o/oauth2/v2/auth?client_id={}&redirect_uri={}\
             &response_type=code&scope=openid%20email%20profile&state={state}&nonce={nonce}\
             &code_challenge={}&code_challenge_method=S256",
            percent_encode(client_id),
            percent_encode(redirect_uri),
            pkce_s256(&code_verifier),
        );
        self.pending.insert(
            state,
            Pending {
                binding_hash: sha256(browser_binding),
                callback: GoogleCallback {
                    client_id: client_id.to_owned(),
                    nonce,
                    code_verifier,
                    expires_at_secs,
                },
            },
        );
        Ok(url)
    }

    /// Removes state before the exchange, including when a matching callback is expired.
    pub fn consume(
        &mut self,
        state: &str,
        browser_binding: &[u8; 32],
        now_secs: u64,
    ) -> Result<GoogleCallback, OAuthError> {
        let entry = self.pending.get(state).ok_or(OAuthError::UnknownState)?;
        if !constant_time_eq(&entry.binding_hash, &sha256(browser_binding)) {
            return Err(OAuthError::UnknownState);
        }
        let entry = self.pending.remove(state).ok_or(OAuthError::UnknownState)?;
        if now_secs >= entry.callback.expires_at_secs {
            return Err(OAuthError::ExpiredState);
        }
        Ok(entry.callback)
    }
}

/// Exact inputs for the server's RS256 verifier.
pub struct GoogleSignature<'a> {
    /// Untrusted key identifier. Look it up only within Google's trusted key set.
    pub kid: &'a str,
    /// Original encoded header, dot and encoded payload, without reserialization.
    pub signing_input: &'a [u8],
    /// Decoded JWS signature bytes.
    pub signature: &'a [u8],
}

/// Identity returned after signature and claim checks. Profile fields are display data.
#[derive(Debug, PartialEq, Eq)]
pub struct GoogleIdentity {
    pub(crate) sub: String,
    /// Optional email address. Never use this for account matching.
    pub email: Option<String>,
    /// Optional Google profile name, independent of character display names.
    pub name: Option<String>,
}

impl GoogleIdentity {
    /// Stable, case-sensitive Google account identifier.
    #[must_use]
    pub fn sub(&self) -> &str {
        &self.sub
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Header {
    alg: String,
    kid: String,
    typ: Option<String>,
}

#[derive(Deserialize)]
struct Claims {
    iss: String,
    aud: String,
    azp: Option<String>,
    exp: u64,
    nonce: String,
    sub: String,
    email: Option<String>,
    name: Option<String>,
}

pub(crate) fn valid_subject(sub: &str) -> bool {
    (1..=255).contains(&sub.len()) && sub.bytes().all(|byte| byte.is_ascii_graphic())
}

fn valid_email(email: &str) -> bool {
    let Some((local, domain)) = email.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !domain.is_empty()
        && !domain.contains('@')
        && !email
            .chars()
            .any(|ch| ch.is_control() || ch.is_whitespace())
}

fn decode_object<T: serde::de::DeserializeOwned>(segment: &str) -> Result<T, OAuthError> {
    let bytes = base64url_decode(segment).ok_or(OAuthError::MalformedToken)?;
    if !bytes.trim_ascii_start().starts_with(b"{") {
        return Err(OAuthError::MalformedToken);
    }
    serde_json::from_slice(&bytes).map_err(|_| OAuthError::MalformedToken)
}

fn signed_claims(
    token: &str,
    verify_rs256: impl FnOnce(GoogleSignature<'_>) -> bool,
) -> Result<Claims, OAuthError> {
    if token.len() > TOKEN_BYTES_MAX {
        return Err(OAuthError::MalformedToken);
    }
    let (input, signature) = token.rsplit_once('.').ok_or(OAuthError::MalformedToken)?;
    let (header, payload) = input.split_once('.').ok_or(OAuthError::MalformedToken)?;
    let header: Header = decode_object(header)?;
    if header.alg != "RS256"
        || header.kid.trim().is_empty()
        || header.typ.is_some_and(|typ| typ != "JWT")
        || payload.is_empty()
        || payload.contains('.')
        || signature.is_empty()
    {
        return Err(OAuthError::MalformedToken);
    }
    let signature = base64url_decode(signature).ok_or(OAuthError::MalformedToken)?;
    if !verify_rs256(GoogleSignature {
        kid: &header.kid,
        signing_input: input.as_bytes(),
        signature: &signature,
    }) {
        return Err(OAuthError::InvalidSignature);
    }
    decode_object(payload)
}

impl GoogleCallback {
    /// Send this verifier only to Google's token endpoint with the authorization code.
    #[must_use]
    pub fn code_verifier(&self) -> &str {
        &self.code_verifier
    }

    /// Consumes the expected nonce and checks the ID token for the initiating client.
    ///
    /// The caller must verify RS256 against Google's trusted public keys. Return
    /// false for any verification failure, including an unknown key or fetch error.
    pub fn validate_id_token(
        self,
        token: &str,
        now_secs: u64,
        verify_rs256: impl FnOnce(GoogleSignature<'_>) -> bool,
    ) -> Result<GoogleIdentity, OAuthError> {
        if now_secs >= self.expires_at_secs {
            return Err(OAuthError::ExpiredState);
        }
        let claims = signed_claims(token, verify_rs256)?;
        if !matches!(
            claims.iss.as_str(),
            "accounts.google.com" | "https://accounts.google.com"
        ) {
            return Err(OAuthError::InvalidIssuer);
        }
        if claims.aud != self.client_id || claims.azp.is_some_and(|azp| azp != self.client_id) {
            return Err(OAuthError::InvalidAudience);
        }
        if now_secs >= claims.exp {
            return Err(OAuthError::ExpiredToken);
        }
        if !constant_time_eq(claims.nonce.as_bytes(), self.nonce.as_bytes()) {
            return Err(OAuthError::InvalidNonce);
        }
        if !valid_subject(&claims.sub)
            || claims
                .email
                .as_deref()
                .is_some_and(|email| !valid_email(email))
            || claims
                .name
                .as_deref()
                .is_some_and(|name| name.trim().is_empty() || name.chars().any(char::is_control))
        {
            return Err(OAuthError::InvalidProfile);
        }
        Ok(GoogleIdentity {
            sub: claims.sub,
            email: claims.email,
            name: claims.name,
        })
    }
}

#[cfg(test)]
mod tests;
