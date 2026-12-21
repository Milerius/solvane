mod accounts;
mod migration;
mod persistence;
mod progression;
mod roster;

use super::{Account, AccountStore, CharacterSummary, StoreError};
use crate::{DEFAULT_REALM_ID, GoogleIdentity};
use kernel::{AccountId, CharId, CharacterAppearance, RegionId};
use std::error::Error;
use std::fs::{self, File};
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

type TestResult = Result<(), Box<dyn Error>>;
const LOOK: [u8; 12] = [1, 0, 4, 6, 1, 16, 43, 25, 60, 2, 3, 1];
const MAX_LOOK: [u8; 12] = [7, 1, 5, 7, 3, 31, 63, 63, 63, 2, 3, 3];

fn identity(sub: &str) -> GoogleIdentity {
    GoogleIdentity {
        sub: sub.to_owned(),
        email: Some("hero@example.com".into()),
        name: None,
    }
}

struct TestDir(PathBuf);

impl TestDir {
    fn create() -> io::Result<Self> {
        static NEXT_ID: AtomicU64 = AtomicU64::new(0);
        let root =
            std::env::var_os("CARGO_TARGET_DIR").map_or_else(std::env::temp_dir, PathBuf::from);
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let path = root.join(format!("auth-test-{}-{id}", std::process::id()));
        fs::create_dir(&path)?;
        Ok(Self(path))
    }
}

impl Drop for TestDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
