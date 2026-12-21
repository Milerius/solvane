//! Single-writer account state with local, atomically replaced JSON snapshots.
//!
//! Use the account ID from a verified session for every operation. Characters
//! stay with their original account through guest upgrades.

mod account;
mod character;
mod persistence;
mod progression;
mod roster;

pub(crate) use account::valid_email;
pub use account::{Account, PasswordCheck, Registration, valid_password};
pub use character::{Character, CharacterSummary};

use kernel::{AccountId, CharId};
use std::collections::BTreeMap;
use std::fmt;

const MAX_PROCESSED_TXS: usize = 64;

/// Number of character slots available to one account on each realm.
pub const MAX_CHARACTERS_PER_REALM: usize = 5;

/// Domain failures leave the store unchanged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoreError {
    /// No account exists for the supplied session.
    UnknownAccount,
    /// The login name does not meet the length or alphabet rules.
    InvalidUsername,
    /// The optional email address is malformed.
    InvalidEmail,
    /// The password is outside the accepted length range.
    WeakPassword,
    /// Another player has reserved the login name.
    UsernameTaken,
    /// Another player has reserved the email address.
    EmailTaken,
    /// The identifier and password did not authenticate an account.
    InvalidCredentials,
    /// The realm does not exist in the directory.
    UnknownRealm,
    /// Only a guest may acquire credentials by upgrading.
    AccountAlreadyRegistered,
    /// The character does not belong to this account.
    UnknownCharacter,
    /// No character slots remain on this realm.
    RosterFull,
    /// Another character on this account and realm already uses the name.
    NameTaken,
    /// The deletion confirmation does not match the saved name.
    NameMismatch,
    /// A different account owns this Google subject.
    GoogleAlreadyLinked,
    /// This account is already linked to a different subject.
    AccountAlreadyLinked,
    /// A display name must have 1 through 20 Unicode scalars and no controls.
    InvalidName,
    /// At least one catalog index is out of range.
    InvalidAppearance,
    /// No more IDs can be allocated without wrapping.
    IdExhausted,
    /// A currency or seal balance cannot hold the full award.
    RewardOverflow,
    /// The altar does not offer this recipe.
    UnknownRecipe,
    /// A crafting key must be nonblank, at most 128 bytes and free of controls.
    InvalidTransaction,
    /// This character already owns the reward.
    AlreadyUnlocked,
    /// The character lacks the Sunmarks or regional seals for the recipe.
    InsufficientFunds,
    /// The requested piece is absent from the hero's inventory.
    ItemNotOwned,
    /// Unknown item, invalid quantity or incompatible socket.
    InvalidItem,
    /// Spending requires a positive amount within the available budget.
    InsufficientStatPoints,
    /// Unknown characteristic name.
    InvalidStatKind,
    /// The persistence layer could not complete the command.
    StorageUnavailable,
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "account operation failed ({self:?})")
    }
}

impl std::error::Error for StoreError {}

/// In-memory store. Persist the canonical account records with [`Self::save_atomic`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AccountStore {
    accounts: BTreeMap<AccountId, Account>,
    by_google: BTreeMap<String, AccountId>,
    by_username: BTreeMap<String, AccountId>,
    by_email: BTreeMap<String, AccountId>,
    by_request: BTreeMap<(AccountId, &'static str, u64), CharId>,
    last_char_id: u64,
    last_account_id: u64,
}

impl AccountStore {
    /// Starts with no accounts or reserved identifiers.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Looks up a guest or linked account and its current roster.
    #[must_use]
    pub fn account(&self, id: AccountId) -> Option<&Account> {
        self.accounts.get(&id)
    }

    /// Iterate over validated records when importing a legacy snapshot.
    pub fn accounts(&self) -> impl Iterator<Item = &Account> {
        self.accounts.values()
    }

    /// Respect global ID reservations when editing a single roster in isolation.
    pub fn reserve_ids(&mut self, account: u64, character: u64) {
        self.last_account_id = self.last_account_id.max(account);
        self.last_char_id = self.last_char_id.max(character);
    }
}

#[cfg(test)]
mod tests;
