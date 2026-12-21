//! Privy app-bound access proofs. Only configured P-256 signing keys are usable.
//! The header selects a key ID, never a URL, algorithm, or public key.

mod claims;
use crate::crypto::base64url_decode;
use claims::Claims;
pub use claims::{PROVIDERS, VerifiedPrivy, wallet};
use ring::signature::{ECDSA_P256_SHA256_FIXED, UnparsedPublicKey};
use serde::Deserialize;
use std::collections::BTreeMap;

/// Verification errors disclose neither user data nor signature details.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidProof {
    /// Unknown key IDs may cause one bounded refresh from the pinned endpoint.
    UnknownKey,
    /// The credential is invalid or unsuitable for this operation.
    Invalid,
}

use InvalidProof::Invalid;

#[derive(Deserialize)]
struct KeySet {
    keys: Vec<Jwk>,
}

#[derive(Deserialize)]
struct Jwk {
    kid: String,
    kty: String,
    crv: String,
    alg: Option<String>,
    #[serde(rename = "use")]
    usage: Option<String>,
    key_ops: Option<Vec<String>>,
    x: String,
    y: String,
    d: Option<String>,
}

fn valid_key_id(id: &str) -> bool {
    (1..=128).contains(&id.len()) && id.bytes().all(|c| c.is_ascii_graphic())
}

impl Jwk {
    fn point(&self) -> Result<[u8; 65], InvalidProof> {
        if self.kty != "EC"
            || self.crv != "P-256"
            || self.d.is_some()
            || !valid_key_id(&self.kid)
            || self.alg.as_ref().is_some_and(|s| s != "ES256")
            || self.usage.as_ref().is_some_and(|s| s != "sig")
            || self
                .key_ops
                .as_ref()
                .is_some_and(|ops| ops.as_slice() != ["verify"])
        {
            return Err(Invalid);
        }
        let mut point = [0; 65];
        point[0] = 4;
        for (src, dest) in [&self.x, &self.y]
            .into_iter()
            .zip(point[1..].as_chunks_mut::<32>().0)
        {
            let bytes = base64url_decode(src)
                .filter(|b| b.len() == 32)
                .ok_or(Invalid)?;
            dest.copy_from_slice(&bytes);
        }
        Ok(point)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Header {
    alg: String,
    kid: String,
    typ: Option<String>,
}

/// Trusted public keys for exactly one app.
pub struct PrivyJwks {
    app_id: String,
    keys: BTreeMap<String, [u8; 65]>,
}

impl PrivyJwks {
    /// Limit keyset size and reject ambiguous key IDs or mismatched key purposes.
    pub fn parse(app_id: &str, jwks: &[u8]) -> Result<Self, InvalidProof> {
        if jwks.len() > 65_536 || app_id.trim().is_empty() {
            return Err(Invalid);
        }
        let set: KeySet = serde_json::from_slice(jwks).map_err(|_| Invalid)?;
        if !(1..=32).contains(&set.keys.len()) {
            return Err(Invalid);
        }
        let mut keys = BTreeMap::new();
        for key in set.keys {
            let point = key.point()?;
            if keys.insert(key.kid, point).is_some() {
                return Err(Invalid);
            }
        }
        Ok(Self {
            app_id: app_id.to_owned(),
            keys,
        })
    }

    fn authenticate(&self, token: &str, now: u64) -> Result<Claims, InvalidProof> {
        if token.len() > 16_384 {
            return Err(Invalid);
        }
        let (signed, sig) = token.rsplit_once('.').ok_or(Invalid)?;
        let (header, payload) = signed.split_once('.').ok_or(Invalid)?;
        if header.len() > 1024 || payload.contains('.') || sig.len() != 86 {
            return Err(Invalid);
        }
        let header: Header = serde_json::from_slice(&base64url_decode(header).ok_or(Invalid)?)
            .map_err(|_| Invalid)?;
        if header.alg != "ES256"
            || !valid_key_id(&header.kid)
            || header
                .typ
                .is_some_and(|typ| !typ.eq_ignore_ascii_case("JWT"))
        {
            return Err(Invalid);
        }
        let signature = base64url_decode(sig).ok_or(Invalid)?;
        let point = self.keys.get(&header.kid).ok_or(InvalidProof::UnknownKey)?;
        UnparsedPublicKey::new(&ECDSA_P256_SHA256_FIXED, point)
            .verify(signed.as_bytes(), &signature)
            .map_err(|_| Invalid)?;
        let claims: Claims = serde_json::from_slice(&base64url_decode(payload).ok_or(Invalid)?)
            .map_err(|_| Invalid)?;
        claims.validate(&self.app_id, now)?;
        Ok(claims)
    }

    /// Check an access token and, optionally, a separate signed linked-account proof.
    /// Both proofs must identify the same Privy user in this app.
    pub fn verify(
        &self,
        access: &str,
        identity: Option<&str>,
        now: u64,
    ) -> Result<VerifiedPrivy, InvalidProof> {
        let claims = self.authenticate(access, now)?;
        let linked = identity
            .map(|jwt| self.authenticate(jwt, now))
            .transpose()?;
        claims.into_verified(linked)
    }
}

#[cfg(test)]
mod tests;
