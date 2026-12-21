//! Only signed claims can introduce an external identifier.

use super::{Invalid, InvalidProof};
use serde::Deserialize;

/// Launcher order is stable across deployments.
pub const PROVIDERS: [&str; 6] = ["facebook", "google", "steam", "apple", "twitch", "discord"];

/// Canonical EVM comparison key. Syntax alone never proves ownership.
pub fn wallet(address: &str) -> Option<String> {
    let digits = address.strip_prefix("0x")?;
    (digits.len() == 40 && digits.bytes().all(|c| c.is_ascii_hexdigit()))
        .then(|| address.to_ascii_lowercase())
}

fn identifier(value: &str) -> bool {
    (1..=256).contains(&value.len()) && value.bytes().all(|c| c.is_ascii_graphic())
}

#[derive(Deserialize)]
pub(super) struct Claims {
    iss: String,
    aud: String,
    sub: String,
    exp: u64,
    nbf: Option<u64>,
    iat: Option<u64>,
    sid: Option<String>,
    token_use: Option<String>,
    linked_accounts: Option<String>,
    provider: Option<String>,
    provider_subject: Option<String>,
    wallet_address: Option<String>,
    email: Option<String>,
    email_verified: Option<bool>,
}

#[derive(Deserialize)]
struct Link {
    #[serde(rename = "type")]
    kind: String,
    subject: Option<String>,
    address: Option<String>,
    #[serde(alias = "chainType")]
    chain_type: Option<String>,
    #[serde(alias = "walletClientType")]
    wallet_client_type: Option<String>,
}

impl Claims {
    pub(super) fn validate(&self, app_id: &str, now: u64) -> Result<(), InvalidProof> {
        let user = self.sub.strip_prefix("did:privy:").ok_or(Invalid)?;
        if self.iss != "privy.io"
            || self.aud != app_id
            || self.exp <= now
            || self.nbf.is_some_and(|t| t > now)
            || self
                .iat
                .is_some_and(|t| t > now.saturating_add(30) || t >= self.exp)
            || !identifier(user)
            || !user
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
        {
            return Err(Invalid);
        }
        Ok(())
    }

    pub(super) fn into_verified(
        self,
        identity: Option<Self>,
    ) -> Result<VerifiedPrivy, InvalidProof> {
        if self.linked_accounts.is_some()
            || self.token_use.as_deref().is_some_and(|u| u != "access")
            || self.sid.as_deref().is_some_and(|v| !identifier(v))
        {
            return Err(Invalid);
        }
        let mut proof = VerifiedPrivy {
            subject: self.sub,
            email: self.email.filter(|_| self.email_verified == Some(true)),
            wallet: self
                .wallet_address
                .as_deref()
                .map(|addr| wallet(addr).ok_or(Invalid))
                .transpose()?,
            social: Vec::new(),
        };
        match (self.provider, self.provider_subject) {
            (Some(provider), Some(sub)) => proof.add_social(&provider, sub)?,
            (None, None) => {}
            _ => return Err(Invalid),
        }
        if let Some(extra) = identity {
            if extra.sub != proof.subject
                || extra.token_use.as_deref().is_some_and(|v| v != "identity")
                || extra.sid.is_some() && extra.sid != self.sid
            {
                return Err(Invalid);
            }
            let links = extra.linked_accounts.ok_or(Invalid)?;
            let accounts: Vec<Link> = serde_json::from_str(&links).map_err(|_| Invalid)?;
            if accounts.len() > 64 {
                return Err(Invalid);
            }
            for link in accounts {
                proof.add_link(link)?;
            }
        }
        if proof
            .email
            .as_deref()
            .is_some_and(|s| !crate::store::valid_email(s))
        {
            return Err(Invalid);
        }
        Ok(proof)
    }
}

/// A verified subject and its signed profile. No constructor accepts request fields.
pub struct VerifiedPrivy {
    subject: String,
    email: Option<String>,
    wallet: Option<String>,
    social: Vec<(&'static str, String)>,
}

impl VerifiedPrivy {
    /// Canonical login key. Email and wallet are never used to merge accounts.
    pub fn subject(&self) -> &str {
        &self.subject
    }

    /// Verified email, if shared.
    pub fn email(&self) -> Option<&str> {
        self.email.as_deref()
    }

    /// Signed and normalized EVM address, if shared.
    pub fn wallet(&self) -> Option<&str> {
        self.wallet.as_deref()
    }

    /// Verified OAuth provider and external subject pairs.
    pub fn social(&self) -> &[(&'static str, String)] {
        &self.social
    }

    fn add_social(&mut self, provider: &str, subject: String) -> Result<(), InvalidProof> {
        let name = PROVIDERS
            .into_iter()
            .find(|&p| p == provider)
            .ok_or(Invalid)?;
        if !identifier(&subject) {
            return Err(Invalid);
        }
        if !self.social.iter().any(|(p, s)| *p == name && *s == subject) {
            self.social.push((name, subject));
        }
        Ok(())
    }

    fn add_link(&mut self, link: Link) -> Result<(), InvalidProof> {
        let address = link.address.as_deref();
        match link.kind.as_str() {
            "wallet" if link.chain_type.as_deref() == Some("ethereum") => {
                let address = wallet(address.ok_or(Invalid)?).ok_or(Invalid)?;
                if self.wallet.is_none() || link.wallet_client_type.as_deref() == Some("privy") {
                    self.wallet = Some(address);
                }
            }
            "email" => self.email = Some(link.address.ok_or(Invalid)?),
            kind => {
                let provider = kind.strip_suffix("_oauth").unwrap_or(kind);
                if PROVIDERS.contains(&provider) {
                    self.add_social(provider, link.subject.ok_or(Invalid)?)?;
                }
            }
        }
        Ok(())
    }
}
