//! Atomic JSON snapshots and validation of imported accounts and indexes.

use super::{
    Account, AccountStore,
    account::{valid_email, valid_username},
    roster::validate_name,
};
use crate::{find_realm, oauth::valid_subject};
use std::collections::BTreeSet;
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufReader, BufWriter, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

impl AccountStore {
    /// Writes a complete JSON array in a private, same-directory temporary file,
    /// syncs the data and atomically renames it over the previous snapshot.
    /// On Unix a directory sync error can be reported after the rename has succeeded.
    pub fn save_atomic(&self, path: impl AsRef<Path>) -> io::Result<()> {
        static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);
        let path = path.as_ref();
        let name = path.file_name().ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "missing snapshot file name")
        })?;
        let mut temp_name = name.to_os_string();
        let counter = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
        temp_name.push(format!(".{}.{}.tmp", std::process::id(), counter));
        let temp = path.with_file_name(temp_name);
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let file = options.open(&temp)?;
        let result = self
            .write_snapshot(file)
            .and_then(|()| fs::rename(&temp, path));
        if let Err(error) = result {
            let _ = fs::remove_file(&temp);
            return Err(error);
        }
        #[cfg(unix)]
        {
            let parent = path
                .parent()
                .filter(|dir| !dir.as_os_str().is_empty())
                .unwrap_or_else(|| Path::new("."));
            File::open(parent)?.sync_all()?;
        }
        Ok(())
    }

    fn write_snapshot(&self, file: File) -> io::Result<()> {
        let mut writer = BufWriter::new(file);
        let accounts: Vec<_> = self.accounts.values().collect();
        serde_json::to_writer(&mut writer, &accounts)?;
        writer.flush()?;
        writer.get_ref().sync_all()
    }

    /// Loads a fresh store, rejecting invalid data before exposing any records.
    /// Rebuild indexes and recover the highest allocated ID, including deleted heroes.
    pub fn load(path: impl AsRef<Path>) -> io::Result<Self> {
        let reader = BufReader::new(File::open(path)?);
        let accounts: Vec<Account> = serde_json::from_reader(reader)?;
        Self::from_accounts(accounts)
    }

    /// Validate persisted records and rebuild secondary indexes.
    pub fn from_accounts(accounts: Vec<Account>) -> io::Result<Self> {
        let invalid = |message| io::Error::new(io::ErrorKind::InvalidData, message);
        let mut store = Self::new();
        let mut char_ids = BTreeSet::new();
        for account in accounts {
            if account.id.0 == 0 || store.accounts.contains_key(&account.id) {
                return Err(invalid("invalid or duplicate account ID"));
            }
            if let Some(sub) = &account.google_sub
                && (!valid_subject(sub)
                    || store.by_google.insert(sub.clone(), account.id).is_some())
            {
                return Err(invalid("invalid or duplicate Google subject"));
            }
            if let Some(name) = &account.username
                && (!valid_username(name)
                    || store
                        .by_username
                        .insert(name.to_ascii_lowercase(), account.id)
                        .is_some())
            {
                return Err(invalid("invalid or duplicate username"));
            }
            if let Some(email) = &account.email
                && (!valid_email(email)
                    || store
                        .by_email
                        .insert(email.to_lowercase(), account.id)
                        .is_some())
            {
                return Err(invalid("invalid or duplicate email"));
            }
            if account
                .preferred_realm
                .as_deref()
                .is_some_and(|id| find_realm(id).is_none())
            {
                return Err(invalid("invalid preferred realm"));
            }
            if let Some(id) = account.highest_deleted_char_id {
                store.last_char_id = store.last_char_id.max(id.0);
            }
            for character in &account.characters {
                let realm =
                    find_realm(&character.realm_id).ok_or_else(|| invalid("invalid realm"))?;
                validate_name(&character.name).map_err(|_| invalid("invalid character name"))?;
                for (key, reply) in &character.craft_receipts {
                    if reply.char_id != character.id
                        || reply.realm_id != character.realm_id
                        || !character.processed_txs.contains(key)
                        || reply.processed_txs.last() != Some(key)
                    {
                        return Err(invalid("invalid crafting receipt"));
                    }
                }
                // Kernel deserialization has already checked each appearance byte.
                if character.id.0 == 0 || !char_ids.insert(character.id) {
                    return Err(invalid("invalid or duplicate character ID"));
                }
                let key = (account.id, realm.id, character.request_id);
                if store.by_request.insert(key, character.id).is_some() {
                    return Err(invalid("duplicate creation request"));
                }
                store.last_char_id = store.last_char_id.max(character.id.0);
            }
            store.last_account_id = store.last_account_id.max(account.id.0);
            store.accounts.insert(account.id, account);
        }
        Ok(store)
    }
}
