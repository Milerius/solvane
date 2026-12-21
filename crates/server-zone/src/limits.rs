//! Admission is charged before the database or room mailbox. An address always
//! comes from the socket. Proxy-supplied forwarding headers are not credentials.

use crate::{
    auth_http::{Auth, bearer},
    quota::{Bucket, Rate},
};
use axum::{
    extract::{ConnectInfo, Request, State},
    http::{Method, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use kernel::AccountId;
use proto::WorldClientIntent as Intent;
use std::{
    collections::HashMap,
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::Duration,
};
use tokio::time::Instant;

#[derive(Default)]
pub(super) struct Runtime {
    pub draining: AtomicBool,
    pub sockets: crate::shutdown::Sockets,
    pub rate_limited_total: AtomicU64,
    pub shadow_muted_total: AtomicU64,
    pub antibot: crate::antibot::Monitor,
    pub field_shards: std::sync::atomic::AtomicUsize,
    pub dungeon_shards: std::sync::atomic::AtomicUsize,
    pub shard_handoffs: AtomicU64,
    pub world_tick: AtomicU64,
    limits: Mutex<Table>,
}

/// Network of the connected peer, recorded by [`admit`] for every request.
#[derive(Clone, Copy)]
pub(super) struct Peer(pub IpAddr);

impl Peer {
    // A private or loopback peer is our own TLS proxy. It stands for every
    // player at once, so a budget there would lock out all of them together.
    fn is_proxy(self) -> bool {
        match self.0 {
            IpAddr::V4(ip) => {
                let carrier = ip.octets()[0] == 100 && ip.octets()[1] & 0xc0 == 64;
                ip.is_loopback() || ip.is_private() || ip.is_link_local() || carrier
            }
            IpAddr::V6(ip) => {
                // Masked to its /64, the loopback address reads as unspecified.
                ip.is_loopback()
                    || ip.is_unspecified()
                    || ip.is_unique_local()
                    || ip.is_unicast_link_local()
            }
        }
    }
}

#[derive(Clone, Copy, Hash, Eq, PartialEq)]
enum Principal {
    Address(IpAddr),
    Owner(AccountId),
    Login([u8; 32]),
    Privy([u8; 32]),
    Overflow,
}

#[derive(Clone, Copy, Hash, Eq, PartialEq)]
enum Class {
    Login,
    Revoke,
    Write,
    Read,
    Movement,
    Action,
    Chat,
    Emote,
    Upgrade,
    Session,
    Guest,
}

impl Class {
    // Keep enough headroom for reconnect replays and multi-action turns.
    // Reads never consume mutation credit.
    const fn rate(self) -> Rate {
        match self {
            // The client only reconnects on a click, so sessions pace like logins.
            Self::Login | Self::Session => Rate::every(2000, 16),
            Self::Revoke | Self::Chat => Rate::every(1000, 16),
            Self::Write => Rate::every(150, 48),
            Self::Read => Rate::every(50, 96),
            Self::Movement => Rate::every(40, 60),
            Self::Action => Rate::every(80, 64),
            Self::Emote => Rate::every(500, 12),
            Self::Upgrade => Rate::every(250, 16),
            // Counts new durable rosters, never retries of an existing guest.
            Self::Guest => Rate::every(20_000, 32),
        }
    }

    fn http(path: &str, method: &Method) -> Option<Self> {
        match path {
            "/ws/world" | "/ws" => Some(Self::Upgrade),
            "/api/chat" if method == Method::POST => Some(Self::Chat),
            "/api/auth/logout" if method == Method::POST => Some(Self::Revoke),
            p if p.starts_with("/api/auth/") && method == Method::POST => Some(Self::Login),
            p if p.starts_with("/api/") && method != Method::GET => Some(Self::Write),
            p if p.starts_with("/api/") => Some(Self::Read),
            _ => None,
        }
    }
}

impl Principal {
    // An address is evidence of a shared household, campus or carrier, never
    // of one person. It gets more room and is only ever slowed for a while.
    fn rate(self, class: Class) -> Rate {
        class.rate().times(if matches!(self, Self::Address(_)) {
            2
        } else {
            1
        })
    }
}

#[derive(Default)]
struct Table {
    entries: HashMap<(Principal, Class), Bucket>,
    swept: Option<Instant>,
}

impl Table {
    fn charge(&mut self, principal: Principal, class: Class, now: Instant) -> Result<(), u64> {
        if self
            .swept
            .is_none_or(|t| now.duration_since(t) > Duration::from_secs(60))
        {
            self.entries
                .retain(|(who, class), b| !b.refilled(now, who.rate(*class)));
            self.swept = Some(now);
        }
        let key =
            if self.entries.len() >= 100_000 && !self.entries.contains_key(&(principal, class)) {
                Principal::Overflow
            } else {
                principal
            };
        self.entries
            .entry((key, class))
            .or_insert_with(|| Bucket::full(now))
            .take(now, key.rate(class), 1)
    }
}

impl Runtime {
    fn charge(&self, who: Principal, class: Class) -> Result<(), u64> {
        self.limits
            .lock()
            .map_err(|_| 1_u64)?
            .charge(who, class, Instant::now())
    }

    pub fn login(&self, identifier: &str) -> Result<(), u64> {
        let id = auth::crypto::sha256(identifier.trim().to_lowercase().as_bytes());
        self.charge(Principal::Login(id), Class::Login)
    }

    // A verified, case-sensitive DID has its own budget across addresses and
    // token renewals, including before its first account has been provisioned.
    pub fn privy(&self, identity: &auth::privy::VerifiedPrivy) -> Result<(), u64> {
        let id = auth::crypto::sha256(identity.subject().as_bytes());
        self.charge(Principal::Privy(id), Class::Login)
    }

    /// Charge a new durable guest to its network. Automated rosters start here.
    /// Behind a proxy only the shared login budget applies.
    pub fn guest(&self, peer: Peer) -> Result<(), u64> {
        if peer.is_proxy() {
            return Ok(());
        }
        self.charge(Principal::Address(peer.0), Class::Guest)
    }

    /// Charge an authenticated play session, whichever transport carries it.
    pub fn session(&self, owner: AccountId) -> bool {
        let admitted = self.charge(Principal::Owner(owner), Class::Session).is_ok();
        if !admitted {
            self.limited();
        }
        admitted
    }

    pub fn shadow_muted(&self, owner: AccountId) {
        self.shadow_muted_total.fetch_add(1, Ordering::Relaxed);
        eprintln!("chat: account {} shadow muted", owner.0);
    }

    pub fn quic(&self, ip: IpAddr) -> bool {
        self.charge(Principal::Address(network(ip)), Class::Upgrade)
            .is_ok()
    }

    pub fn ordered(&self, owner: AccountId, chat: bool, read: bool) -> bool {
        let class = if chat {
            Class::Chat
        } else if read {
            Class::Read
        } else {
            Class::Write
        };
        if self.charge(Principal::Owner(owner), class).is_err() {
            self.limited();
            return false;
        }
        true
    }

    pub fn limited(&self) {
        self.rate_limited_total.fetch_add(1, Ordering::Relaxed);
    }

    pub fn retry(&self, seconds: u64) -> Response {
        self.limited();
        (
            StatusCode::TOO_MANY_REQUESTS,
            [(header::RETRY_AFTER, seconds.to_string())],
            "rate_limited",
        )
            .into_response()
    }
}

fn network(ip: IpAddr) -> IpAddr {
    match ip.to_canonical() {
        IpAddr::V6(v6) => IpAddr::V6(Ipv6Addr::from(u128::from(v6) & (u128::MAX << 64))),
        ip @ IpAddr::V4(_) => ip,
    }
}

pub(super) async fn admit(State(auth): State<Arc<Auth>>, mut req: Request, next: Next) -> Response {
    let ip = req
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map_or(IpAddr::V4(Ipv4Addr::LOCALHOST), |addr| addr.0.ip());
    let peer = Peer(network(ip));
    req.extensions_mut().insert(peer);
    let runtime = &auth.accounts.runtime;
    let path = req.uri().path();
    if runtime.draining.load(Ordering::Acquire) && path != "/health" {
        return (StatusCode::SERVICE_UNAVAILABLE, "draining").into_response();
    }
    let has_bearer = req.headers().contains_key(header::AUTHORIZATION);
    if let Some(class) =
        Class::http(path, req.method()).or_else(|| has_bearer.then_some(Class::Read))
    {
        if let Err(delay) = runtime.charge(Principal::Address(peer.0), class) {
            return runtime.retry(delay);
        }
        let token = if path == "/ws/world" {
            crate::world_ws::session_token(req.headers()).ok().flatten()
        } else {
            bearer(req.headers()).ok()
        };
        if let Some(claims) = token.and_then(|t| auth.claims(t).ok()) {
            // A public catalog is still an authenticated request when sent with
            // a bearer. Do not spend a user's quota with an already revoked token.
            match auth.accounts.db.session_epoch(claims.account_id).await {
                Ok(epoch) if epoch == claims.session_epoch => {}
                Ok(_) => return (StatusCode::UNAUTHORIZED, "invalid_session").into_response(),
                Err(error) => return crate::auth_http::store_error(error).into_response(),
            }
            if let Err(delay) = runtime.charge(Principal::Owner(claims.account_id), class) {
                return runtime.retry(delay);
            }
        } else if has_bearer && (auth.production() || path != "/api/auth/register") {
            return (StatusCode::UNAUTHORIZED, "invalid_session").into_response();
        }
    }
    next.run(req).await
}

pub(super) struct SocketLimits {
    buckets: [Bucket; 3],
    owner: Option<AccountId>,
    runtime: Arc<Runtime>,
}

impl SocketLimits {
    pub fn overload(&self) {
        self.runtime.limited();
    }

    pub fn new(runtime: Arc<Runtime>, owner: Option<AccountId>) -> Self {
        Self {
            buckets: std::array::from_fn(|_| Bucket::full(Instant::now())),
            owner,
            runtime,
        }
    }

    pub fn accept(&mut self, action: &Intent) -> bool {
        let (index, class) = match action {
            Intent::MoveTo { .. } | Intent::Steer { .. } | Intent::SetRunMode(_) => {
                (0, Class::Movement)
            }
            Intent::TriggerEmote(_) => (2, Class::Emote),
            _ => (1, Class::Action),
        };
        let allowed = self.buckets[index]
            .take(Instant::now(), class.rate(), 1)
            .is_ok()
            && self
                .owner
                .is_none_or(|id| self.runtime.charge(Principal::Owner(id), class).is_ok());
        if !allowed {
            self.overload();
        }
        allowed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_poisoned_quota_table_fails_closed_instead_of_granting_unlimited_credit() {
        let runtime = Runtime::default();
        let lock = &runtime.limits;
        let fault = std::panic::catch_unwind(|| {
            let _guard = lock.lock().unwrap();
            panic!("simulated interrupted update");
        });
        assert!(fault.is_err());
        assert_eq!(runtime.login("mira"), Err(1));
    }

    #[tokio::test(start_paused = true)]
    async fn movement_burst_isolated_from_combat_and_emotes_and_shared_on_reconnect() {
        let runtime = Arc::new(Runtime::default());
        let make = || SocketLimits::new(runtime.clone(), Some(AccountId(7)));
        let mut a = make();
        let steer = Intent::Steer { dir_x: 1, dir_z: 0 };
        for _ in 0..60 {
            assert!(a.accept(&steer));
        }
        assert!(!a.accept(&steer));
        assert!(!make().accept(&steer));
        assert!(a.accept(&Intent::CombatEndTurn));
        assert!(a.accept(&Intent::TriggerEmote(sim_core::EmoteKind::Bow)));
        tokio::time::advance(Duration::from_millis(39)).await;
        assert!(!a.accept(&steer));
        tokio::time::advance(Duration::from_millis(1)).await;
        assert!(a.accept(&steer));
        assert_eq!(runtime.rate_limited_total.load(Ordering::Relaxed), 3);
    }

    #[tokio::test(start_paused = true)]
    async fn hierarchical_budgets_are_bounded_and_refill_with_retry_after() {
        let r = Runtime::default();
        for _ in 0..16 {
            assert!(r.login("Mira").is_ok());
        }
        assert_eq!(r.login(" mira "), Err(2));
        assert!(r.login("other").is_ok());
        tokio::time::advance(Duration::from_millis(1100)).await;
        assert_eq!(r.login("MIRA"), Err(1));
        tokio::time::advance(Duration::from_secs(121)).await;
        assert!(r.login("Mira").is_ok());
        assert_eq!(r.limits.lock().unwrap().entries.len(), 1);
        assert_eq!(
            network("2001:db8::123".parse().unwrap()),
            network("2001:db8::9".parse().unwrap())
        );
    }

    #[test]
    fn high_cardinality_overflow_shares_a_bounded_bucket_and_keeps_existing_balances() {
        let mut table = Table::default();
        let now = Instant::now();
        for n in 0..100_000 {
            assert!(
                table
                    .charge(Principal::Owner(AccountId(n)), Class::Login, now)
                    .is_ok()
            );
        }
        for n in 100_000..100_016 {
            assert!(
                table
                    .charge(Principal::Owner(AccountId(n)), Class::Login, now)
                    .is_ok()
            );
        }
        assert_eq!(
            table.charge(Principal::Owner(AccountId(999_999)), Class::Login, now),
            Err(2)
        );
        assert_eq!(table.entries.len(), 100_001);
        assert!(
            table
                .charge(Principal::Owner(AccountId(7)), Class::Login, now)
                .is_ok()
        );
        assert!(
            table
                .charge(Principal::Owner(AccountId(999_999)), Class::Revoke, now)
                .is_ok()
        );
    }

    #[tokio::test(start_paused = true)]
    async fn guest_rosters_and_session_churn_are_slowed_without_ever_refusing_for_good() {
        let runtime = Runtime::default();
        let campus = Peer(network("2001:db8::7".parse().unwrap()));
        let other = Peer(network("198.51.100.4".parse().unwrap()));
        assert!((0..64).all(|_| runtime.guest(campus).is_ok()));
        assert_eq!(runtime.guest(campus), Err(10));
        assert!(runtime.guest(other).is_ok());
        // Waiting out a sweep is not a way to buy a second burst.
        tokio::time::advance(Duration::from_secs(150)).await;
        assert_eq!(
            (0..64)
                .take_while(|_| runtime.guest(campus).is_ok())
                .count(),
            15
        );
        tokio::time::advance(Duration::from_secs(10)).await;
        assert!(runtime.guest(campus).is_ok());

        for proxy in ["127.0.0.1", "10.2.0.9", "100.64.0.3", "::1", "fd00::2"] {
            let peer = Peer(network(proxy.parse().unwrap()));
            assert!((0..500).all(|_| runtime.guest(peer).is_ok()), "{proxy}");
        }

        let hero = AccountId(1);
        assert!((0..16).all(|_| runtime.session(hero)));
        assert!(!runtime.session(hero));
        assert!(runtime.session(AccountId(2)));
        tokio::time::advance(Duration::from_secs(2)).await;
        assert!(runtime.session(hero));
        assert_eq!(runtime.rate_limited_total.load(Ordering::Relaxed), 1);
    }

    #[tokio::test(start_paused = true)]
    async fn action_and_emote_budgets_isolate_accounts_and_refill_at_the_exact_boundary() {
        let runtime = Arc::new(Runtime::default());
        let mut a = SocketLimits::new(runtime.clone(), Some(AccountId(1)));
        let mut b = SocketLimits::new(runtime.clone(), Some(AccountId(2)));
        for (intent, burst, ms) in [
            (Intent::CombatEndTurn, 64, 80),
            (Intent::TriggerEmote(sim_core::EmoteKind::Bow), 12, 500),
        ] {
            for _ in 0..burst {
                assert!(a.accept(&intent));
            }
            assert!(!a.accept(&intent));
            assert!(b.accept(&intent));
            tokio::time::advance(Duration::from_millis(ms - 1)).await;
            assert!(!a.accept(&intent));
            tokio::time::advance(Duration::from_millis(1)).await;
            assert!(a.accept(&intent));
        }
        assert_eq!(runtime.rate_limited_total.load(Ordering::Relaxed), 4);
    }
}
