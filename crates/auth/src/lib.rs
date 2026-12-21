//! Server-side identity, Google OAuth with PKCE, signed sessions and local persistence.
//!
//! Start a flow with [`build_google_auth_url`], then [`OAuthStateTracker::consume`]
//! the callback state with the same browser binding. Exchange the code using the
//! recovered verifier and supply trusted RS256 verification to
//! [`GoogleCallback::validate_id_token`] before linking or signing in.
//!
//! Check [`SessionSigner::verify`] claims against [`Account::session_epoch`]. Save the
//! single-writer [`AccountStore`] before acknowledging durable changes.

pub mod crypto;
pub mod dye_catalog;
pub mod economy;
pub mod oauth;
pub mod privy;
mod production;
pub use production::{ProductionSigner, SessionVerifier};
pub mod realms;
pub mod session;
pub mod store;

pub use economy::{CRAFT_RECIPES, CharmBonuses, CraftRecipe};
pub use oauth::{
    GoogleAuthRequest, GoogleCallback, GoogleIdentity, GoogleSignature, OAuthError,
    OAuthStateTracker, build_google_auth_url,
};
pub use realms::{DEFAULT_REALM_ID, REALMS, RealmInfo, find_realm};
pub use session::{SessionClaims, SessionError, SessionSigner};
pub use store::{
    Account, AccountStore, Character, CharacterSummary, MAX_CHARACTERS_PER_REALM, StoreError,
};

pub mod items;
mod stats;
pub use items::{
    AllocatedStats, ComputedStats, EquipSlot, ITEM_CATALOG, ItemDef, ItemKind, ItemRarity,
    StatBlock, StatBonus, StatKind, deterministic_loot_drop, find_item, item_for_slot_piece,
    starter_items_for_class,
};
