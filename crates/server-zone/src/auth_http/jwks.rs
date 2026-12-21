//! Only operator-configured JWKS sources are trusted. Never follow token key URLs.

use super::{Failure, keys::setting, now};
use auth::privy::{InvalidProof, PrivyJwks, VerifiedPrivy};
use axum::http::StatusCode;
use reqwest::{Client, Url, redirect::Policy};
use std::{io, net::IpAddr, time::Duration};
use tokio::{
    sync::{Mutex, RwLock},
    time::Instant,
};

const INVALID: Failure = (StatusCode::UNAUTHORIZED, "invalid_privy_token");
const UNAVAILABLE: Failure = (StatusCode::SERVICE_UNAVAILABLE, "privy_unavailable");
const CACHE_TTL: Duration = Duration::from_secs(600);
const COOLDOWN: Duration = Duration::from_secs(30);

#[derive(Default)]
struct Cache {
    keys: Option<(PrivyJwks, Instant)>,
    attempted: Option<Instant>,
}

struct Remote {
    client: Client,
    url: Url,
    cache: RwLock<Cache>,
    refresh: Mutex<()>,
}

enum Trust {
    Static(PrivyJwks),
    Remote(Box<Remote>),
}

pub(super) struct Privy {
    pub(super) app: String,
    trust: Trust,
}

fn config_error() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidInput,
        "invalid Privy app ID or JWKS configuration",
    )
}

impl Privy {
    pub(super) fn from_env(production: bool) -> io::Result<Option<Self>> {
        let app = setting("SOLVANE_PRIVY_APP_ID")?.or(setting("PRIVY_APP_ID")?);
        Self::configure(
            app,
            setting("SOLVANE_PRIVY_JWKS_JSON")?,
            setting("SOLVANE_PRIVY_JWKS_URL")?.or(setting("PRIVY_JWKS_URL")?),
            production,
        )
    }

    pub(super) fn configure(
        app: Option<String>,
        json: Option<String>,
        url: Option<String>,
        production: bool,
    ) -> io::Result<Option<Self>> {
        let Some(app) = app else {
            return if json.is_none() && url.is_none() {
                Ok(None)
            } else {
                Err(config_error())
            };
        };
        if !(1..=128).contains(&app.len())
            || !app
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
            || json.is_some() && url.is_some()
        {
            return Err(config_error());
        }
        let trust = if let Some(raw) = json {
            Trust::Static(PrivyJwks::parse(&app, raw.as_bytes()).map_err(|_| config_error())?)
        } else {
            let url =
                url.unwrap_or_else(|| format!("https://auth.privy.io/api/v1/apps/{app}/jwks.json"));
            let url = Url::parse(&url).map_err(|_| config_error())?;
            let local = !production
                && url.scheme() == "http"
                && url.host_str().is_some_and(|s| {
                    s.trim_matches(['[', ']'])
                        .parse::<IpAddr>()
                        .is_ok_and(|ip| ip.is_loopback())
                });
            if (!local && url.scheme() != "https")
                || !url.username().is_empty()
                || url.password().is_some()
                || url.fragment().is_some()
                || url.host().is_none()
            {
                return Err(config_error());
            }
            let client = Client::builder()
                .redirect(Policy::none())
                .https_only(!local)
                .no_proxy()
                .timeout(Duration::from_secs(2))
                .build()
                .map_err(|_| config_error())?;
            Trust::Remote(Box::new(Remote {
                client,
                url,
                cache: RwLock::default(),
                refresh: Mutex::new(()),
            }))
        };
        Ok(Some(Self { app, trust }))
    }

    pub(super) async fn verify(
        &self,
        access: &str,
        profile: Option<&str>,
    ) -> Result<VerifiedPrivy, Failure> {
        match &self.trust {
            Trust::Static(keys) => keys.verify(access, profile, now()?).map_err(|_| INVALID),
            Trust::Remote(remote) => remote.verify(&self.app, access, profile).await,
        }
    }
}

impl Remote {
    async fn fetch(&self, app: &str) -> Result<PrivyJwks, Failure> {
        let mut response = self
            .client
            .get(self.url.clone())
            .send()
            .await
            .map_err(|_| UNAVAILABLE)?;
        if !response.status().is_success() {
            return Err(UNAVAILABLE);
        }
        let mut data = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(|_| UNAVAILABLE)? {
            if data.len() + chunk.len() > 65_536 {
                return Err(UNAVAILABLE);
            }
            data.extend_from_slice(&chunk);
        }
        PrivyJwks::parse(app, &data).map_err(|_| UNAVAILABLE)
    }

    async fn cached(
        &self,
        access: &str,
        profile: Option<&str>,
        locked: bool,
    ) -> Result<Option<VerifiedPrivy>, Failure> {
        let cache = self.cache.read().await;
        let cooldown = locked && cache.attempted.is_some_and(|t| t.elapsed() < COOLDOWN);
        let Some((keys, _)) = cache.keys.as_ref().filter(|(_, t)| t.elapsed() < CACHE_TTL) else {
            return if cooldown { Err(UNAVAILABLE) } else { Ok(None) };
        };
        match keys.verify(access, profile, now()?) {
            Ok(proof) => Ok(Some(proof)),
            Err(InvalidProof::UnknownKey) if !cooldown => Ok(None),
            Err(_) => Err(INVALID),
        }
    }

    async fn verify(
        &self,
        app: &str,
        access: &str,
        profile: Option<&str>,
    ) -> Result<VerifiedPrivy, Failure> {
        if let Some(proof) = self.cached(access, profile, false).await? {
            return Ok(proof);
        }
        let _guard = self.refresh.lock().await;
        if let Some(proof) = self.cached(access, profile, true).await? {
            return Ok(proof);
        }
        self.cache.write().await.attempted = Some(Instant::now());
        let keys = self.fetch(app).await?;
        let verified = keys.verify(access, profile, now()?).map_err(|_| INVALID);
        self.cache.write().await.keys = Some((keys, Instant::now()));
        verified
    }
}
