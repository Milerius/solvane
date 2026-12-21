//! Character records, roster summaries and upgrades for legacy snapshots.

use super::MAX_PROCESSED_TXS;
use crate::{AllocatedStats, ComputedStats, DEFAULT_REALM_ID, items::initial_inventory};
use kernel::{CharId, CharacterAppearance, EquipmentLoadout, dye_catalog::default_equipment};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

fn recent_transactions<'de, D: serde::Deserializer<'de>>(
    input: D,
) -> Result<Vec<String>, D::Error> {
    let mut keys = Vec::<String>::deserialize(input)?;
    keys.drain(..keys.len().saturating_sub(MAX_PROCESSED_TXS));
    Ok(keys)
}

/// One character, including the creation request needed to recognize a retry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "CharacterRecord")]
pub struct Character {
    /// Globally unique character ID.
    pub id: CharId,
    /// Creation request ID scoped to the owning account and realm.
    pub request_id: u64,
    /// Home realm.
    #[serde(default = "default_realm_id")]
    pub realm_id: String,
    /// Validated player-selected display name.
    pub name: String,
    /// Twelve catalog selections in the kernel's wire order.
    pub appearance: CharacterAppearance,
    /// Validated head, weapon, offhand and back selections.
    pub equipment_bytes: [u8; 4],
    /// Current level, starting at one.
    pub level: u16,
    /// Experience remaining after level rollover.
    pub xp: u32,
    /// Current currency balance.
    pub kamas: u64,
    /// Vault Seals by region.
    pub seals: [u16; 3],
    /// Characteristic points and their permanent distribution.
    #[serde(default)]
    pub allocated_stats: AllocatedStats,
    /// Catalog IDs and positive quantities owned by this character.
    #[serde(default)]
    pub inventory: BTreeMap<String, u32>,
    /// Durable Chronicle progress counters.
    #[serde(default)]
    pub milestones: BTreeMap<String, u32>,
    /// Permanent Tally Altar recipe IDs in purchase order.
    pub unlocked_charms: Vec<String>,
    /// Recent successful transaction keys, oldest first.
    pub processed_txs: Vec<String>,
    /// Original replies for durable retries through later edits and awards.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub craft_receipts: BTreeMap<String, CharacterSummary>,
}

pub(super) const fn default_level() -> u16 {
    1
}

fn default_realm_id() -> String {
    DEFAULT_REALM_ID.to_owned()
}

/// Public roster entry, omitting the account's private creation request ID.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(remote = "Self")]
pub struct CharacterSummary {
    /// Authoritative projection of the saved level, gear, charms and allocation.
    #[serde(default)]
    pub stats: ComputedStats,
    /// Stable roster identity.
    pub char_id: CharId,
    /// Home realm.
    #[serde(default = "default_realm_id")]
    pub realm_id: String,
    /// Display name.
    pub name: String,
    /// Appearance selections in wire order.
    pub appearance_bytes: [u8; 12],
    /// Socket selections in wire order.
    pub equipment_bytes: [u8; 4],
    /// Current level, starting at one.
    #[serde(default = "default_level")]
    pub level: u16,
    /// Progress towards the next level.
    #[serde(default)]
    pub xp: u32,
    /// Sunmarks earned.
    #[serde(default)]
    pub kamas: u64,
    /// Regional Vault Seals in continent order.
    #[serde(default)]
    pub seals: [u16; 3],
    /// Characteristic points and their permanent distribution.
    #[serde(default)]
    pub allocated_stats: AllocatedStats,
    /// Catalog IDs and positive quantities owned by this character.
    #[serde(default)]
    pub inventory: BTreeMap<String, u32>,
    /// Durable Chronicle progress counters.
    #[serde(default)]
    pub milestones: BTreeMap<String, u32>,
    /// Permanent Tally Altar recipe IDs in purchase order.
    #[serde(default)]
    pub unlocked_charms: Vec<String>,
    /// Most recent 64 successful crafting keys, oldest first.
    #[serde(default, deserialize_with = "recent_transactions")]
    pub processed_txs: Vec<String>,
}

// Use the derived wire shape but rebuild legacy receipts missing inventory or stats.
impl Serialize for CharacterSummary {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        Self::serialize(self, serializer)
    }
}

impl<'de> Deserialize<'de> for CharacterSummary {
    fn deserialize<D: serde::Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        let mut summary = Self::deserialize(input)?;
        if summary.inventory.is_empty() {
            let appearance = CharacterAppearance::from_bytes(summary.appearance_bytes)
                .ok_or_else(|| serde::de::Error::custom("invalid receipt appearance"))?;
            summary.inventory = initial_inventory(appearance.class, summary.equipment_bytes);
        }
        if summary.stats.level == 0 {
            summary.stats = ComputedStats::for_summary(&summary);
        }
        Ok(summary)
    }
}

impl From<&Character> for CharacterSummary {
    fn from(c: &Character) -> Self {
        let mut summary = Self {
            stats: ComputedStats::default(),
            allocated_stats: c.allocated_stats,
            inventory: c.inventory.clone(),
            milestones: c.milestones.clone(),
            char_id: c.id,
            realm_id: c.realm_id.clone(),
            name: c.name.clone(),
            appearance_bytes: c.appearance.to_bytes(),
            equipment_bytes: c.equipment_bytes,
            level: c.level,
            xp: c.xp,
            kamas: c.kamas,
            seals: c.seals,
            unlocked_charms: c.unlocked_charms.clone(),
            processed_txs: c.processed_txs.clone(),
        };
        summary.stats = ComputedStats::for_summary(&summary);
        summary
    }
}

// Missing gear in older files depends on the saved class. Four zeroes are
// an explicit choice to wear nothing and must survive an upgrade.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CharacterRecord {
    id: CharId,
    request_id: u64,
    #[serde(default = "default_realm_id")]
    realm_id: String,
    name: String,
    appearance: CharacterAppearance,
    #[serde(default)]
    equipment_bytes: Option<EquipmentLoadout>,
    /// Current level, starting at one.
    #[serde(default = "default_level")]
    pub level: u16,
    /// Progress towards the next level.
    #[serde(default)]
    pub xp: u32,
    /// Sunmarks earned.
    #[serde(default)]
    pub kamas: u64,
    /// Regional Vault Seals in continent order.
    #[serde(default)]
    pub seals: [u16; 3],
    /// Characteristic points and their permanent distribution.
    #[serde(default)]
    pub allocated_stats: AllocatedStats,
    /// Catalog IDs and positive quantities owned by this character.
    #[serde(default)]
    pub inventory: BTreeMap<String, u32>,
    /// Durable Chronicle progress counters.
    #[serde(default)]
    pub milestones: BTreeMap<String, u32>,
    #[serde(default)]
    pub unlocked_charms: Vec<String>,
    #[serde(default, deserialize_with = "recent_transactions")]
    pub processed_txs: Vec<String>,
    #[serde(default)]
    craft_receipts: BTreeMap<String, CharacterSummary>,
}

impl From<CharacterRecord> for Character {
    fn from(record: CharacterRecord) -> Self {
        let equipment = record
            .equipment_bytes
            .unwrap_or_else(|| default_equipment(record.appearance.class));
        Self {
            allocated_stats: record.allocated_stats,
            milestones: record.milestones,
            inventory: if record.inventory.is_empty() {
                initial_inventory(record.appearance.class, equipment.to_bytes())
            } else {
                record.inventory
            },
            id: record.id,
            request_id: record.request_id,
            realm_id: record.realm_id,
            name: record.name,
            appearance: record.appearance,
            equipment_bytes: equipment.to_bytes(),
            level: record.level.max(1),
            xp: record.xp,
            kamas: record.kamas,
            seals: record.seals,
            unlocked_charms: record.unlocked_charms,
            processed_txs: record.processed_txs,
            craft_receipts: record.craft_receipts,
        }
    }
}
