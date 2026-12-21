//! Single-writer command queue with per-command rollback and post-commit replies.

use crate::sql::CachedSql;
use crate::{DbError, DbResult, schema};
use auth::StoreError;
use kernel::AccountId;
use rusqlite::{Connection, TransactionBehavior};
use std::{
    fs::{self, File},
    io,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering::Relaxed},
        mpsc::{self, Receiver, SyncSender},
    },
    thread,
    time::Instant,
};
use tokio::sync::{Semaphore, broadcast, oneshot};

const CAPACITY: usize = 4096;
const MAX_BATCH: usize = 65;

/// Live counts since the reactor opened. Read-only batches count too.
#[derive(Clone, Copy, Debug, Default)]
pub struct DbMetrics {
    /// Number of completed drains.
    pub total_batches: u64,
    /// Commands processed, including domain errors.
    pub total_commands: u64,
    /// Commands per drain.
    pub avg_batch_size: f64,
    /// Time spent in the most recent successful SQLite commit, in microseconds.
    pub last_commit_us: u64,
}

#[derive(Default)]
struct Counters {
    batches: AtomicU64,
    commands: AtomicU64,
    commit_us: AtomicU64,
}

struct Pending {
    failed: bool,
    publish: Box<dyn FnOnce()>,
}

struct DbCommand {
    write: bool,
    execute: Box<dyn FnOnce(&Connection) -> Pending + Send>,
}

struct Writer {
    sender: SyncSender<DbCommand>,
    stopped: oneshot::Receiver<io::Result<()>>,
}

struct Handle {
    writer: Mutex<Option<Writer>>,
    capacity: Arc<Semaphore>,
    counters: Arc<Counters>,
    revocations: broadcast::Sender<(AccountId, u64)>,
}

/// Clones share a bounded queue. Dropping the last handle drains accepted writes.
#[derive(Clone)]
pub struct DbReactor(
    Arc<Handle>,
    Option<(AccountId, u64)>,
    Option<crate::ShardLease>,
);

impl DbReactor {
    /// Start the writer and wait for schema setup and optional first-boot import.
    /// Call at startup or use a blocking task if already serving async requests.
    pub fn open(
        db_path: impl Into<PathBuf>,
        legacy_json_path: Option<PathBuf>,
    ) -> io::Result<Self> {
        Self::start(Some(db_path.into()), legacy_json_path, None)
    }

    /// Take an exclusive local authority lock before touching the ledger. Hold
    /// the descriptor on the writer through the final WAL checkpoint and close.
    /// The sidecar stays in place. Process death releases its advisory lock.
    pub fn open_authoritative(
        db_path: impl Into<PathBuf>,
        legacy_json_path: Option<PathBuf>,
    ) -> io::Result<Self> {
        let path = db_path.into();
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let mut name = if path.try_exists()? {
            path.canonicalize()?.into_os_string()
        } else {
            path.as_os_str().to_owned()
        };
        name.push(".authority");
        let lock = File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(name)?;
        lock.try_lock().map_err(|error| {
            io::Error::other(format!("regional authority unavailable ({error})"))
        })?;
        Self::start(Some(path), legacy_json_path, Some(lock))
    }

    /// Start an isolated in-memory writer with identical constraints and batching.
    pub fn in_memory() -> io::Result<Self> {
        Self::start(None, None, None)
    }

    fn start(
        path: Option<PathBuf>,
        legacy: Option<PathBuf>,
        authority: Option<File>,
    ) -> io::Result<Self> {
        let (sender, receiver) = mpsc::sync_channel(CAPACITY);
        let (ready, startup) = mpsc::sync_channel(1);
        let (done, stopped) = oneshot::channel();
        let counters = Arc::new(Counters::default());
        let metrics = counters.clone();
        thread::Builder::new()
            .name("solvane-db-reactor".into())
            .spawn(move || {
                let result = match schema::open(path.as_deref(), legacy.as_deref()) {
                    Ok(mut db) => {
                        if ready.send(Ok(())).is_ok() {
                            run(&mut db, &receiver, &metrics);
                        }
                        finish(db)
                    }
                    Err(error) => {
                        let _ = ready.send(Err(error));
                        return;
                    }
                };
                drop(authority);
                let _ = done.send(result);
            })?;
        startup.recv().map_err(io::Error::other)??;
        Ok(Self(
            Arc::new(Handle {
                writer: Mutex::new(Some(Writer { sender, stopped })),
                capacity: Arc::new(Semaphore::new(CAPACITY)),
                counters,
                revocations: broadcast::channel(CAPACITY).0,
            }),
            None,
            None,
        ))
    }

    /// Stop admission through every clone, drain accepted commands and await SQLite
    /// close. HTTP services may still be dropping idle connections at this point.
    pub async fn close(self) -> io::Result<()> {
        self.0.capacity.close();
        let writer = self
            .0
            .writer
            .lock()
            .map_err(|_| io::Error::other("reactor unavailable"))?
            .take()
            .ok_or_else(|| io::Error::other("reactor already stopped"))?;
        drop(writer.sender);
        writer.stopped.await.map_err(io::Error::other)?
    }

    /// Fence commands already in flight when an account logs out. Every operation
    /// on this handle checks the authenticated epoch in the same writer snapshot.
    #[must_use]
    pub fn for_session(&self, owner: AccountId, epoch: u64) -> Self {
        Self(self.0.clone(), Some((owner, epoch)), self.2)
    }

    /// Check both account revocation and the specific active actor generation
    /// inside the same writer savepoint as the associated command.
    #[must_use]
    pub fn for_shard(&self, lease: crate::ShardLease) -> Self {
        Self(
            self.0.clone(),
            Some((lease.owner, lease.epoch)),
            Some(lease),
        )
    }

    /// Sample counters without a trip through the writer queue.
    pub fn metrics(&self) -> DbMetrics {
        let c = &self.0.counters;
        let total_batches = c.batches.load(Relaxed);
        let total_commands = c.commands.load(Relaxed);
        #[expect(
            clippy::cast_precision_loss,
            reason = "Averages are approximate above 2^53 commands"
        )]
        let avg_batch_size = total_commands as f64 / total_batches.max(1) as f64;
        DbMetrics {
            total_batches,
            total_commands,
            avg_batch_size,
            last_commit_us: c.commit_us.load(Relaxed),
        }
    }

    pub(super) async fn read<T: Send + 'static>(
        &self,
        op: impl FnOnce(&Connection) -> DbResult<T> + Send + 'static,
    ) -> Result<T, StoreError> {
        self.request(false, move |db| Ok((op(db)?, None))).await
    }

    pub(super) async fn write<T: Send + 'static>(
        &self,
        op: impl FnOnce(&Connection) -> DbResult<T> + Send + 'static,
    ) -> Result<T, StoreError> {
        self.request(true, move |db| Ok((op(db)?, None))).await
    }

    /// Every successful epoch change is published after commit, even if the HTTP
    /// caller disconnected. Consumers must fence all sessions on receiver lag.
    pub fn revocations(&self) -> broadcast::Receiver<(AccountId, u64)> {
        self.0.revocations.subscribe()
    }

    pub(super) async fn identity_write<T: Send + 'static>(
        &self,
        op: impl FnOnce(&Connection) -> DbResult<(T, Option<(AccountId, u64)>)> + Send + 'static,
    ) -> Result<T, StoreError> {
        self.request(true, op).await
    }

    async fn request<T: Send + 'static>(
        &self,
        write: bool,
        op: impl FnOnce(&Connection) -> DbResult<(T, Option<(AccountId, u64)>)> + Send + 'static,
    ) -> Result<T, StoreError> {
        // Reserve capacity asynchronously so try_send never waits on the OS thread.
        let permit = self
            .0
            .capacity
            .clone()
            .acquire_owned()
            .await
            .map_err(|_| StoreError::StorageUnavailable)?;
        let (reply, receive) = oneshot::channel();
        let revocations = self.0.revocations.clone();
        let guard = self.1;
        let lease = self.2;
        let execute = Box::new(move |db: &Connection| {
            drop(permit);
            let guarded = || {
                if let Some((owner, epoch)) = guard
                    && crate::identities::epoch(db, owner)? != epoch
                {
                    return Err(StoreError::UnknownAccount.into());
                }
                if let Some(lease) = lease {
                    lease.verify(db)?;
                }
                op(db)
            };
            let result = guarded().map_err(|err| match err {
                DbError::Domain(reason) => reason,
                other => {
                    eprintln!("Database operation failed: {other}");
                    StoreError::StorageUnavailable
                }
            });
            Pending {
                failed: result.is_err(),
                publish: Box::new(move || {
                    let _ = reply.send(result.map(|(value, fence)| {
                        if let Some(epoch) = fence {
                            let _ = revocations.send(epoch);
                        }
                        value
                    }));
                }),
            }
        });
        self.0
            .writer
            .lock()
            .map_err(|_| StoreError::StorageUnavailable)?
            .as_ref()
            .ok_or(StoreError::StorageUnavailable)?
            .sender
            .try_send(DbCommand { write, execute })
            .map_err(|_| StoreError::StorageUnavailable)?;
        receive.await.map_err(|_| StoreError::StorageUnavailable)?
    }
}

fn finish(db: Connection) -> io::Result<()> {
    // The writer queue is empty. A backup reader may still pin a WAL frame.
    // Never truncate its snapshot or hold the zone open waiting for that reader.
    let checkpoint = db
        .row_cached("PRAGMA wal_checkpoint(PASSIVE)", [], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, i64>(2)?,
            ))
        })
        .map_err(io::Error::other);
    if let Ok((busy, frames, written)) = checkpoint
        && (busy != 0 || written < frames)
    {
        eprintln!(
            "SQLite retained committed WAL frames for replay ({written}/{frames} checkpointed)"
        );
    }
    let closed = db.close().map_err(|(_, error)| io::Error::other(error));
    checkpoint.and(closed)
}

fn run(db: &mut Connection, receiver: &Receiver<DbCommand>, metrics: &Counters) {
    let mut batch = Vec::with_capacity(MAX_BATCH);
    let mut pending = Vec::with_capacity(MAX_BATCH);
    while let Ok(first) = receiver.recv() {
        batch.push(first);
        while batch.len() < MAX_BATCH {
            let Ok(command) = receiver.try_recv() else {
                break;
            };
            batch.push(command);
        }
        let count = batch.len();
        if let Err(error) = process(db, &mut batch, &mut pending, metrics) {
            // Dropping every reply fails closed, including reads of tentative writes.
            eprintln!("Database batch failed: {error}");
            pending.clear();
            batch.clear();
            if !db.is_autocommit() {
                break;
            }
        }
        metrics.commands.fetch_add(count as u64, Relaxed);
        metrics.batches.fetch_add(1, Relaxed);
        for reply in pending.drain(..) {
            (reply.publish)();
        }
    }
}

fn process(
    db: &mut Connection,
    batch: &mut Vec<DbCommand>,
    pending: &mut Vec<Pending>,
    metrics: &Counters,
) -> rusqlite::Result<()> {
    if !batch.iter().any(|cmd| cmd.write) {
        // One deferred read snapshot covers all the component queries of a sheet.
        let snapshot = db.transaction()?;
        pending.extend(batch.drain(..).map(|cmd| (cmd.execute)(&snapshot)));
        return snapshot.commit();
    }
    let mut tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    for command in batch.drain(..) {
        if !command.write {
            pending.push((command.execute)(&tx));
            continue;
        }
        let savepoint = tx.savepoint()?;
        let reply = (command.execute)(&savepoint);
        if reply.failed {
            // The default finish behavior rolls back to and releases this savepoint.
            savepoint.finish()?;
        } else {
            savepoint.commit()?;
        }
        pending.push(reply);
    }
    let start = Instant::now();
    tx.commit()?;
    metrics.commit_us.store(
        u64::try_from(start.elapsed().as_micros()).unwrap_or(u64::MAX),
        Relaxed,
    );
    Ok(())
}

#[cfg(test)]
mod tests;
