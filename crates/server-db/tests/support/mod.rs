use server_db::DbReactor;
use std::{
    io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

pub struct Database(PathBuf);

impl Database {
    pub fn new() -> io::Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "solvane-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&path)?;
        Ok(Self(path.join("solvane.db")))
    }
    pub fn path(&self) -> &Path {
        &self.0
    }
    pub fn open(&self) -> io::Result<DbReactor> {
        DbReactor::open(self.path(), None)
    }
}
impl Drop for Database {
    fn drop(&mut self) {
        if let Some(dir) = self.0.parent() {
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}
