//! Production signing is a separate protocol. Its verifier has no legacy key.

use crate::{
    SessionClaims, SessionError,
    crypto::{base64url_decode, base64url_encode, random_bytes, sha256},
};
use kernel::AccountId;
use ring::signature::{ED25519, Ed25519KeyPair, KeyPair, UnparsedPublicKey};

const PURPOSE: &[u8] = b"solvane/directory/zone/session/v3\0";
const TTL: u64 = 600;
const OVERLAP: u64 = TTL + 60;
const PAYLOAD: usize = PURPOSE.len() + 8 + 4 * 8 + 16;
const TOKEN: usize = PAYLOAD + 64;

/// An Ed25519 session signer with a purpose-bound, fixed-length token format.
pub struct ProductionSigner {
    key: Ed25519KeyPair,
    verifier: SessionVerifier,
}

#[derive(Clone, Copy)]
struct PublicKey {
    kid: [u8; 8],
    bytes: [u8; 32],
}

impl PublicKey {
    fn new(bytes: [u8; 32]) -> Self {
        let mut kid = [0; 8];
        kid.copy_from_slice(&sha256(&bytes)[..8]);
        Self { kid, bytes }
    }
}

/// A zone may verify tokens with just the pinned public keys.
#[derive(Clone, Copy)]
pub struct SessionVerifier {
    current: PublicKey,
    previous: Option<(PublicKey, u64)>,
}

impl ProductionSigner {
    /// Initialize with an operator-provisioned 32-byte random seed.
    pub fn from_seed(seed: &[u8; 32]) -> Result<Self, SessionError> {
        let key = Ed25519KeyPair::from_seed_unchecked(seed).map_err(|_| SessionError::Invalid)?;
        let verifier = SessionVerifier::try_from(key.public_key().as_ref())?;
        Ok(Self { key, verifier })
    }

    /// Public verification material, safe to pin at a zone.
    pub fn public_key(&self) -> [u8; 32] {
        self.verifier.current.bytes
    }

    /// Use the original cutover time on restart. Never load a retired private key.
    pub fn rotate_from(&mut self, previous: [u8; 32], cutover: u64) -> Result<(), SessionError> {
        self.verifier = self.verifier.with_previous(previous, cutover)?;
        Ok(())
    }

    /// Issue a distinct, ten-minute bearer. All integers are network byte order.
    pub fn mint(&self, id: AccountId, epoch: u64, now: u64) -> Result<String, SessionError> {
        let expiry = now.checked_add(TTL).ok_or(SessionError::Invalid)?;
        let nonce = random_bytes::<16>().ok_or(SessionError::Invalid)?;
        let mut data = Vec::with_capacity(TOKEN);
        data.extend_from_slice(PURPOSE);
        data.extend_from_slice(&self.verifier.current.kid);
        for n in [id.0, epoch, now, expiry] {
            data.extend_from_slice(&n.to_be_bytes());
        }
        data.extend_from_slice(&nonce);
        data.extend_from_slice(self.key.sign(&data).as_ref());
        Ok(base64url_encode(&data))
    }

    /// Verify the key, signature, purpose, issue time and exclusive expiry.
    /// The caller still checks the returned epoch against the writer.
    pub fn verify(&self, token: &str, now: u64) -> Result<SessionClaims, SessionError> {
        self.verifier.verify(token, now)
    }
}

impl TryFrom<&[u8]> for SessionVerifier {
    type Error = SessionError;

    fn try_from(raw: &[u8]) -> Result<Self, Self::Error> {
        Ok(Self::new(
            raw.try_into().map_err(|_| SessionError::Invalid)?,
        ))
    }
}

impl SessionVerifier {
    /// Pin a public Ed25519 key. There is no symmetric-key fallback.
    pub fn new(current: [u8; 32]) -> Self {
        Self {
            current: PublicKey::new(current),
            previous: None,
        }
    }

    /// Admit only pre-cutover tokens from the previous key for at most eleven minutes.
    pub fn with_previous(mut self, previous: [u8; 32], cutover: u64) -> Result<Self, SessionError> {
        let key = PublicKey::new(previous);
        if key.kid == self.current.kid || cutover == 0 || cutover.checked_add(OVERLAP).is_none() {
            return Err(SessionError::Invalid);
        }
        self.previous = Some((key, cutover));
        Ok(self)
    }

    /// The untrusted key ID only selects a pinned key. Verify before interpreting claims.
    pub fn verify(&self, token: &str, now: u64) -> Result<SessionClaims, SessionError> {
        if token.len() != (TOKEN * 8).div_ceil(6) {
            return Err(SessionError::Invalid);
        }
        let bytes = base64url_decode(token).ok_or(SessionError::Invalid)?;
        let (payload, signature) = bytes.split_at(PAYLOAD);
        let tagged = payload.strip_prefix(PURPOSE).ok_or(SessionError::Invalid)?;
        let (kid, body) = tagged.split_at(8);
        let (public, last_issue) = if kid == self.current.kid {
            (self.current.bytes, u64::MAX)
        } else if let Some((old, cutover)) = self.previous
            && kid == old.kid
            && now < cutover + OVERLAP
        {
            (old.bytes, cutover)
        } else {
            return Err(SessionError::Invalid);
        };
        UnparsedPublicKey::new(&ED25519, public)
            .verify(payload, signature)
            .map_err(|_| SessionError::Invalid)?;
        Self::claims(body, now, last_issue)
    }

    fn claims(body: &[u8], now: u64, last_issue: u64) -> Result<SessionClaims, SessionError> {
        let ([id, epoch, issued, expiry, _, _], []) = body.as_chunks::<8>() else {
            return Err(SessionError::Invalid);
        };
        let issued = u64::from_be_bytes(*issued);
        let expires_at_secs = u64::from_be_bytes(*expiry);
        if issued > last_issue
            || issued > now.saturating_add(30)
            || issued.checked_add(TTL) != Some(expires_at_secs)
        {
            return Err(SessionError::Invalid);
        }
        if expires_at_secs <= now {
            return Err(SessionError::Expired);
        }
        Ok(SessionClaims {
            account_id: AccountId(u64::from_be_bytes(*id)),
            session_epoch: u64::from_be_bytes(*epoch),
            expires_at_secs,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SessionSigner;

    #[test]
    fn public_verifier_rejects_truncated_or_extended_keys_and_claims() {
        for n in [0, 31, 33, 64] {
            assert!(SessionVerifier::try_from(&[1; 64][..n]).is_err());
        }
        let mut valid = [0; 48];
        valid[..8].copy_from_slice(&35_u64.to_be_bytes());
        valid[24..32].copy_from_slice(&TTL.to_be_bytes());
        assert_eq!(
            SessionVerifier::claims(&valid, 2, 0).unwrap().account_id,
            AccountId(35)
        );
        for bytes in [&valid[..47], &valid[..40], &[0; 49], &[0; 56], &[0; 48]] {
            assert_eq!(
                SessionVerifier::claims(bytes, 2, 0),
                Err(SessionError::Invalid)
            );
        }
    }

    #[test]
    fn rotation_accepts_only_live_pre_cutover_sessions_and_never_extends_on_restart()
    -> Result<(), SessionError> {
        let old = ProductionSigner::from_seed(&[4; 32])?;
        let mut new = ProductionSigner::from_seed(&[5; 32])?;
        let id = AccountId(17);
        let active = old.mint(id, 8, 999)?;
        let late = old.mint(id, 8, 1001)?;
        assert!(new.verify(&active, 1000).is_err());
        assert!(new.rotate_from(new.public_key(), 1000).is_err());
        assert!(new.rotate_from(old.public_key(), u64::MAX).is_err());
        assert!(new.rotate_from(old.public_key(), 0).is_err());
        new.rotate_from(old.public_key(), 1000)?;
        assert_eq!(new.verify(&active, 1001)?.session_epoch, 8);
        assert_eq!(new.verify(&late, 1001), Err(SessionError::Invalid));
        assert_eq!(new.verify(&active, 1599), Err(SessionError::Expired));
        let current = new.mint(id, 9, 1100)?;
        let zone = SessionVerifier::new(new.public_key()).with_previous(old.public_key(), 1000)?;
        assert_eq!(zone.verify(&active, 1660), Err(SessionError::Invalid));
        assert_eq!(zone.verify(&current, 1660)?.account_id, id);
        assert!(
            SessionVerifier::new(new.public_key())
                .verify(&active, 1001)
                .is_err()
        );
        assert!(old.verify(&current, 1100).is_err());
        Ok(())
    }

    #[test]
    fn ed25519_sessions_are_unique_time_bound_and_cannot_downgrade() -> Result<(), SessionError> {
        let signer = ProductionSigner::from_seed(&[7; 32])?;
        let id = AccountId(42);
        let token = signer.mint(id, 5, 1000)?;
        assert_ne!(token, signer.mint(id, 5, 1000)?);
        assert_eq!(
            signer.verify(&token, 1599)?,
            SessionClaims {
                account_id: id,
                session_epoch: 5,
                expires_at_secs: 1600,
            }
        );
        assert_eq!(signer.verify(&token, 1600), Err(SessionError::Expired));
        assert_eq!(signer.verify(&token, 969), Err(SessionError::Invalid));
        assert!(signer.mint(id, 1, u64::MAX).is_err());
        assert!(
            ProductionSigner::from_seed(&[8; 32])?
                .verify(&token, 1000)
                .is_err()
        );
        let legacy = SessionSigner::new([7; 32]);
        assert!(legacy.verify(&token, 1000).is_err());
        assert!(signer.verify(&legacy.mint(id, 2000), 1000).is_err());
        let bytes = base64url_decode(&token).ok_or(SessionError::Invalid)?;
        for offset in 0..TOKEN {
            let mut changed = bytes.clone();
            changed[offset] ^= 1;
            assert_eq!(
                signer.verify(&base64url_encode(&changed), 1000),
                Err(SessionError::Invalid)
            );
        }
        Ok(())
    }
}
