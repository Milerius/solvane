//! Signed sessions, durable character edits, Tally Altars, regional guides and world chat.
//!
//! Altar transactions replay by `tx_id`. A workshop order uses the live character
//! and station. New orders support durable decimal request IDs.
//!
//! Chat accepts `text`, optional `char_id` (defaults to the active hero)
//! and optional `region` (name or index). Poll the array in ascending `id` order.

mod bots;
mod characters;
mod chat;
mod discovery;
mod environment;
mod equipment;
mod identity;
mod jwks;
mod keys;
mod lore;
pub(crate) mod ordered;
mod prestige;
mod realms;
mod sign_in;
mod social;
mod spells;
mod stables;
pub(crate) use discovery::base_guide;
pub(crate) use spells::spell_passives;
mod workshop;

use bots::{bot_routes, crowd};
use characters::{
    allocate, character, complete_quest, craft, delete_character, equip, milestone,
    select_character,
};
pub(crate) use chat::WorldChat;
use chat::{read_chat, send_chat};
use sign_in::{google_start, guest};

use std::{
    env, io,
    path::PathBuf,
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

use crate::{
    accounts::{Accounts, DROP_PREFIX},
    world_room::{Crowd, Event, Mailbox},
};
use auth::{Account, Character, CharacterSummary, OAuthStateTracker, SessionClaims, StoreError};
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode, header},
    routing::{get, post},
};
use kernel::AccountId;
#[cfg(test)]
use kernel::RegionId;
use serde_json::{Value, json};
use server_db::DbReactor;
use tokio::sync::{Mutex, MutexGuard};

const SESSION_SECS: u64 = 30 * 24 * 60 * 60;
const OAUTH_SECS: u64 = 600;

type Failure = (StatusCode, &'static str);
const INVALID_SESSION: Failure = (StatusCode::UNAUTHORIZED, "invalid_session");
const UNAVAILABLE: Failure = (StatusCode::SERVICE_UNAVAILABLE, "accounts_unavailable");

pub(super) fn store_error(error: StoreError) -> Failure {
    match error {
        StoreError::UnknownAccount => INVALID_SESSION,
        StoreError::InvalidUsername => (StatusCode::BAD_REQUEST, "invalid_username"),
        StoreError::InvalidEmail => (StatusCode::BAD_REQUEST, "invalid_email"),
        StoreError::WeakPassword => (StatusCode::BAD_REQUEST, "weak_password"),
        StoreError::UsernameTaken => (StatusCode::CONFLICT, "username_taken"),
        StoreError::EmailTaken => (StatusCode::CONFLICT, "email_taken"),
        StoreError::InvalidCredentials => (StatusCode::UNAUTHORIZED, "invalid_credentials"),
        StoreError::UnknownRealm => (StatusCode::BAD_REQUEST, "unknown_realm"),
        StoreError::AccountAlreadyRegistered => {
            (StatusCode::CONFLICT, "account_already_registered")
        }
        StoreError::UnknownCharacter => (StatusCode::NOT_FOUND, "unknown_character"),
        StoreError::RosterFull => (StatusCode::CONFLICT, "roster_full"),
        StoreError::NameTaken => (StatusCode::CONFLICT, "name_taken"),
        StoreError::NameMismatch => (StatusCode::BAD_REQUEST, "name_mismatch"),
        StoreError::InvalidName => (StatusCode::BAD_REQUEST, "invalid_name"),
        StoreError::InvalidAppearance => (StatusCode::BAD_REQUEST, "invalid_appearance"),
        StoreError::UnknownRecipe => (StatusCode::BAD_REQUEST, "unknown_recipe"),
        StoreError::InvalidTransaction => (StatusCode::BAD_REQUEST, "invalid_tx_id"),
        StoreError::InsufficientFunds => (StatusCode::BAD_REQUEST, "insufficient_funds"),
        StoreError::AlreadyUnlocked => (StatusCode::CONFLICT, "already_unlocked"),
        StoreError::ItemNotOwned => (StatusCode::BAD_REQUEST, "item_not_owned"),
        StoreError::InvalidItem => (StatusCode::BAD_REQUEST, "invalid_item"),
        StoreError::InsufficientStatPoints => (StatusCode::BAD_REQUEST, "insufficient_stat_points"),
        StoreError::InvalidStatKind => (StatusCode::BAD_REQUEST, "invalid_stat_allocation"),
        StoreError::RewardOverflow => (StatusCode::CONFLICT, "reward_overflow"),
        StoreError::AccountAlreadyLinked => (StatusCode::CONFLICT, "identity_already_linked"),
        StoreError::StorageUnavailable
        | StoreError::IdExhausted
        | StoreError::GoogleAlreadyLinked => UNAVAILABLE,
    }
}

struct Google {
    client_id: String,
    redirect_uri: String,
    pending: Mutex<OAuthStateTracker>,
}

impl Google {
    fn configured(client_id: Option<String>, redirect_uri: Option<String>) -> Option<Self> {
        Some(Self {
            client_id: client_id.filter(|v| !v.trim().is_empty())?,
            redirect_uri: redirect_uri.filter(|v| !v.trim().is_empty())?,
            pending: Mutex::new(OAuthStateTracker::new(OAUTH_SECS)),
        })
    }
}

pub(super) struct Auth {
    pub(super) accounts: Accounts,
    edits: [Mutex<()>; 128],
    sky: Mutex<environment::Preview>,
    sessions: keys::Keys,
    privy: Option<jwks::Privy>,
    google: Option<Google>,
    providers: crate::http_cache::JsonCache,
    directory: realms::Directory,
    progress: [workshop::Progress; 32],
}

fn migration_source(path: &std::path::Path, explicit: Option<PathBuf>) -> Option<PathBuf> {
    // An isolated temporary database must not inherit the developer's roster.
    explicit.or_else(|| {
        // On macOS, the physical path may include the /private prefix.
        let temporary = [env::temp_dir(), PathBuf::from("/tmp")].iter().any(|dir| {
            path.starts_with(dir) || dir.canonicalize().is_ok_and(|root| path.starts_with(root))
        });
        (!temporary).then(|| PathBuf::from("data/accounts.json"))
    })
}

impl Auth {
    pub(super) async fn from_env(bind: &str) -> io::Result<Self> {
        let path =
            env::var_os("DB_PATH").map_or_else(|| PathBuf::from("data/solvane.db"), PathBuf::from);
        let mut deployment = crate::sharding::Deployment::from_env()?;
        let keys = keys::Keys::from_env(bind, deployment.dedicated.then_some(deployment.region))?;
        deployment.enforce = match keys::setting("SOLVANE_ANTIBOT")?.as_deref() {
            None => !keys.production(),
            Some("observe") => false,
            Some("enforce") => true,
            _ => return Err(io::Error::other("invalid SOLVANE_ANTIBOT")),
        };
        deployment.production = keys.production();
        let privy = jwks::Privy::from_env(keys.production())?;
        let legacy = if keys.production() {
            None
        } else {
            migration_source(&path, env::var_os("ACCOUNTS_PATH").map(PathBuf::from))
        };
        let google = Google::configured(
            env::var("GOOGLE_CLIENT_ID").ok(),
            env::var("GOOGLE_REDIRECT_URI").ok(),
        );
        let db = DbReactor::open_authoritative(path, legacy)?;
        db.bind_partition(deployment.dedicated.then(|| deployment.region.realm()))
            .await
            .map_err(|_| io::Error::other("database belongs to another region"))?;
        let content = crate::content_reload::ContentStore::open(&db, keys.production()).await?;
        let mut accounts = Accounts::with_content(db, content);
        accounts.deployment = deployment;
        Ok(Self::configured(accounts, keys, google, privy))
    }

    pub(super) fn production(&self) -> bool {
        self.sessions.production()
    }

    #[cfg(test)]
    fn new(db: DbReactor, secret: &[u8], google: Option<Google>) -> Self {
        Self::configured(
            Accounts::new(db),
            keys::Keys::development(secret),
            google,
            None,
        )
    }

    fn configured(
        accounts: Accounts,
        sessions: keys::Keys,
        google: Option<Google>,
        privy: Option<jwks::Privy>,
    ) -> Self {
        Self {
            accounts,
            edits: std::array::from_fn(|_| Mutex::new(())),
            sky: Mutex::default(),
            sessions,
            privy,
            google,
            providers: crate::http_cache::JsonCache::new(),
            directory: realms::Directory::new(),
            progress: [const { workshop::Progress::new() }; 32],
        }
    }

    #[cfg(test)]
    pub(super) fn in_memory() -> Self {
        Self::new(DbReactor::in_memory().unwrap(), b"test-only", None)
    }

    pub(super) fn claims(&self, token: &str) -> Result<SessionClaims, Failure> {
        self.sessions.verify(token)
    }

    pub(super) async fn verify(&self, token: &str) -> Result<Account, Failure> {
        self.current_account(self.claims(token)?).await
    }

    async fn current_account(&self, claims: SessionClaims) -> Result<Account, Failure> {
        self.account_at(claims.account_id, claims.session_epoch)
            .await
    }

    async fn account_at(&self, owner: AccountId, epoch: u64) -> Result<Account, Failure> {
        let account = self
            .accounts
            .db
            .get_account(owner)
            .await
            .map_err(store_error)?;
        if account.session_epoch != epoch {
            return Err(INVALID_SESSION);
        }
        Ok(account)
    }

    fn edit_lock(&self, owner: AccountId) -> &Mutex<()> {
        let stripe = usize::from(owner.0.to_le_bytes()[0]) % self.edits.len();
        &self.edits[stripe]
    }

    // Serialize revocation and HTTP mutations for the same owner. The reactor
    // accepts owner IDs, so check the epoch after obtaining the async guard.
    async fn write_session(&self, token: &str) -> Result<(Account, MutexGuard<'_, ()>), Failure> {
        let claims = self.claims(token)?;
        let guard = self.edit_lock(claims.account_id).lock().await;
        Ok((self.current_account(claims).await?, guard))
    }

    // Authorize, then wait for earlier edits by this owner, then read the body.
    // A stranger never learns whether a payload would have been valid.
    async fn edit(
        &self,
        headers: &HeaderMap,
        payload: Result<Json<Value>, JsonRejection>,
        invalid: Failure,
    ) -> Result<(Account, MutexGuard<'_, ()>, Value), Failure> {
        let (account, guard) = self.write_session(bearer(headers)?).await?;
        let Json(body) = payload.map_err(|_| invalid)?;
        Ok((account, guard, body))
    }

    async fn issue_for(&self, owner: AccountId) -> Result<Json<Value>, Failure> {
        let account = self
            .accounts
            .db
            .get_account(owner)
            .await
            .map_err(store_error)?;
        self.issue(&account).await
    }

    async fn issue(&self, account: &Account) -> Result<Json<Value>, Failure> {
        let token = self.sessions.mint(account)?;
        session_json(self, account, &token).await
    }
}

fn identity_routes() -> Router<Arc<Auth>> {
    Router::new()
        .route("/api/auth/providers", get(social::providers))
        .route("/api/auth/reset-password", post(identity::reset_password))
        .route("/api/auth/guest", post(guest))
        .route("/api/auth/register", post(identity::register))
        .route("/api/auth/login", post(identity::login))
        .route("/api/auth/logout", post(identity::logout))
        .route("/api/auth/realm", post(realms::select))
        .route("/api/auth/session", get(session))
        .route("/api/auth/google/start", get(google_start))
}

pub(super) fn routes(auth: Arc<Auth>, world: Mailbox) -> Router {
    identity_routes()
        .route(
            "/api/realms",
            get(realms::directory).with_state((auth.clone(), world.clone())),
        )
        .merge(bot_routes(&auth, world.clone()))
        .route("/api/environment", get(environment::read))
        .route("/api/dev/environment", post(environment::preview))
        .route("/api/dev/mounts", post(stables::unlock))
        .route(
            "/api/dev/reload-content",
            post(crate::content_reload::reload),
        )
        .route("/api/character", post(character).put(character))
        .route("/api/encyclopedia", get(discovery::encyclopedia))
        .route("/api/achievements", get(discovery::achievements))
        .route(
            "/api/character/title",
            post(discovery::title).with_state((auth.clone(), world.clone())),
        )
        .route("/api/achievements/claim", post(discovery::claim))
        .route("/api/locales/{file}", get(discovery::locale))
        .route("/api/zone-terrain/{map}", get(discovery::terrain))
        .route("/api/zone-meta/continent", get(discovery::mainland))
        .route("/api/spells", get(spells::catalog))
        .route(
            "/api/character/deck",
            post(spells::deck).with_state((auth.clone(), world.clone())),
        )
        .route("/api/catalog", get(workshop::catalog))
        .route("/api/dungeons", get(workshop::dungeons))
        .route("/api/zone-meta/belfry", get(workshop::belfry))
        .route("/api/zone-meta/crypt", get(workshop::crypt))
        .route("/api/professions", get(workshop::professions))
        .route(
            "/api/character/equip/preview",
            post(equip).with_state((auth.clone(), world.clone())),
        )
        .route(
            "/api/character/equip",
            post(equip).with_state((auth.clone(), world.clone())),
        )
        .route(
            "/api/character/stats",
            post(allocate).with_state((auth.clone(), world.clone())),
        )
        .route("/api/character/milestone", post(milestone))
        .route("/api/character/craft", post(craft))
        .route("/api/character/select", post(select_character))
        .route("/api/character/delete", post(delete_character))
        .route("/api/recipes", get(workshop::recipes))
        .route(
            "/api/craft",
            post(workshop::order).with_state((auth.clone(), world.clone())),
        )
        .route("/api/lore", get(lore::lore))
        .merge(prestige::routes(&auth, &world))
        .route("/api/zone-meta/dawnbreak", get(discovery::dawnbreak))
        .route("/api/quests", get(discovery::quests))
        .route(
            "/api/quests/complete",
            post(complete_quest).with_state((auth.clone(), world.clone())),
        )
        .route(
            "/api/chat",
            get(read_chat)
                .post(send_chat)
                .with_state((auth.clone(), world)),
        )
        .layer(DefaultBodyLimit::max(4096))
        .merge(social_routes())
        .with_state(auth)
}

fn social_routes() -> Router<Arc<Auth>> {
    Router::new()
        .route("/api/auth/privy", post(social::login))
        .route("/api/auth/link", post(social::link))
        .route("/api/auth/provider/link", post(social::link))
        .layer(DefaultBodyLimit::max(16_384))
}

pub(super) fn now() -> Result<u64, Failure> {
    Ok(timestamp_ms(SystemTime::now())? / 1000)
}

fn timestamp_ms(time: SystemTime) -> Result<u64, Failure> {
    let ms = time
        .duration_since(UNIX_EPOCH)
        .map_err(|_| UNAVAILABLE)?
        .as_millis();
    // Account links use signed SQLite INTEGER milliseconds.
    u64::try_from(ms)
        .ok()
        .filter(|&value| i64::try_from(value).is_ok())
        .ok_or(UNAVAILABLE)
}

pub(super) fn bearer(headers: &HeaderMap) -> Result<&str, Failure> {
    if headers.get_all(header::AUTHORIZATION).iter().count() != 1 {
        return Err(INVALID_SESSION);
    }
    let (scheme, token) = headers
        .get(header::AUTHORIZATION)
        .and_then(|h| h.to_str().ok())
        .and_then(|value| value.split_once(' '))
        .ok_or(INVALID_SESSION)?;
    if !scheme.eq_ignore_ascii_case("Bearer")
        || token.is_empty()
        || token.bytes().any(|b| b.is_ascii_whitespace() || b == b',')
    {
        return Err(INVALID_SESSION);
    }
    Ok(token)
}

pub(super) fn progression(c: &Character) -> proto::ProgressionSnapshot {
    proto::ProgressionSnapshot {
        level: c.level,
        xp: c.xp,
        kamas: c.kamas,
        seals: c.seals,
    }
}

fn summary_json(summary: &CharacterSummary) -> Value {
    let mut body = json!(summary);
    body["stat_bonuses"] = json!(summary.stat_bonuses());
    if summary.milestones.get("quest_done:Q3.1") == Some(&1) {
        body["title"] = json!("Hand Under the Bell");
    }
    body["equipment"] = json!(summary.equipment_bytes);
    let wins = summary.milestones.get("battle_wins");
    let last = summary.milestones.iter().find_map(|(key, count)| {
        key.strip_prefix(DROP_PREFIX)
            .filter(|item| Some(count) == wins && summary.inventory.contains_key(*item))
    });
    body["last_drop_item"] = json!(last);
    if let Some(counters) = body["milestones"].as_object_mut() {
        counters.retain(|key, _| !key.starts_with(DROP_PREFIX) && !key.starts_with("_success:"));
    }
    body
}

async fn session_json(auth: &Auth, account: &Account, token: &str) -> Result<Json<Value>, Failure> {
    let identities = auth
        .accounts
        .db
        .identities(account.id)
        .await
        .map_err(store_error)?;
    let mut characters = vec![];
    for h in &account.characters {
        characters.push(spells::build_json(
            &auth
                .accounts
                .db
                .build(account.id, h.id)
                .await
                .map_err(store_error)?,
        ));
    }
    Ok(Json(json!({
        "session_token": token,
        "identities": identities,
        "wallet_address": social::linked_wallet(&identities),
        "account_id": account.id.0,
        "is_guest": account.is_guest(),
        "username": account.username,
        "email": account.email,
        "preferred_realm": account.preferred_realm,
        "active_char_id": account.active_character().map(|c| c.id),
        "active_char_by_realm": &account.active_char_by_realm,
        "max_characters_per_realm": auth::MAX_CHARACTERS_PER_REALM,
        "characters": characters,
    })))
}

async fn session(
    State(auth): State<Arc<Auth>>,
    headers: HeaderMap,
) -> Result<Json<Value>, Failure> {
    let token = bearer(&headers)?;
    session_json(&auth, &auth.verify(token).await?, token).await
}

fn request_id(body: &Value) -> Result<Option<u64>, Failure> {
    body.get("request_id")
        .map(|v| {
            v.as_u64()
                .ok_or((StatusCode::BAD_REQUEST, "invalid_request_id"))
        })
        .transpose()
}

#[cfg(test)]
pub(crate) mod tests;
