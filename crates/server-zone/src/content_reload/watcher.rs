//! Bounded polling covers both in-place edits and editor rename-over saves.
//! Require two equal observations, then re-read the entire set before publication.
use super::{
    ARCHIVE_UNAVAILABLE, ContentStore, FILES, Receipt, Result, SOURCE_CHANGED, WORKER_FAILED,
    fingerprint,
};
use std::{fs, io::Read, path::Path, sync::Arc, time::Duration};
use tokio::sync::watch;

const MAX_FILE: u64 = 262_144;

fn bounded(reader: impl Read) -> Result<String> {
    let mut body = String::new();
    reader
        .take(MAX_FILE + 1)
        .read_to_string(&mut body)
        .map_err(|_| "invalid content bytes")?;
    if body.len() as u64 > MAX_FILE {
        return Err("content too large");
    }
    Ok(body)
}

pub(super) fn read(dir: &Path) -> Result<[String; 3]> {
    let mut files = std::array::from_fn(|_| String::new());
    for (name, body) in FILES.into_iter().zip(&mut files) {
        let path = dir.join(name);
        let info = fs::symlink_metadata(&path).map_err(|_| "missing content table")?;
        if !info.is_file() || info.len() > MAX_FILE {
            return Err("invalid content file");
        }
        let file = fs::File::open(path).map_err(|_| "unreadable content")?;
        *body = bounded(file)?;
    }
    Ok(files)
}

pub(super) fn observe(path: &Path) -> Result<[u8; 32]> {
    Ok(super::Sources::read(path)?.fingerprint(fingerprint(&read(path)?)))
}

#[derive(Default)]
struct Debounce {
    seen: Option<[u8; 32]>,
    rejected: bool,
    retries: u8,
    skip: u8,
}

impl Debounce {
    async fn poll(
        &mut self,
        store: &Arc<ContentStore>,
        db: &server_db::DbReactor,
    ) -> Result<Option<Receipt>> {
        let path = store.path.clone();
        let observation = tokio::task::spawn_blocking(move || observe(&path)).await;
        let Ok(Ok(key)) = observation else {
            // Editors can briefly leave a path missing between two renames.
            *self = Self::default();
            return Ok(None);
        };
        if key == store.current().source {
            *self = Self::default();
            return Ok(None);
        }
        if self.seen.replace(key) != Some(key) {
            self.rejected = false;
            self.retries = 0;
            self.skip = 0;
            return Ok(None);
        }
        if self.rejected || self.skip != 0 {
            self.skip = self.skip.saturating_sub(1);
            return Ok(None);
        }
        let outcome = store.reload(db, Some(key)).await;
        if let Err(reason) = outcome {
            self.failed(reason);
        }
        outcome
    }

    // A temporary database error can heal without another edit. Malformed
    // bytes only need reporting once until the file set changes.
    fn failed(&mut self, reason: &str) {
        match reason {
            SOURCE_CHANGED => *self = Self::default(),
            ARCHIVE_UNAVAILABLE | WORKER_FAILED => {
                self.retries = (self.retries + 1).min(6);
                self.skip = 1 << self.retries;
            }
            _ => self.rejected = true,
        }
    }
}

impl ContentStore {
    pub fn watch(self: &Arc<Self>, db: server_db::DbReactor, mut stop: watch::Receiver<bool>) {
        let store = self.clone();
        tokio::spawn(async move {
            let mut edits = Debounce::default();
            let mut timer = tokio::time::interval(Duration::from_millis(250));
            timer.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            loop {
                tokio::select! {
                    _ = stop.wait_for(|done|*done) => break,
                    _ = timer.tick() => {}
                }
                if let Err(reason) = edits.poll(&store, &db).await {
                    eprintln!("Content edit rejected: {reason}");
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content_reload::tests::{isolated, valid_files};

    #[test]
    fn bounded_reader_catches_files_growing_past_the_stat_size() {
        let limit = usize::try_from(MAX_FILE).unwrap();
        let bytes = vec![b'a'; limit + 1];
        assert_eq!(bounded(&bytes[..]).unwrap_err(), "content too large");
        assert_eq!(bounded(&bytes[..limit]).unwrap().len(), limit);
    }

    #[tokio::test]
    async fn an_interrupted_rename_never_blacklists_a_valid_edit_or_inherits_backoff()
    -> std::result::Result<(), Box<dyn std::error::Error>> {
        let scratch = isolated();
        let db = server_db::DbReactor::in_memory()?;
        let store = ContentStore::open_at(&db, scratch.0.clone(), false).await?;
        let mut edits = Debounce::default();
        let path = scratch.0.join(FILES[0]);
        let body = valid_files()[0].replace("Cinder Bell", "Summer Bell");
        fs::write(&path, &body)?;
        assert!(edits.poll(&store, &db).await?.is_none());
        let expected = edits.seen.ok_or("no candidate")?;
        for _ in 0..10 {
            edits.failed(WORKER_FAILED);
        }
        assert_eq!(edits.skip, 64);
        fs::remove_file(&path)?;
        let interrupted = store
            .prepare(Some(expected))
            .err()
            .ok_or("prepared a missing table")?;
        assert_eq!(interrupted, SOURCE_CHANGED);
        assert_eq!(
            store.current().verify_source(&scratch.0),
            Err(SOURCE_CHANGED)
        );
        assert_eq!(store.prepare(None).err(), Some("missing content table"));
        edits.failed(interrupted);
        assert_eq!((edits.retries, edits.skip, edits.seen), (0, 0, None));
        fs::write(&path, body)?;
        assert!(edits.poll(&store, &db).await?.is_none());
        let receipt = edits.poll(&store, &db).await?.ok_or("missed edit")?;
        assert_eq!(receipt.content_version, 2);
        assert_eq!(store.current().source, expected);
        db.close().await?;
        Ok(())
    }

    #[tokio::test]
    async fn debounce_resets_after_missing_table_and_retries_only_transient_failures()
    -> std::result::Result<(), Box<dyn std::error::Error>> {
        let scratch = isolated();
        let db_path = scratch.0.join("watched.db");
        let db = server_db::DbReactor::open(&db_path, None)?;
        let store = ContentStore::open_at(&db, scratch.0.clone(), false).await?;
        let path = scratch.0.join(FILES[0]);
        let mut edits = Debounce::default();
        let starting = store.current();
        assert!(edits.poll(&store, &db).await?.is_none());
        fs::write(&path, "[[invalid")?;
        assert!(edits.poll(&store, &db).await?.is_none());
        fs::remove_file(&path)?;
        assert!(edits.poll(&store, &db).await?.is_none());
        fs::write(&path, "[[invalid")?;
        assert!(edits.poll(&store, &db).await?.is_none());
        assert_eq!(
            edits.poll(&store, &db).await.unwrap_err(),
            "invalid spells.toml"
        );
        assert!(edits.poll(&store, &db).await?.is_none());
        let sql = rusqlite::Connection::open(db_path)?;
        sql.execute_batch(
            "CREATE TRIGGER pause_archive BEFORE INSERT ON content_versions
            BEGIN SELECT RAISE(ABORT,'test busy'); END;",
        )?;
        let src = valid_files()[0].replacen("Cinder Bell", "Silver Bell", 1);
        fs::write(&path, src)?;
        assert!(edits.poll(&store, &db).await?.is_none());
        assert_eq!(
            edits.poll(&store, &db).await.unwrap_err(),
            "archive unavailable"
        );
        sql.execute_batch("DROP TRIGGER pause_archive")?;
        for _ in 0..2 {
            assert!(edits.poll(&store, &db).await?.is_none());
            assert!(Arc::ptr_eq(&starting, &store.current()));
        }
        let receipt = edits
            .poll(&store, &db)
            .await?
            .ok_or("retry never published")?;
        assert_eq!(receipt.content_version, 2);
        assert!(receipt.reload_ms < 5.0);
        assert_eq!(
            db.content_head().await?,
            Some((2, store.current().rules.digest()))
        );
        assert!(edits.poll(&store, &db).await?.is_none());
        db.close().await?;
        Ok(())
    }
}
