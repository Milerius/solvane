//! HTTP/3 endpoint for a world.v8 control stream and independent pose datagrams.
//! The existing WebSocket upgrade stays available even on a TCP-only deployment.
mod budget;
mod session;
mod steering;
pub(crate) mod wire;
pub(crate) use steering::Steering;

use crate::{accounts::Accounts, auth_http::Auth, delta::MAX_BYTES, world_room::Mailbox};
use axum::{Json, extract::State};
use serde_json::{Value, json};
use std::{
    env, io,
    net::SocketAddr,
    sync::{Arc, atomic::Ordering},
    time::Duration,
};
use tokio::{sync::Semaphore, task::JoinSet, time::timeout};
use wtransport::{
    Endpoint, Identity, ServerConfig, VarInt,
    endpoint::{IncomingSession, endpoint_side::Server},
    tls::rustls,
};

const PATH: &str = "/wt/world";
const HELLO: Duration = Duration::from_secs(3);

#[derive(Default, Clone)]
pub(super) struct Descriptor {
    pub wt_url: Option<String>,
    pin: Option<String>,
}

pub(super) async fn discovery(State(accounts): State<Accounts>) -> Json<Value> {
    let d = &accounts.deployment;
    let enabled =
        d.transport.wt_url.is_some() && !accounts.runtime.draining.load(Ordering::Acquire);
    Json(json!({
        "webtransport_enabled":enabled,
        "wt_url":d.transport.wt_url,
        "cert_sha256_base64":d.transport.pin,
        "ws_fallback":"/ws/world",
        "region":d.region.name(),
        "protocol_version":proto::WORLD_PROTOCOL_VERSION,
    }))
}

pub(super) struct Listener {
    server: Endpoint<Server>,
    policy: Arc<Policy>,
}

struct Policy {
    authority: String,
    origins: Vec<String>,
}

fn setting(name: &str) -> io::Result<Option<String>> {
    match env::var(name) {
        Ok(v) if !v.is_empty() => Ok(Some(v)),
        Err(env::VarError::NotPresent) => Ok(None),
        _ => Err(io::Error::other(format!("invalid {name}"))),
    }
}

fn config(bind: SocketAddr, identity: &Identity) -> io::Result<ServerConfig> {
    // Surface invalid key/chain pairs as boot errors before starting the listener.
    let certs = identity
        .certificate_chain()
        .as_slice()
        .iter()
        .map(|c| rustls::pki_types::CertificateDer::from(c.der().to_vec()))
        .collect();
    let key =
        rustls::pki_types::PrivateKeyDer::try_from(identity.private_key().secret_der().to_vec())
            .map_err(io::Error::other)?;
    let mut tls = rustls::ServerConfig::builder_with_protocol_versions(&[&rustls::version::TLS13])
        .with_no_client_auth()
        .with_single_cert(certs, key)
        .map_err(io::Error::other)?;
    tls.alpn_protocols = vec![b"h3".to_vec()];
    Ok(ServerConfig::builder()
        .with_bind_address(bind)
        .with_custom_tls(tls)
        .build())
}

pub(super) fn authority(value: &str) -> io::Result<String> {
    let parsed = value
        .parse::<axum::http::uri::Authority>()
        .map_err(io::Error::other)?;
    if parsed.host().is_empty()
        || value.contains('@')
        || !value.is_ascii()
        || (parsed.port().is_none() && parsed.host() != value)
        || parsed.port().is_some_and(|p| p.as_u16() == 0)
    {
        return Err(io::Error::other("invalid WT authority"));
    }
    Ok(parsed.as_str().to_ascii_lowercase())
}

impl Policy {
    fn new(bind: SocketAddr, http: SocketAddr, production: bool) -> io::Result<Self> {
        let public = setting("SOLVANE_WT_AUTHORITY")?;
        if bind.ip().is_unspecified() && public.is_none() {
            return Err(io::Error::other(
                "set SOLVANE_WT_AUTHORITY for a wildcard bind",
            ));
        }
        let default = if bind.port() == 443 {
            SocketAddr::new(bind.ip(), 443)
                .to_string()
                .trim_end_matches(":443")
                .to_owned()
        } else {
            bind.to_string()
        };
        let authority = authority(public.as_deref().unwrap_or(&default))?;
        let origins = if let Some(origin) = setting("SOLVANE_WT_ORIGIN")? {
            let host = origin
                .strip_prefix("https://")
                .ok_or_else(|| io::Error::other("invalid WT origin"))?;
            vec![format!("https://{}", self::authority(host)?)]
        } else if production {
            vec![format!("https://{authority}")]
        } else {
            vec![
                format!("http://{http}"),
                format!("https://{http}"),
                format!("http://localhost:{}", http.port()),
                format!("https://{authority}"),
            ]
        };
        Ok(Self { authority, origins })
    }

    fn accepts(&self, host: &str, origin: Option<&str>) -> bool {
        self.authority.eq_ignore_ascii_case(host)
            && origin.is_some_and(|s| {
                self.origins
                    .iter()
                    .any(|allowed| allowed.eq_ignore_ascii_case(s))
            })
    }
}

impl Listener {
    pub async fn bind(auth: &mut Auth, http: SocketAddr) -> io::Result<Option<Self>> {
        let addr = setting("SOLVANE_WT_BIND")?;
        let cert = env::var_os("SOLVANE_WT_CERT");
        let key = env::var_os("SOLVANE_WT_KEY");
        let prod = auth.production();
        if addr.as_deref() == Some("off")
            || (addr.is_none()
                && cert.is_none()
                && key.is_none()
                && (prod || !http.ip().is_loopback()))
        {
            return Ok(None);
        }
        let bind = match addr {
            Some(addr) => addr.parse::<SocketAddr>().map_err(io::Error::other)?,
            None => SocketAddr::new(
                http.ip(),
                if prod {
                    443
                } else if http.port() == 4200 {
                    4433
                } else {
                    0
                },
            ),
        };
        let pinned = cert.is_none() && key.is_none();
        let identity = match (cert, key) {
            (Some(cert), Some(key)) => Identity::load_pemfiles(cert, key)
                .await
                .map_err(io::Error::other)?,
            (None, None) if !prod && bind.ip().is_loopback() && http.ip().is_loopback() => {
                Identity::self_signed_builder()
                    .subject_alt_names(["localhost", "127.0.0.1", "::1"])
                    .from_now_utc()
                    .validity_days(10)
                    .build()
                    .map_err(io::Error::other)?
            }
            _ => {
                return Err(io::Error::other(
                    "WebTransport requires both SOLVANE_WT_CERT and SOLVANE_WT_KEY",
                ));
            }
        };
        if !prod && !bind.ip().is_loopback() {
            return Err(io::Error::other("dev WT requires loopback"));
        }
        let leaf = identity
            .certificate_chain()
            .as_slice()
            .first()
            .ok_or_else(|| io::Error::other("empty WT chain"))?;
        // A 32-byte SHA-256 pin has exactly one padding character in standard Base64.
        let pin = pinned.then(|| {
            let hash = auth::crypto::base64url_encode(leaf.hash().as_ref());
            hash.replace('-', "+").replace('_', "/") + "="
        });
        let server = match Endpoint::server(config(bind, &identity)?) {
            Ok(server) => server,
            Err(e) if pinned && env::var_os("SOLVANE_WT_BIND").is_none() => {
                eprintln!("UDP unavailable, serving WebSocket only: {e}");
                return Ok(None);
            }
            Err(e) => return Err(e),
        };
        let policy = Arc::new(Policy::new(server.local_addr()?, http, prod)?);
        auth.accounts.deployment.transport = Descriptor {
            wt_url: Some(format!("https://{}{PATH}", policy.authority)),
            pin,
        };
        Ok(Some(Self { server, policy }))
    }

    pub fn spawn(self, auth: Arc<Auth>, room: Mailbox) {
        let mut stop = auth.accounts.runtime.sockets.register();
        tokio::spawn(async move {
            let mut tasks = JoinSet::new();
            let pending = Arc::new(Semaphore::new(256));
            loop {
                let incoming = tokio::select! {
                    _ = stop.wait_for(|done| *done) => break,
                    _ = tasks.join_next(), if !tasks.is_empty() => continue,
                    next = self.server.accept() => next,
                };
                let Ok(credit) = pending.clone().try_acquire_owned() else {
                    incoming.refuse();
                    continue;
                };
                let runtime = &auth.accounts.runtime;
                if runtime.draining.load(Ordering::Acquire)
                    || !runtime.quic(incoming.remote_address().ip())
                {
                    incoming.refuse();
                    continue;
                }
                let (auth, room, policy) = (auth.clone(), room.clone(), self.policy.clone());
                tasks.spawn(async move {
                    let Ok(Some(connection)) = timeout(HELLO, accept(incoming, &policy)).await
                    else {
                        return;
                    };
                    let auth_result =
                        timeout(HELLO, session::authenticate(&connection, &auth)).await;
                    drop(credit);
                    if let Ok(Ok(client)) = auth_result {
                        session::run(&connection, client, &auth, room).await;
                        connection.close(VarInt::from_u32(0), b"closed");
                    } else {
                        connection.close(VarInt::from_u32(1), b"invalid_session");
                    }
                });
            }
            self.server.close(VarInt::from_u32(0), b"draining");
            tasks.shutdown().await;
            let _ = timeout(crate::delivery::STALL, self.server.wait_idle()).await;
            drop(stop);
        });
    }
}

async fn accept(incoming: IncomingSession, policy: &Policy) -> Option<wtransport::Connection> {
    let request = incoming.await.ok()?;
    if request.path() != PATH {
        request.not_found().await;
        return None;
    }
    if !policy.accepts(request.authority(), request.origin()) {
        request.forbidden().await;
        return None;
    }
    let c = request.accept().await.ok()?;
    if c.max_datagram_size().is_none_or(|n| n < MAX_BYTES) {
        c.close(VarInt::from_u32(2), b"datagrams required");
        return None;
    }
    Some(c)
}
