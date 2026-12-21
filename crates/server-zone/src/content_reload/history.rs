//! Restart the last generation on an unchanged catalog. Verify older pinned
//! spell programs against the exact canonical rows, independently of live TOML.

use super::{
    ARCHIVE_UNAVAILABLE as MISSING, Arc, BattleRules, ContentSnapshot, ContentStore, DbReactor,
    PathBuf, Result, sha256, watcher,
};
use crate::luau_host::{ABI, LEGACY_ABI, Scripts, Sources};
use serde::de::IgnoredAny;
use std::collections::BTreeMap;
use std::io;

const CORRUPT: &str = "invalid content archive";

impl ContentSnapshot {
    pub(super) async fn persist(&self, db: &DbReactor) -> Result<()> {
        db.record_content(
            self.rules.version(),
            self.rules.digest(),
            self.canonical.to_vec(),
        )
        .await
        .map_err(|_| MISSING)
    }
}

impl ContentStore {
    pub async fn open(db: &DbReactor, production: bool) -> io::Result<Arc<Self>> {
        let path = std::env::var_os("SOLVANE_CONTENT_DIR")
            .map_or_else(|| PathBuf::from("data/content"), PathBuf::from);
        Self::open_at(db, path, production)
            .await
            .map_err(io::Error::other)
    }

    pub(super) async fn open_at(
        db: &DbReactor,
        path: PathBuf,
        production: bool,
    ) -> Result<Arc<Self>> {
        let head = db.content_head().await.map_err(|_| MISSING)?;
        let version = head.map_or(1, |h| h.0);
        let saved = if let Some((_, digest)) = head {
            Some(
                db.content_archive(version, digest)
                    .await
                    .map_err(|_| MISSING)?,
            )
        } else {
            None
        };
        let dir = path.clone();
        let (initial, host) = tokio::task::spawn_blocking(move || {
            let files = watcher::read(&dir)?;
            let host = if cfg!(test) || std::env::var("SOLVANE_LUAU").as_deref() == Ok("off") {
                super::Host::default()
            } else {
                super::Host::start()
            };
            if let (Some((_, digest)), Some(bytes)) = (head, &saved)
                && sha256(bytes) != digest
            {
                return Err(CORRUPT);
            }
            let (sources, scripts, restored) = boot_scripts(&dir, &host, saved.as_deref())?;
            let compile =
                |v| ContentSnapshot::bundle(&files, v, production, &sources, scripts.clone());
            let mut initial = compile(version)?;
            if restored {
                // Refuse to mix a previous script pair with different table data.
                if saved.as_deref() != Some(&initial.canonical) || files != watcher::read(&dir)? {
                    return Err(CORRUPT);
                }
                eprintln!("Rejected script edit at startup, restored verified prior bundle");
            } else {
                if head.is_some_and(|(_, digest)| initial.rules.digest() != digest) {
                    initial = compile(version.checked_add(1).ok_or("version exhausted")?)?;
                }
                initial.verify_source(&dir)?;
            }
            if head.is_some_and(|(_, digest)| initial.rules.digest() == digest)
                && saved.as_deref() != Some(&initial.canonical)
            {
                return Err(CORRUPT);
            }
            Ok::<_, &'static str>((initial, host))
        })
        .await
        .map_err(|_| super::WORKER_FAILED)??;
        if head.is_none_or(|(_, digest)| initial.rules.digest() != digest) {
            initial.persist(db).await?;
        }
        Ok(Self::new(path, Arc::new(initial), host))
    }

    #[cfg(test)]
    pub(crate) async fn verify_pin(
        &self,
        db: &DbReactor,
        pin: &BattleRules,
    ) -> Result<server_db::DropRates> {
        self.recover_pin(db, pin).await.map(|p| p.0)
    }

    pub(crate) async fn recover_pin(
        &self,
        db: &DbReactor,
        pin: &BattleRules,
    ) -> Result<(server_db::DropRates, Arc<Scripts>)> {
        // Legacy v12/v13 saves have no custom rows. Only the exact native
        // default is valid there. Current games need no second database read.
        let current = self.current();
        if pin == &BattleRules::default() {
            return Ok((current.rates, Arc::default()));
        }
        if pin == &current.rules {
            return Ok((current.rates, current.scripts.clone()));
        }
        let bytes = db
            .content_archive(pin.version(), pin.digest())
            .await
            .map_err(|_| MISSING)?;
        let version = pin.version();
        let (recovered, rates, scripts) =
            tokio::task::spawn_blocking(move || decode(version, &bytes))
                .await
                .map_err(|_| MISSING)??;
        if &recovered != pin {
            return Err(CORRUPT);
        }
        Ok((rates, Arc::new(scripts)))
    }
}

type Archive<'a> = (
    &'a str,
    u32,
    Vec<[u8; 21]>,
    serde_json::Value,
    serde_json::Value,
);
type ScriptSection = (IgnoredAny, String, Sources, BTreeMap<String, [u8; 32]>);

// A broken hot edit may still be on disk at the next boot. Revalidate the
// last committed text against every input and require the same compiled digest.
// Only a matching complete archive can supply a replacement.
fn boot_scripts(
    dir: &std::path::Path,
    host: &super::Host,
    saved: Option<&[u8]>,
) -> Result<(Sources, Scripts, bool)> {
    let candidate = Sources::read(dir);
    if !host
        .metrics
        .enabled
        .load(std::sync::atomic::Ordering::Acquire)
    {
        return Ok((candidate?, Scripts::default(), false));
    }
    let current = candidate.and_then(|s| Ok((s.compile(host)?, s)));
    let invalid = current.is_err();
    if let Ok((scripts, sources)) = current
        && (!scripts.artifacts.is_empty() || saved.is_none())
    {
        return Ok((sources, scripts, false));
    }
    let bytes = saved.ok_or("invalid script bundle")?;
    let (schema, _, _, book, _): Archive<'_> =
        serde_json::from_slice(bytes).map_err(|_| CORRUPT)?;
    if schema == "solvane/content/1" {
        return Ok((Sources::default(), Scripts::default(), invalid));
    }
    let (_, abi, sources, artifacts): ScriptSection =
        serde_json::from_value(book).map_err(|_| CORRUPT)?;
    if schema != "solvane/content/2" || abi != ABI {
        return Err(CORRUPT);
    }
    let scripts = sources.compile(host)?;
    if scripts.artifacts != artifacts {
        return Err(CORRUPT);
    }
    Ok((sources, scripts, true))
}

fn decode(version: u64, bytes: &[u8]) -> Result<(BattleRules, server_db::DropRates, Scripts)> {
    let (schema, revision, rows, book, guide): Archive<'_> =
        serde_json::from_slice(bytes).map_err(|_| CORRUPT)?;
    if !matches!(schema, "solvane/content/1" | "solvane/content/2") || revision == 0 {
        return Err(CORRUPT);
    }
    let scripts = if schema == "solvane/content/2" {
        let (_, abi, sources, artifacts): ScriptSection =
            serde_json::from_value(book).map_err(|_| CORRUPT)?;
        match abi.as_str() {
            ABI => sources.bind(artifacts).map_err(|_| CORRUPT)?,
            // Keep a run from the previous release on its exact rules.
            LEGACY_ABI => Scripts::default(),
            _ => return Err(CORRUPT),
        }
    } else {
        Scripts::default()
    };
    Ok((
        BattleRules::compile(version, sha256(bytes), &rows)?,
        super::bestiary::rates(&guide)?,
        scripts,
    ))
}
