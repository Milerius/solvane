//! Single-writer persistence for server accounts and character progression.

mod achievements;
mod api;
mod content;
mod identities;
pub use achievements::{ACHIEVEMENTS, Achievement, CombatCredit, FAMILY_BY_KIND, Success};
pub use identities::Identity;
mod position;
mod travel;
pub use position::{PositionCheckpoint, SavedPosition};
pub use travel::{SATCHEL_ITEMS, ShardLease, TravelOrder, TravelReceipt};
mod builds;
pub use builds::EquipmentOrder;
mod registry;
pub use builds::Build;
pub use registry::{GEAR, Item, PANOPLIES, Panoply};
mod sets;
mod workshop;
pub use sets::{EQUIPMENT_SETS, EquipmentSet, SetBonus, character_summary, equipped_sets};
pub use workshop::{
    CHEST_MATERIALS, FAMILIES, FAMILY_RECIPES, PROFESSION_NAMES, Profession, Recipe,
    WORKSHOP_ITEMS, WORKSHOP_RECIPES,
};
mod battle;
mod drops;
mod dungeon;
pub use drops::{DropRates, DropTerms, widen};
mod encounter;
pub use battle::{BattleKey, BattleWrite, DescentWrite, SavedBattle};
mod visits;
pub use dungeon::*;
pub use visits::SavedDescent;
mod gameplay;
mod prestige;
pub use encounter::{DROP_PREFIX, EncounterGrant, FIRST_SOURCES, SOURCES};
pub use prestige::*;
pub mod reactor;
mod repository;
mod schema;
mod sql;

pub use auth::{EquipSlot, StatKind};
pub use gameplay::QuestGrant;
pub use reactor::{DbMetrics, DbReactor};

use auth::StoreError;
use std::io;

type DbResult<T> = Result<T, DbError>;

#[derive(Debug)]
enum DbError {
    Domain(StoreError),
    Sql(rusqlite::Error),
    Data(io::Error),
}

impl From<StoreError> for DbError {
    fn from(error: StoreError) -> Self {
        Self::Domain(error)
    }
}
impl From<rusqlite::Error> for DbError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sql(error)
    }
}
impl From<io::Error> for DbError {
    fn from(error: io::Error) -> Self {
        Self::Data(error)
    }
}
impl From<serde_json::Error> for DbError {
    fn from(error: serde_json::Error) -> Self {
        Self::Data(error.into())
    }
}
impl std::fmt::Display for DbError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Domain(e) => e.fmt(f),
            Self::Sql(e) => e.fmt(f),
            Self::Data(e) => e.fmt(f),
        }
    }
}
impl std::error::Error for DbError {}
