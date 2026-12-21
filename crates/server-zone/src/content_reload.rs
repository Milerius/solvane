//! Compile on a blocking worker, publish one immutable rules and response bundle.
//! The actor acquires a single handle at admission. Readers never take the writer lock.
mod bestiary;
mod history;
mod spells;
mod watcher;

use crate::luau_host::{ABI, Host, Scripts, Sources};
use arc_swap::ArcSwap;
use auth::crypto::{base64url_encode, sha256};
use axum::{
    Json,
    body::Bytes,
    extract::State,
    http::{StatusCode, header},
    response::IntoResponse,
};
use bestiary::{Drops, Monsters};
use serde::Serialize;
use serde_json::{Value, json};
use server_db::DbReactor;
use sim_core::BattleRules;
use spells::Spells;
use std::{path::PathBuf, sync::Arc, time::Instant};
use tokio::sync::Mutex;

type Result<T> = std::result::Result<T, &'static str>;
const FILES: [&str; 3] = ["spells.toml", "monsters.toml", "drops.toml"];
const SOURCE_CHANGED: &str = "content changed during validation";
const WORKER_FAILED: &str = "reload worker failed";
const ARCHIVE_UNAVAILABLE: &str = "archive unavailable";

pub(super) struct ContentSnapshot {
    pub rules: BattleRules,
    pub rates: server_db::DropRates,
    pub scripts: Arc<Scripts>,
    book: Bytes,
    guide: Bytes,
    catalog: Bytes,
    canonical: Bytes,
    source: [u8; 32],
}

fn text(s: &str, limit: usize) -> bool {
    !s.is_empty()
        && s.len() <= limit
        && s.trim() == s
        && !s.contains(['<', '>'])
        && !s.chars().any(char::is_control)
}

fn json_bytes(value: &impl Serialize) -> Result<Bytes> {
    serde_json::to_vec(value)
        .map(Bytes::from)
        .map_err(|_| "invalid content")
}

async fn worker<T>(task: tokio::task::JoinHandle<Result<T>>) -> Result<T> {
    task.await.map_err(|_| WORKER_FAILED)?
}

fn encode(mut value: Value, rules: &BattleRules) -> Result<Bytes> {
    value["content_version"] = json!(rules.version());
    value["content_id"] = json!(base64url_encode(&rules.digest()));
    json_bytes(&value)
}

fn fingerprint(files: &[String; 3]) -> [u8; 32] {
    let mut buffer = Vec::new();
    for file in files {
        buffer.extend_from_slice(&file.len().to_le_bytes());
        buffer.extend_from_slice(file.as_bytes());
    }
    sha256(&buffer)
}

impl ContentSnapshot {
    fn verify_source(&self, path: &std::path::Path) -> Result<()> {
        // A missing file on the second read can be a rename-over save. Treat
        // that as an interrupted observation, not a bad revision to blacklist.
        if watcher::observe(path).map_err(|_| SOURCE_CHANGED)? != self.source {
            return Err(SOURCE_CHANGED);
        }
        Ok(())
    }

    #[cfg(test)]
    fn build(files: &[String; 3], version: u64, production: bool) -> Result<Self> {
        Self::bundle(
            files,
            version,
            production,
            &Sources::default(),
            Scripts::default(),
        )
    }

    fn bundle(
        files: &[String; 3],
        version: u64,
        production: bool,
        sources: &Sources,
        scripts: Scripts,
    ) -> Result<Self> {
        let mut spells: Spells = toml::from_str(&files[0]).map_err(|_| "invalid spells.toml")?;
        let monsters: Monsters = toml::from_str(&files[1]).map_err(|_| "invalid monsters.toml")?;
        let drops: Drops = toml::from_str(&files[2]).map_err(|_| "invalid drops.toml")?;
        if [spells.schema, monsters.schema, drops.schema] != [1; 3]
            || spells.revision == 0
            || [monsters.revision, drops.revision] != [spells.revision; 2]
        {
            return Err("unsupported schema or inconsistent data revision");
        }
        let rows = spells.lower()?;
        let rules = BattleRules::compile(version, [0; 32], &rows)?;
        if production && !rules.parity() {
            return Err("production spell rules must match protocol v13");
        }
        let (guide, catalog) = bestiary::project(monsters, drops, production)?;
        let book = spells.catalog(&rules)?;
        let canonical = if scripts.artifacts.is_empty() {
            json_bytes(&("solvane/content/1", spells.revision, &rows, &book, &guide))?
        } else {
            json_bytes(&(
                "solvane/content/2",
                spells.revision,
                &rows,
                (&book, ABI, sources, &scripts.artifacts),
                &guide,
            ))?
        };
        let rules = BattleRules::compile(version, sha256(&canonical), &rows)?;
        Ok(Self {
            rates: bestiary::rates(&guide)?,
            book: encode(book, &rules)?,
            guide: encode(guide, &rules)?,
            catalog: encode(catalog, &rules)?,
            canonical,
            rules,
            scripts: Arc::new(scripts),
            source: sources.fingerprint(fingerprint(files)),
        })
    }

    pub fn spells(&self) -> impl IntoResponse + use<> {
        (
            [(header::CONTENT_TYPE, "application/json")],
            self.book.clone(),
        )
    }

    pub fn encyclopedia(&self) -> impl IntoResponse + use<> {
        (
            [(header::CONTENT_TYPE, "application/json")],
            self.guide.clone(),
        )
    }

    pub fn catalog(&self) -> impl IntoResponse + use<> {
        (
            [(header::CONTENT_TYPE, "application/json")],
            self.catalog.clone(),
        )
    }
}

pub(super) struct ContentStore {
    active: ArcSwap<ContentSnapshot>,
    pub host: Host,
    path: PathBuf,
    writer: Mutex<()>,
    manual: Mutex<()>,
}

#[derive(Serialize, Debug)]
pub(super) struct Receipt {
    content_version: u64,
    reload_ms: f64,
    build_ms: f64,
    loaded_files: Vec<String>,
}

impl ContentStore {
    fn new(path: PathBuf, initial: Arc<ContentSnapshot>, host: Host) -> Arc<Self> {
        Arc::new(Self {
            path,
            host,
            active: ArcSwap::from(initial),
            writer: Mutex::new(()),
            manual: Mutex::new(()),
        })
    }

    #[cfg(test)]
    pub fn fixture() -> Arc<Self> {
        static BASE: std::sync::OnceLock<Arc<ContentSnapshot>> = std::sync::OnceLock::new();
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../data/content");
        let initial = BASE.get_or_init(|| {
            let files = watcher::read(&path).unwrap();
            Arc::new(ContentSnapshot::build(&files, 1, false).unwrap())
        });
        Self::new(path, initial.clone(), Host::default())
    }

    pub fn current(&self) -> Arc<ContentSnapshot> {
        self.active.load_full()
    }

    fn prepare(&self, expected: Option<[u8; 32]>) -> Result<Option<Arc<ContentSnapshot>>> {
        let files = watcher::read(&self.path).map_err(|reason| {
            if expected.is_some() {
                SOURCE_CHANGED
            } else {
                reason
            }
        })?;
        let current = self.current();
        let sources = Sources::read(&self.path)?;
        if expected.is_some_and(|key| {
            key == current.source || sources.fingerprint(fingerprint(&files)) != key
        }) {
            return Ok(None);
        }
        let version = current
            .rules
            .version()
            .checked_add(1)
            .ok_or("version exhausted")?;
        let scripts = if current.scripts.artifacts.is_empty()
            && !self
                .host
                .metrics
                .enabled
                .load(std::sync::atomic::Ordering::Acquire)
        {
            Scripts::default()
        } else {
            sources.compile(&self.host)?
        };
        if !current.scripts.artifacts.is_empty() && scripts.artifacts.is_empty() {
            return Err("missing script bundle");
        }
        let next = Arc::new(ContentSnapshot::bundle(
            &files, version, false, &sources, scripts,
        )?);
        next.verify_source(&self.path)?;
        Ok(Some(next))
    }

    async fn reload(
        self: &Arc<Self>,
        db: &DbReactor,
        expected: Option<[u8; 32]>,
    ) -> Result<Option<Receipt>> {
        // A single manual request may wait for the background watcher. Read
        // after acquiring the writer so it validates the latest files, even
        // when the edit landed while a previous build was still running.
        let _manual = expected
            .is_none()
            .then(|| self.manual.try_lock())
            .transpose()
            .map_err(|_| "reload in progress")?;
        let _writer = self.writer.lock().await;
        let started = Instant::now();
        let store = self.clone();
        let Some(next) =
            worker(tokio::task::spawn_blocking(move || store.prepare(expected))).await?
        else {
            return Ok(None);
        };
        let version = next.rules.version();
        next.persist(db).await?;
        let build_ms = started.elapsed().as_secs_f64() * 1000.0;
        let loaded_files = FILES
            .into_iter()
            .chain(next.scripts.names())
            .map(str::to_owned)
            .collect();
        let reload_ms = self.publish(next);
        Ok(Some(Receipt {
            content_version: version,
            reload_ms,
            build_ms,
            loaded_files,
        }))
    }

    fn publish(&self, next: Arc<ContentSnapshot>) -> f64 {
        // Old readers and pinned encounters retain their view. Destruction, file
        // access and JSON compilation are deliberately outside the measured swap.
        let boundary = Instant::now();
        let previous = self.active.swap(next);
        let elapsed = boundary.elapsed().as_secs_f64() * 1000.0;
        drop(previous);
        elapsed
    }
}

pub(super) async fn reload(
    State(auth): State<Arc<crate::auth_http::Auth>>,
) -> std::result::Result<Json<Receipt>, (StatusCode, &'static str)> {
    if auth.production() {
        return Err((StatusCode::FORBIDDEN, "dev_only"));
    }
    // Keep an accepted activation alive across HTTP cancellation. No await
    // occurs between acknowledgement of its SQLite commit and the swap.
    worker(tokio::spawn(async move {
        auth.accounts.content.reload(&auth.accounts.db, None).await
    }))
    .await
    .map_err(|e| match e {
        "reload in progress" => (StatusCode::CONFLICT, e),
        ARCHIVE_UNAVAILABLE | WORKER_FAILED => (StatusCode::SERVICE_UNAVAILABLE, e),
        _ => (StatusCode::UNPROCESSABLE_ENTITY, e),
    })?
    .map(Json)
    .ok_or((StatusCode::CONFLICT, "unchanged"))
}

#[cfg(test)]
mod tests;
