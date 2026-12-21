//! Account identity, credential checks and session revocation.

use super::{AccountStore, Character, StoreError};
use crate::crypto::{hash_password, verify_password};
use crate::{DEFAULT_REALM_ID, GoogleIdentity, find_realm};
use kernel::{AccountId, CharId};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Read-only view of the identity and roster for an account.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Account {
    /// Stable through the transition from guest to linked account.
    pub id: AccountId,
    /// Absent for guests. Only the stable Google subject is persisted.
    pub google_sub: Option<String>,
    /// Derived from the identity table, never trusted from a legacy export.
    #[serde(skip)]
    pub has_linked_identity: bool,
    /// Trimmed password login name with original casing.
    #[serde(default)]
    pub username: Option<String>,
    /// Optional alternate login identifier.
    #[serde(default)]
    pub email: Option<String>,
    /// Private credential for persistence only.
    #[serde(default)]
    pub password_hash: Option<String>,
    /// Only tokens for this epoch can act on the account.
    #[serde(default)]
    pub session_epoch: u64,
    /// Last realm selected by the player.
    #[serde(default)]
    pub preferred_realm: Option<String>,
    /// Most recently selected or created character on each realm.
    #[serde(default)]
    pub active_char_by_realm: BTreeMap<String, CharId>,
    /// High water mark to prevent ID reuse after deletion and restart.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub highest_deleted_char_id: Option<CharId>,
    /// All characters owned by this account in creation order.
    pub characters: Vec<Character>,
}

impl Account {
    /// Guests have neither a linked identity nor a password login.
    pub fn is_guest(&self) -> bool {
        !self.has_linked_identity && self.google_sub.is_none() && self.username.is_none()
    }

    /// The selected hero, falling back to the newest hero on the same realm.
    pub fn active_character(&self) -> Option<&Character> {
        let realm = self.preferred_realm.as_deref().unwrap_or(DEFAULT_REALM_ID);
        if let Some(&id) = self.active_char_by_realm.get(realm)
            && let Some(hero) = self
                .characters
                .iter()
                .find(|c| c.id == id && c.realm_id == realm)
        {
            return Some(hero);
        }
        self.characters.iter().rfind(|hero| hero.realm_id == realm)
    }
}

pub(super) fn valid_username(name: &str) -> bool {
    (3..=24).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
}

pub(crate) fn valid_email(email: &str) -> bool {
    let Some((local, domain)) = email.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !domain.contains('@')
        && domain.contains('.')
        && domain.split('.').all(|label| !label.is_empty())
        && email.chars().take(121).count() <= 120
        && !email.contains(|c: char| c.is_whitespace() || c.is_control())
}

/// Shared password policy for registration and verified credential changes.
pub fn valid_password(password: &str) -> bool {
    (8..=128).contains(&password.chars().take(129).count())
}

/// Validated credentials prepared off the account writer's critical path.
pub struct Registration {
    username: String,
    email: Option<String>,
    password_hash: String,
}

impl Registration {
    /// Validate input before performing the expensive password derivation.
    pub fn prepare(
        username: &str,
        email: Option<&str>,
        password: &str,
        salt: [u8; 16],
    ) -> Result<Self, StoreError> {
        let username = username.trim();
        let email = email.filter(|s| !s.is_empty());
        if !valid_username(username) {
            return Err(StoreError::InvalidUsername);
        }
        if email.is_some_and(|s| !valid_email(s)) {
            return Err(StoreError::InvalidEmail);
        }
        if !valid_password(password) {
            return Err(StoreError::WeakPassword);
        }
        Ok(Self {
            username: username.to_owned(),
            email: email.map(str::to_owned),
            password_hash: hash_password(password, salt),
        })
    }
}

/// Owned password lookup so callers can release the store lock before verification.
pub struct PasswordCheck(Option<(AccountId, String)>);

impl PasswordCheck {
    /// Wrap an indexed credential lookup for off-thread verification.
    pub fn from_lookup(entry: Option<(AccountId, String)>) -> Self {
        Self(entry)
    }

    /// Perform one derivation even for unknown identifiers.
    pub fn verify(self, password: &str) -> Result<AccountId, StoreError> {
        if !valid_password(password) {
            return Err(StoreError::InvalidCredentials);
        }
        let Some((id, encoded)) = self.0 else {
            std::hint::black_box(hash_password(password, [0; 16]));
            return Err(StoreError::InvalidCredentials);
        };
        verify_password(password, &encoded)
            .then_some(id)
            .ok_or(StoreError::InvalidCredentials)
    }
}

impl AccountStore {
    /// Allocates a new account without an external identity.
    pub fn create_guest(&mut self) -> Result<AccountId, StoreError> {
        let id = AccountId(
            self.last_account_id
                .checked_add(1)
                .ok_or(StoreError::IdExhausted)?,
        );
        self.last_account_id = id.0;
        self.accounts.insert(
            id,
            Account {
                id,
                google_sub: None,
                has_linked_identity: false,
                username: None,
                email: None,
                password_hash: None,
                session_epoch: 0,
                preferred_realm: None,
                active_char_by_realm: BTreeMap::new(),
                highest_deleted_char_id: None,
                characters: Vec::new(),
            },
        );
        Ok(id)
    }

    /// Create a new account with a unique login and optional email.
    pub fn register_account(
        &mut self,
        username: &str,
        email: Option<&str>,
        password: &str,
        salt: [u8; 16],
    ) -> Result<AccountId, StoreError> {
        let registration = Registration::prepare(username, email, password, salt)?;
        self.register_prepared(None, registration)
    }

    /// Keep a guest's identity, full roster and progression when adding credentials.
    pub fn upgrade_guest_account(
        &mut self,
        id: AccountId,
        username: &str,
        email: Option<&str>,
        password: &str,
        salt: [u8; 16],
    ) -> Result<AccountId, StoreError> {
        let registration = Registration::prepare(username, email, password, salt)?;
        self.register_prepared(Some(id), registration)
    }

    /// Commit precomputed credentials, checking both indexes under the writer lock.
    pub fn register_prepared(
        &mut self,
        guest: Option<AccountId>,
        registration: Registration,
    ) -> Result<AccountId, StoreError> {
        if let Some(id) = guest
            && !self
                .account(id)
                .ok_or(StoreError::UnknownAccount)?
                .is_guest()
        {
            return Err(StoreError::AccountAlreadyRegistered);
        }
        let username = registration.username.to_ascii_lowercase();
        let email = registration.email.as_ref().map(|s| s.to_lowercase());
        if self.by_username.contains_key(&username) {
            return Err(StoreError::UsernameTaken);
        }
        if email
            .as_ref()
            .is_some_and(|key| self.by_email.contains_key(key))
        {
            return Err(StoreError::EmailTaken);
        }
        let id = match guest {
            Some(id) => id,
            None => self.create_guest()?,
        };
        let account = self
            .accounts
            .get_mut(&id)
            .ok_or(StoreError::UnknownAccount)?;
        self.by_username.insert(username, id);
        if let Some(key) = email {
            self.by_email.insert(key, id);
        }
        account.username = Some(registration.username);
        account.email = registration.email;
        account.password_hash = Some(registration.password_hash);
        Ok(id)
    }

    /// Fetch only the credential needed by a blocking verification task.
    pub fn password_check(&self, identifier: &str) -> PasswordCheck {
        let key = identifier.trim().to_lowercase();
        let entry = self
            .by_username
            .get(&key)
            .or_else(|| self.by_email.get(&key))
            .and_then(|&id| Some((id, self.account(id)?.password_hash.clone()?)));
        PasswordCheck(entry)
    }

    /// Authenticate with either the username or the optional email.
    pub fn authenticate_password(
        &self,
        identifier: &str,
        password: &str,
    ) -> Result<AccountId, StoreError> {
        self.password_check(identifier).verify(password)
    }

    /// Invalidate previously issued sessions without ever reusing an epoch.
    pub fn revoke_sessions(&mut self, id: AccountId) -> Result<u64, StoreError> {
        let account = self
            .accounts
            .get_mut(&id)
            .ok_or(StoreError::UnknownAccount)?;
        account.session_epoch = account
            .session_epoch
            .checked_add(1)
            .ok_or(StoreError::IdExhausted)?;
        Ok(account.session_epoch)
    }

    /// Remember a valid selection without moving characters between realms.
    pub fn set_preferred_realm(&mut self, id: AccountId, realm_id: &str) -> Result<(), StoreError> {
        let realm = find_realm(realm_id).ok_or(StoreError::UnknownRealm)?;
        let account = self
            .accounts
            .get_mut(&id)
            .ok_or(StoreError::UnknownAccount)?;
        account.preferred_realm = Some(realm.id.to_owned());
        Ok(())
    }

    /// Links a verified Google subject exactly once without moving any characters.
    /// Repeating the same link is safe. Neither endpoint may be reassigned.
    pub fn link_google(
        &mut self,
        id: AccountId,
        identity: &GoogleIdentity,
    ) -> Result<AccountId, StoreError> {
        let account = self
            .accounts
            .get_mut(&id)
            .ok_or(StoreError::UnknownAccount)?;
        if let Some(sub) = &account.google_sub {
            if sub == identity.sub() {
                return Ok(id);
            }
            return Err(StoreError::AccountAlreadyLinked);
        }
        if self.by_google.contains_key(identity.sub()) {
            return Err(StoreError::GoogleAlreadyLinked);
        }
        self.by_google.insert(identity.sub().to_owned(), id);
        account.google_sub = Some(identity.sub().to_owned());
        Ok(id)
    }

    /// Recovers the account for a verified subject or creates it on first sign-in.
    pub fn sign_in_google(&mut self, identity: &GoogleIdentity) -> Result<AccountId, StoreError> {
        if let Some(&id) = self.by_google.get(identity.sub()) {
            return Ok(id);
        }
        let id = self.create_guest()?;
        self.link_google(id, identity)
    }
}
