//! Signed bearer tokens. Check verified epochs against the authoritative account.
//! The payload is visible to the bearer, so it contains no profile data.

use crate::crypto::{base64url_decode, base64url_encode, hmac_sha256, verify_hmac_sha256};
use kernel::AccountId;
use std::fmt;

const VERSION: u8 = 2;
const LEGACY_PAYLOAD_LEN: usize = 1 + 8 + 8;
const LEGACY_ENCODED_LEN: usize = ((LEGACY_PAYLOAD_LEN + 32) * 8).div_ceil(6);
const PAYLOAD_LEN: usize = 1 + 8 + 8 + 8;
const TOKEN_LEN: usize = PAYLOAD_LEN + 32;
const ENCODED_LEN: usize = (TOKEN_LEN * 8).div_ceil(6);

/// Verified account and exclusive expiration time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionClaims {
    /// Resolve ownership against this account on every character operation.
    pub account_id: AccountId,
    /// Account revocation counter, zero for legacy tokens.
    pub session_epoch: u64,
    /// Unix time in seconds at which the bearer token stops being valid.
    pub expires_at_secs: u64,
}

/// Failure to verify a bearer token.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionError {
    /// The encoding, version or signature is invalid.
    Invalid,
    /// The token is authentic but has reached its expiration time.
    Expired,
}

impl fmt::Display for SessionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Invalid => "invalid session token",
            Self::Expired => "expired session token",
        })
    }
}

impl std::error::Error for SessionError {}

/// Signs and verifies session tokens using a dedicated secret.
pub struct SessionSigner {
    key: [u8; 32],
}

impl SessionSigner {
    /// Use a cryptographically random server secret shared by all verifying instances.
    #[must_use]
    pub const fn new(key: [u8; 32]) -> Self {
        Self { key }
    }

    /// Signs a session for an account whose epoch is zero.
    #[must_use]
    pub fn mint(&self, account_id: AccountId, expires_at_secs: u64) -> String {
        self.mint_with_epoch(account_id, 0, expires_at_secs)
    }

    /// Signs the version, account ID, session epoch and expiry in network byte order.
    #[must_use]
    pub fn mint_with_epoch(
        &self,
        account_id: AccountId,
        session_epoch: u64,
        expires_at_secs: u64,
    ) -> String {
        let mut token = [0; TOKEN_LEN];
        let (payload, tag) = token.split_at_mut(PAYLOAD_LEN);
        payload[0] = VERSION;
        payload[1..9].copy_from_slice(&account_id.0.to_be_bytes());
        payload[9..17].copy_from_slice(&session_epoch.to_be_bytes());
        payload[17..].copy_from_slice(&expires_at_secs.to_be_bytes());
        tag.copy_from_slice(&hmac_sha256(&self.key, payload));
        base64url_encode(&token)
    }

    /// Authenticates the entire payload before inspecting its claims.
    pub fn verify(&self, token: &str, now_secs: u64) -> Result<SessionClaims, SessionError> {
        let length = match token.len() {
            LEGACY_ENCODED_LEN => LEGACY_PAYLOAD_LEN,
            ENCODED_LEN => PAYLOAD_LEN,
            _ => return Err(SessionError::Invalid),
        };
        let bytes = base64url_decode(token).ok_or(SessionError::Invalid)?;
        let (payload, tag) = bytes.split_at(length);
        if !verify_hmac_sha256(&self.key, payload, tag) {
            return Err(SessionError::Invalid);
        }
        let (id, session_epoch, expiry) = match (payload[0], payload[1..].as_chunks::<8>()) {
            (1, ([id, expiry], [])) => (*id, 0, *expiry),
            (VERSION, ([id, epoch, expiry], [])) => (*id, u64::from_be_bytes(*epoch), *expiry),
            _ => return Err(SessionError::Invalid),
        };
        let expires_at_secs = u64::from_be_bytes(expiry);
        if now_secs >= expires_at_secs {
            return Err(SessionError::Expired);
        }
        Ok(SessionClaims {
            account_id: AccountId(u64::from_be_bytes(id)),
            session_epoch,
            expires_at_secs,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v2_signs_the_epoch_and_only_legacy_layout_defaults_to_zero() -> Result<(), SessionError> {
        let signer = SessionSigner::new([7; 32]);
        let legacy = "AQAAAAAAAAAPAAAAAAAAAMjcE8vzPeZxL6BoTnpPgZ3yFDZ6T8N5Z1_mMGJKoyoiKw";
        let current =
            "AgAAAAAAAAAPAAAAAAAAAZEAAAAAAAAAyO9GwcF6P51qzPEbs4IMpCYxw8O2Pz09T8uc7GfCd59h";
        assert_eq!(signer.mint_with_epoch(AccountId(15), 401, 200), current);
        assert_eq!(signer.verify(current, 199)?.session_epoch, 401);
        assert_eq!(
            signer.verify(legacy, 199)?,
            SessionClaims {
                account_id: AccountId(15),
                session_epoch: 0,
                expires_at_secs: 200
            }
        );
        assert_eq!(signer.verify(legacy, 200), Err(SessionError::Expired));
        for wrong_layout in [
            "AgAAAAAAAAAPAAAAAAAAAMiT0YfzLe8kUAxsG3I7D2zUWB435hEhIuKwETex-Ex3pA",
            "AQAAAAAAAAAPAAAAAAAAAZEAAAAAAAAAyNp_xw-453-rDitKaANsY4dTq6mHucYvMBMoE2HAJ0an",
        ] {
            assert_eq!(signer.verify(wrong_layout, 0), Err(SessionError::Invalid));
        }
        Ok(())
    }

    #[test]
    fn fresh_signer_recovers_claims_until_exact_expiry() {
        let account_id = AccountId(u64::MAX);
        let token = SessionSigner::new([7; 32]).mint(account_id, 200);
        let verifier = SessionSigner::new([7; 32]);
        assert_eq!(
            verifier.verify(&token, 199),
            Ok(SessionClaims {
                account_id,
                session_epoch: 0,
                expires_at_secs: 200
            })
        );
        assert_eq!(verifier.verify(&token, 200), Err(SessionError::Expired));
        assert_eq!(verifier.verify(&token, 201), Err(SessionError::Expired));
    }

    #[test]
    fn tampering_any_byte_fails_before_expiry_check() -> Result<(), SessionError> {
        let signer = SessionSigner::new([7; 32]);
        let token = signer.mint(AccountId(7), 12);
        let bytes = base64url_decode(&token).ok_or(SessionError::Invalid)?;
        for i in 0..TOKEN_LEN {
            let mut changed = bytes.clone();
            changed[i] ^= 1;
            assert_eq!(
                signer.verify(&base64url_encode(&changed), 20),
                Err(SessionError::Invalid)
            );
        }
        Ok(())
    }

    #[test]
    fn wrong_key_and_malformed_tokens_fail() {
        let signer = SessionSigner::new([7; 32]);
        let token = SessionSigner::new([8; 32]).mint(AccountId(1), 42);
        for invalid in [
            "",
            &token,
            &token[1..],
            &format!("{token}="),
            &"!".repeat(ENCODED_LEN),
        ] {
            assert_eq!(signer.verify(invalid, 10), Err(SessionError::Invalid));
        }
    }
}
