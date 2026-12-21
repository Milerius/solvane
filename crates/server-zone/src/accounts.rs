//! Shared reactor handle and zone-side write accounting.

use auth::StoreError;
use server_db::DbReactor;
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering::Relaxed},
};

pub(super) use server_db::DROP_PREFIX;

#[derive(Clone)]
pub(super) struct Accounts {
    pub db: DbReactor,
    pub deployment: crate::sharding::Deployment,
    pub content: Arc<crate::content_reload::ContentStore>,
    pub runtime: Arc<crate::limits::Runtime>,
    pub chat: Arc<tokio::sync::Mutex<crate::auth_http::WorldChat>>,
    pending: Arc<AtomicU64>,
}

struct Pending<'a>(&'a AtomicU64);

impl Drop for Pending<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Relaxed);
    }
}

impl Accounts {
    #[cfg(test)]
    pub fn new(db: DbReactor) -> Self {
        Self::with_content(db, crate::content_reload::ContentStore::fixture())
    }

    pub fn with_content(db: DbReactor, content: Arc<crate::content_reload::ContentStore>) -> Self {
        Self {
            content,
            db,
            deployment: crate::sharding::Deployment::default(),
            runtime: Arc::default(),
            chat: Arc::default(),
            pending: Arc::default(),
        }
    }

    pub fn muted(&self, owner: kernel::AccountId) -> bool {
        self.deployment.enforce && self.runtime.antibot.muted(owner)
    }

    // Count pending commands through the writer's post-commit response.
    pub fn queued_writes(&self) -> u64 {
        self.pending.load(Relaxed)
    }

    pub async fn write<T>(
        &self,
        request: impl Future<Output = Result<T, StoreError>>,
    ) -> Result<T, StoreError> {
        self.pending.fetch_add(1, Relaxed);
        let _pending = Pending(&self.pending);
        request.await
    }
}
