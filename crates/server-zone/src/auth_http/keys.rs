//! Load all signing material before opening a database or binding a port.

use super::{Failure, INVALID_SESSION, SESSION_SECS, UNAVAILABLE, now};
use crate::sharding::Region;
use auth::{
    Account, ProductionSigner, SessionClaims, SessionSigner,
    crypto::{base64url_decode, hmac_sha256, sha256},
};
use std::{env, io, io::ErrorKind::InvalidInput};

const DEV_KEY: &str = "gaming-local-dev-only";

enum Backend {
    Development(SessionSigner),
    Production(Box<ProductionSigner>),
}

pub(super) struct Keys {
    signing: Backend,
    retry_key: [u8; 32],
}

fn invalid() -> io::Error {
    io::Error::new(
        InvalidInput,
        "provide strong SESSION_SECRET or a random 32-byte SOLVANE_ED25519_SEED (hex or base64)",
    )
}

pub(super) fn setting(key: &str) -> io::Result<Option<String>> {
    match env::var(key) {
        Ok(v) => Ok(Some(v)),
        Err(env::VarError::NotPresent) => Ok(None),
        Err(_) => Err(io::Error::new(InvalidInput, format!("invalid {key}"))),
    }
}

// Reject obvious placeholders. The operator must use an OS-generated random secret.
fn strong(bytes: &[u8]) -> bool {
    if bytes.len() < 32 || bytes.len() > 1024 {
        return false;
    }
    let mut seen = [false; 256];
    for &byte in bytes {
        seen[usize::from(byte)] = true;
    }
    // Exclude sequential example keys and alphabet runs, including their
    // base64/hex forms after decoding. Entropy still requires a secure RNG.
    if bytes.windows(16).any(|run| {
        let step = run[1].wrapping_sub(run[0]);
        run.windows(2)
            .all(|pair| pair[1].wrapping_sub(pair[0]) == step)
    }) {
        return false;
    }
    seen.into_iter().filter(|v| *v).count() >= 12
        && !(1..=bytes.len() / 2).any(|n| bytes[n..] == bytes[..bytes.len() - n])
}

fn parse_seed(value: &str) -> io::Result<[u8; 32]> {
    let seed: [u8; 32] = if value.len() == 64 {
        // from_str_radix also accepts a leading sign on each byte.
        if !value.is_ascii() || value.contains('+') {
            return Err(invalid());
        }
        let mut bytes = [0; 32];
        for (i, dst) in bytes.iter_mut().enumerate() {
            *dst = u8::from_str_radix(&value[2 * i..2 * i + 2], 16).map_err(|_| invalid())?;
        }
        bytes
    } else {
        let text = value.strip_suffix('=').unwrap_or(value);
        if text.len() != 43 || (text.contains(['+', '/']) && text.contains(['-', '_'])) {
            return Err(invalid());
        }
        let text = text.replace('+', "-").replace('/', "_");
        base64url_decode(&text)
            .and_then(|b| b.try_into().ok())
            .ok_or_else(invalid)?
    };
    strong(&seed).then_some(seed).ok_or_else(invalid)
}

// Newly partitioned ledgers may allocate identical account IDs and epochs.
// Keep the original key on an unpartitioned installation only.
fn regional(key: [u8; 32], region: Option<Region>) -> [u8; 32] {
    region.map_or(key, |r| {
        let domain = format!("solvane/region/v1/{}", r.name());
        hmac_sha256(&key, domain.as_bytes())
    })
}

impl Keys {
    pub(super) fn from_env(bind: &str, region: Option<Region>) -> io::Result<Self> {
        let secret = setting("SESSION_SECRET")?;
        let mut keys = Self::configure_for(
            region,
            setting("SOLVANE_ENV")?.as_deref(),
            secret.as_deref(),
            setting("SOLVANE_ED25519_SEED")?.as_deref(),
            setting("DEV_AUTH_PROVIDERS")?.as_deref(),
        )?;
        if !keys.production()
            && secret
                .as_deref()
                .is_none_or(|value| value.trim() == DEV_KEY)
            && !loopback(bind)
        {
            return Err(io::Error::new(
                InvalidInput,
                "public DEV-ONLY key requires a loopback BIND_ADDR",
            ));
        }
        keys.previous(
            setting("SOLVANE_ED25519_PREVIOUS_PUBLIC_KEY")?.as_deref(),
            setting("SOLVANE_ED25519_ROTATED_AT")?.as_deref(),
        )?;
        Ok(keys)
    }

    fn previous(&mut self, public: Option<&str>, time: Option<&str>) -> io::Result<()> {
        let bad = || {
            io::Error::new(
                InvalidInput,
                "invalid previous Ed25519 public key or rotation time",
            )
        };
        match (&mut self.signing, public, time) {
            (_, None, None) => Ok(()),
            (Backend::Production(signer), Some(key), Some(at)) => {
                let cutover = at.parse::<u64>().map_err(|_| bad())?;
                if cutover > now().map_err(|_| bad())? {
                    return Err(bad());
                }
                signer
                    .rotate_from(parse_seed(key).map_err(|_| bad())?, cutover)
                    .map_err(|_| bad())
            }
            _ => Err(bad()),
        }
    }

    #[cfg(test)]
    pub(super) fn configure(
        mode: Option<&str>,
        secret: Option<&str>,
        seed: Option<&str>,
        mocks: Option<&str>,
    ) -> io::Result<Self> {
        Self::configure_for(None, mode, secret, seed, mocks)
    }

    fn configure_for(
        region: Option<Region>,
        mode: Option<&str>,
        secret: Option<&str>,
        seed: Option<&str>,
        mocks: Option<&str>,
    ) -> io::Result<Self> {
        match mode {
            None | Some("dev") => {
                if secret.is_some_and(|s| s.trim().is_empty()) {
                    return Err(invalid());
                }
                if secret.is_none() {
                    eprintln!("WARNING: using a public DEV-ONLY signing key.");
                }
                return Ok(Self::development_for(
                    secret.unwrap_or(DEV_KEY).as_bytes(),
                    region,
                ));
            }
            Some("prod") if matches!(mocks, None | Some("0")) => {}
            _ => {
                return Err(io::Error::new(
                    InvalidInput,
                    "invalid SOLVANE_ENV or development providers enabled in production",
                ));
            }
        }
        if secret.is_some_and(|s| {
            !strong(s.as_bytes())
                || s.trim() != s
                || s.contains(DEV_KEY)
                || s.chars().any(char::is_control)
        }) {
            return Err(invalid());
        }
        let material = match seed {
            Some(s) => parse_seed(s)?,
            None => hmac_sha256(
                secret.ok_or_else(invalid)?.as_bytes(),
                b"solvane/ed25519/v3",
            ),
        };
        let material = regional(material, region);
        let signer = ProductionSigner::from_seed(&material).map_err(|_| invalid())?;
        Ok(Self {
            signing: Backend::Production(Box::new(signer)),
            retry_key: hmac_sha256(&material, b"solvane/guest-retry/v3"),
        })
    }

    #[cfg(test)]
    pub(super) fn development(secret: &[u8]) -> Self {
        Self::development_for(secret, None)
    }

    fn development_for(secret: &[u8], region: Option<Region>) -> Self {
        Self {
            signing: Backend::Development(SessionSigner::new(regional(sha256(secret), region))),
            retry_key: regional(hmac_sha256(secret, b"guest-retry"), region),
        }
    }

    pub(super) fn production(&self) -> bool {
        matches!(self.signing, Backend::Production(_))
    }

    pub(super) fn verify(&self, token: &str) -> Result<SessionClaims, Failure> {
        let at = now()?;
        match &self.signing {
            Backend::Development(key) => key.verify(token, at),
            Backend::Production(key) => key.verify(token, at),
        }
        .map_err(|_| INVALID_SESSION)
    }

    pub(super) fn mint(&self, account: &Account) -> Result<String, Failure> {
        let at = now()?;
        match &self.signing {
            Backend::Development(key) => {
                Ok(key.mint_with_epoch(account.id, account.session_epoch, at + SESSION_SECS))
            }
            Backend::Production(key) => key
                .mint(account.id, account.session_epoch, at)
                .map_err(|_| UNAVAILABLE),
        }
    }

    pub(super) fn retry_signer(&self, request_id: u64) -> SessionSigner {
        SessionSigner::new(hmac_sha256(&self.retry_key, &request_id.to_be_bytes()))
    }
}

fn loopback(addr: &str) -> bool {
    addr.parse::<std::net::SocketAddr>()
        .is_ok_and(|s| s.ip().to_canonical().is_loopback())
        || addr
            .strip_prefix("localhost:")
            .is_some_and(|port| port.parse::<u16>().is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;
    use auth::crypto::base64url_encode;

    #[test]
    fn public_development_key_is_confined_to_local_listeners() {
        for addr in [
            "127.0.0.1:0",
            "127.1.2.3:1234",
            "[::1]:4200",
            "localhost:4200",
        ] {
            assert!(loopback(addr));
        }
        for addr in [
            "0.0.0.0:0",
            "[::]:4200",
            "localhost.invalid:4000",
            "localhost:-1",
        ] {
            assert!(!loopback(addr));
        }
    }

    #[test]
    fn rotation_settings_require_a_previous_public_key_and_an_actual_cutover() {
        let seed = base64url_encode(&sha256(b"test seed"));
        let old = ProductionSigner::from_seed(&sha256(b"old seed")).unwrap();
        let key = base64url_encode(&old.public_key());
        let mut keys = Keys::configure(Some("prod"), None, Some(&seed), None).unwrap();
        let time = now().unwrap();
        let token = old.mint(kernel::AccountId(17), 3, time - 1).unwrap();
        assert!(keys.verify(&token).is_err());
        assert!(keys.previous(Some(&key), None).is_err());
        assert!(keys.previous(None, Some("1")).is_err());
        assert!(keys.previous(Some(&key), Some("invalid")).is_err());
        assert!(keys.previous(Some(&key), Some("0")).is_err());
        assert!(keys.previous(Some("bad key"), Some("1")).is_err());
        assert!(
            keys.previous(Some(&key), Some(&(time + 3600).to_string()))
                .is_err()
        );
        keys.previous(Some(&key), Some(&time.to_string())).unwrap();
        assert_eq!(keys.verify(&token).unwrap().session_epoch, 3);
    }

    #[test]
    fn key_encodings_round_trip_and_reject_signs_or_mixed_alphabets() {
        use std::fmt::Write;
        let mut raw = sha256(b"key encoding fixture");
        raw[..3].copy_from_slice(&[0x0f, 0xff, 0xff]);
        let mut hex = String::new();
        for byte in raw {
            write!(hex, "{byte:02x}").unwrap();
        }
        let url = base64url_encode(&raw);
        let standard = url.replace('-', "+").replace('_', "/");
        for value in [
            &hex,
            &hex.to_ascii_uppercase(),
            &url,
            &format!("{standard}="),
        ] {
            assert_eq!(parse_seed(value).unwrap(), raw);
        }
        // A leading plus on a hex byte is accepted by integer parsing, but
        // key files must contain two hex digits for every byte.
        hex.replace_range(..1, "+");
        assert!(parse_seed(&hex).is_err());
        assert!(parse_seed(&"é".repeat(32)).is_err());
        assert!(parse_seed(&url.replacen('_', "/", 1)).is_err());
        assert!(parse_seed(&format!("{}!", &standard[..42])).is_err());
        assert!(parse_seed(&format!("{standard}==")).is_err());
    }

    #[test]
    fn production_refuses_fallback_weak_secrets_unknown_modes_and_mock_providers() {
        fn prod(secret: Option<&str>, key: Option<&str>) -> io::Result<Keys> {
            Keys::configure(Some("prod"), secret, key, None)
        }
        let seed = base64url_encode(&sha256(b"test seed"));
        for bad in [
            None,
            Some(""),
            Some(DEV_KEY),
            Some("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
            Some("0123456789abcdef0123456789abcdef"),
            Some("abcdefghijklmnopqrstuvwxyz0123456789"),
            Some("VZPpT90cyYwYAj2ghg\neXyx4WWJO7lYrTT6J"),
        ] {
            assert!(prod(bad, None).is_err());
        }
        for bad in [
            "",
            "wrong",
            &"0".repeat(64),
            &"G".repeat(64),
            &base64url_encode(&[1; 32]),
            "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f",
        ] {
            assert!(prod(Some(&seed), Some(bad)).is_err());
        }
        assert!(prod(Some("weak"), Some(&seed)).is_err());
        assert!(prod(None, Some(&seed)).unwrap().production());
        assert!(prod(Some(&seed), None).unwrap().production());
        assert!(Keys::configure(Some("production"), None, None, None).is_err());
        assert!(Keys::configure(Some("prod"), None, Some(&seed), Some("1")).is_err());
        assert!(
            !Keys::configure(None, None, None, None)
                .unwrap()
                .production()
        );
        assert!(Keys::configure(Some("dev"), Some(" "), None, None).is_err());
    }
}
