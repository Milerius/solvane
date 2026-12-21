//! Account, realm and roster operations.

use crate::sql::CachedSql;
use crate::{
    DbReactor, identities,
    repository::{account, edit_roster},
};
use auth::{
    Account, Character, CharacterSummary, StoreError,
    store::{PasswordCheck, Registration},
};
use kernel::{AccountId, CharId, ClassId, EquipmentLoadout, dye_catalog::default_appearance};
use rusqlite::OptionalExtension;
use tokio::{sync::Semaphore, task};

async fn password_work<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, StoreError> + Send + 'static,
) -> Result<T, StoreError> {
    static SLOTS: Semaphore = Semaphore::const_new(4);
    static CAPACITY: Semaphore = Semaphore::const_new(36);
    dispatch(&CAPACITY, &SLOTS, work).await
}

async fn dispatch<T: Send + 'static>(
    capacity: &'static Semaphore,
    slots: &'static Semaphore,
    work: impl FnOnce() -> Result<T, StoreError> + Send + 'static,
) -> Result<T, StoreError> {
    let queued = capacity
        .try_acquire()
        .map_err(|_| StoreError::StorageUnavailable)?;
    let permit = slots
        .acquire()
        .await
        .map_err(|_| StoreError::StorageUnavailable)?;
    task::spawn_blocking(move || {
        let _permit = (permit, queued);
        work()
    })
    .await
    .map_err(|_| StoreError::StorageUnavailable)?
}

impl DbReactor {
    /// Create a guest and starter hero in a single command.
    pub async fn create_guest(
        &self,
        request_id: u64,
        name: String,
        appearance: [u8; 12],
        equipment: Option<[u8; 4]>,
    ) -> Result<(AccountId, CharId), StoreError> {
        self.create_guest_in_realm(
            auth::DEFAULT_REALM_ID,
            request_id,
            name,
            appearance,
            equipment,
        )
        .await
    }

    /// Create a starter on the local ledger without also allocating a default-realm hero.
    pub async fn create_guest_in_realm(
        &self,
        realm: &'static str,
        request_id: u64,
        name: String,
        appearance: [u8; 12],
        equipment: Option<[u8; 4]>,
    ) -> Result<(AccountId, CharId), StoreError> {
        self.write(move |db| {
            edit_roster(db, None, |store| {
                let owner = store.create_guest()?;
                if realm != auth::DEFAULT_REALM_ID {
                    store.set_preferred_realm(owner, realm)?;
                }
                let gear = equipment
                    .map(kernel::EquipmentLoadout::try_from)
                    .transpose()
                    .map_err(|_| StoreError::InvalidAppearance)?;
                let id = store
                    .create_character_in_realm(owner, request_id, realm, &name, appearance, gear)?;
                Ok((owner, id))
            })
        })
        .await
    }

    /// Register credentials using a fresh caller-provided random salt.
    pub async fn register_account(
        &self,
        username: String,
        email: Option<String>,
        password: String,
        salt: [u8; 16],
    ) -> Result<AccountId, StoreError> {
        self.register(None, username, email, password, salt).await
    }

    /// Preserve the guest roster and invalidate old sessions after a successful upgrade.
    pub async fn upgrade_guest(
        &self,
        owner: AccountId,
        username: String,
        email: Option<String>,
        password: String,
        salt: [u8; 16],
    ) -> Result<AccountId, StoreError> {
        self.register(Some(owner), username, email, password, salt)
            .await
    }

    async fn register(
        &self,
        owner: Option<AccountId>,
        username: String,
        email: Option<String>,
        password: String,
        salt: [u8; 16],
    ) -> Result<AccountId, StoreError> {
        let registration = password_work(move || {
            Registration::prepare(&username, email.as_deref(), &password, salt)
        })
        .await?;
        self.identity_write(move |db| {
            let id = edit_roster(db, owner, |store| {
                store.register_prepared(owner, registration)
            })?;
            let fence = if owner.is_some() {
                Some((id, identities::revoke(db, id)?))
            } else {
                None
            };
            Ok((id, fence))
        })
        .await
    }

    /// Change a password only after checking the old secret off the writer.
    /// A concurrent reset or logout invalidates this exact authorization.
    pub async fn reset_password(
        &self,
        owner: AccountId,
        epoch: u64,
        old: String,
        new: String,
        salt: [u8; 16],
    ) -> Result<u64, StoreError> {
        let saved = self
            .get_account(owner)
            .await?
            .password_hash
            .ok_or(StoreError::InvalidCredentials)?;
        let replacement = password_work(move || {
            PasswordCheck::from_lookup(Some((owner, saved))).verify(&old)?;
            if !auth::store::valid_password(&new) {
                return Err(StoreError::WeakPassword);
            }
            Ok(auth::crypto::hash_password(&new, salt))
        })
        .await?;
        self.identity_write(move |db| {
            let rows = db.execute_cached(
                "UPDATE accounts SET password_hash=? WHERE account_id=? AND session_epoch=?",
                rusqlite::params![replacement, owner.0, epoch.cast_signed()],
            )?;
            if rows != 1 {
                return Err(StoreError::UnknownAccount.into());
            }
            let next = identities::revoke(db, owner)?;
            Ok((next, Some((owner, next))))
        })
        .await
    }

    /// Resolve a username or email on the writer and verify on the blocking pool.
    pub async fn authenticate_password(
        &self,
        identifier: String,
        password: String,
    ) -> Result<AccountId, StoreError> {
        self.authenticate_session(identifier, password)
            .await
            .map(|p| p.0)
    }

    /// Bind the authentication result to the epoch read with the password hash.
    /// A concurrent credential reset cannot promote a stale password check.
    pub async fn authenticate_session(
        &self,
        identifier: String,
        password: String,
    ) -> Result<(AccountId, u64), StoreError> {
        let (check, epoch) = self
            .read(move |db| {
                let key = identifier.trim().to_lowercase();
                let entry = db
                    .prepare_cached(
                        "SELECT account_id,password_hash,session_epoch FROM accounts
                WHERE (username_key=?1 OR email_key=?1) AND password_hash IS NOT NULL",
                    )?
                    .query_row([key], |r| {
                        Ok((
                            (AccountId(r.get(0)?), r.get(1)?),
                            r.get::<_, i64>(2)?.cast_unsigned(),
                        ))
                    })
                    .optional()?;
                let (credential, epoch) = entry.unzip();
                Ok((
                    PasswordCheck::from_lookup(credential),
                    epoch.unwrap_or_default(),
                ))
            })
            .await?;
        password_work(move || check.verify(&password))
            .await
            .map(|id| (id, epoch))
    }

    /// Return the new session epoch.
    pub async fn revoke_sessions(&self, owner: AccountId) -> Result<u64, StoreError> {
        self.identity_write(move |db| {
            let next = identities::revoke(db, owner)?;
            Ok((next, Some((owner, next))))
        })
        .await
    }

    /// Load an account, its realm selections and its roster.
    pub async fn get_account(&self, owner: AccountId) -> Result<Account, StoreError> {
        self.read(move |db| account(db, owner)).await
    }

    /// Load the selected hero, falling back only within the preferred realm.
    pub async fn active_character(&self, owner: AccountId) -> Result<Character, StoreError> {
        self.read(move |db| {
            account(db, owner)?
                .active_character()
                .cloned()
                .ok_or_else(|| StoreError::UnknownCharacter.into())
        })
        .await
    }

    /// Switch realms without creating a character.
    pub async fn set_preferred_realm(
        &self,
        owner: AccountId,
        realm: String,
    ) -> Result<(), StoreError> {
        self.select_realm(owner, realm, false).await
    }

    /// Switch realms and optionally create the first character there.
    pub async fn select_realm(
        &self,
        owner: AccountId,
        realm: String,
        create_starter: bool,
    ) -> Result<(), StoreError> {
        self.write(move |db| {
            edit_roster(db, Some(owner), |store| {
                store.set_preferred_realm(owner, &realm)?;
                let a = store.account(owner).ok_or(StoreError::UnknownAccount)?;
                if create_starter && a.active_character().is_none() {
                    let name: String = a
                        .username
                        .as_deref()
                        .unwrap_or("Guest")
                        .chars()
                        .take(20)
                        .collect();
                    store.create_character_in_realm(
                        owner,
                        u64::MAX,
                        &realm,
                        &name,
                        default_appearance(ClassId::AEGISWARDEN),
                        None,
                    )?;
                }
                Ok(())
            })
        })
        .await
    }

    /// Create a hero once per owner, realm and request key.
    pub async fn create_character_in_realm(
        &self,
        owner: AccountId,
        request_id: u64,
        realm: String,
        name: String,
        appearance: [u8; 12],
        equipment: Option<[u8; 4]>,
    ) -> Result<CharId, StoreError> {
        self.write(move |db| {
            edit_roster(db, Some(owner), |store| {
                let gear = equipment
                    .map(EquipmentLoadout::try_from)
                    .transpose()
                    .map_err(|_| StoreError::InvalidAppearance)?;
                store.create_character_in_realm(owner, request_id, &realm, &name, appearance, gear)
            })
        })
        .await
    }

    /// Edit name, appearance and optional owned gear atomically.
    pub async fn update_character(
        &self,
        owner: AccountId,
        id: CharId,
        name: String,
        appearance: [u8; 12],
        equipment: Option<[u8; 4]>,
    ) -> Result<CharacterSummary, StoreError> {
        self.write(move |db| {
            edit_roster(db, Some(owner), |store| {
                store.rename_character(owner, id, &name)?;
                store.update_appearance(owner, id, appearance)?;
                if let Some(bytes) = equipment {
                    store.update_equipment(owner, id, bytes)?;
                }
                Ok(())
            })?;
            let h = crate::repository::character(db, owner, id, true)?;
            Ok(crate::builds::project(db, &h)?.sheet)
        })
        .await
    }

    /// Select a character and its realm together.
    pub async fn select_character(
        &self,
        owner: AccountId,
        id: CharId,
    ) -> Result<CharId, StoreError> {
        self.write(move |db| {
            edit_roster(db, Some(owner), |store| store.select_character(owner, id))
        })
        .await
    }

    /// Confirm by exact name and retire the ID permanently.
    pub async fn delete_character(
        &self,
        owner: AccountId,
        id: CharId,
        confirm_name: String,
    ) -> Result<(), StoreError> {
        self.write(move |db| {
            edit_roster(db, Some(owner), |store| {
                store.delete_character(owner, id, &confirm_name)
            })
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn password_capacity_is_bounded_and_released_even_on_cancellation_or_worker_failure() {
        static QUEUE: Semaphore = Semaphore::const_new(2);
        static LANES: Semaphore = Semaphore::const_new(1);
        let run = || dispatch(&QUEUE, &LANES, || Ok(1));
        let busy = LANES.acquire().await.unwrap();
        {
            let first = run();
            let second = run();
            tokio::pin!(first, second);
            tokio::select! {
                biased;
                _=&mut first=>panic!("busy lane"),
                _=&mut second=>panic!("busy lane"),
                ()=std::future::ready(())=>{},
            }
            assert_eq!(QUEUE.available_permits(), 0);
            assert_eq!(run().await, Err(StoreError::StorageUnavailable));
        }
        assert_eq!(QUEUE.available_permits(), 2);
        drop(busy);
        let failed = dispatch(&QUEUE, &LANES, || -> Result<(), StoreError> {
            panic!("injected worker failure")
        });
        assert_eq!(failed.await, Err(StoreError::StorageUnavailable));
        assert_eq!(run().await, Ok(1));
        LANES.close();
        assert_eq!(run().await, Err(StoreError::StorageUnavailable));
        assert_eq!(QUEUE.available_permits(), 2);
    }
}
