//! Server-owned inventory, socket mapping and regional victory drops.

use kernel::{ClassId, RegionId, dye_catalog::default_equipment};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub use crate::stats::{AllocatedStats, ComputedStats, StatBonus, StatKind};

/// The index in the four-byte equipment loadout.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
#[repr(u8)]
#[serde(rename_all = "snake_case")]
pub enum EquipSlot {
    /// Helm or hood.
    Head = 0,
    /// Main hand.
    Weapon = 1,
    /// Secondary hand.
    Offhand = 2,
    /// Back socket.
    Cloak = 3,
}

impl EquipSlot {
    /// All sockets in wire order.
    pub const ALL: [Self; 4] = [Self::Head, Self::Weapon, Self::Offhand, Self::Cloak];
}

/// Inventory category.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemKind {
    /// Wearable item.
    Gear,
    /// Stackable resource.
    Material,
}

/// Quality displayed in the inventory.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemRarity {
    /// Standard quality.
    Common,
    /// Improved quality.
    Uncommon,
    /// Rare quality.
    Rare,
    /// Exceptional quality.
    Epic,
}

/// Flat contributions. Percentages use whole percentage points.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct StatBlock {
    /// Extra health.
    pub max_hp: u32,
    /// Extra direct damage.
    pub damage_pct: u16,
    /// Extra Lock.
    pub lock: u16,
    /// Extra Dodge.
    pub dodge: u16,
    /// Solar mastery.
    pub solar_pct: u16,
    /// Tide mastery.
    pub tide_pct: u16,
    /// Gale mastery.
    pub gale_pct: u16,
    /// Root mastery.
    pub root_pct: u16,
}

/// One immutable entry in the gameplay catalog.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct ItemDef {
    /// Stable database key.
    pub id: &'static str,
    /// Display name.
    pub name: &'static str,
    /// Determines whether the item can be equipped.
    pub kind: ItemKind,
    /// Item quality.
    pub rarity: ItemRarity,
    /// Required socket for gear.
    pub slot: Option<EquipSlot>,
    /// Visual piece 1 through 3, or zero for materials.
    pub piece_index: u8,
    /// Contributions while worn.
    pub stats: StatBlock,
    /// Short description.
    pub desc: &'static str,
    /// Region that awards this item.
    pub drop_region: Option<&'static str>,
}

const EMPTY: StatBlock = StatBlock {
    max_hp: 0,
    damage_pct: 0,
    lock: 0,
    dodge: 0,
    solar_pct: 0,
    tide_pct: 0,
    gale_pct: 0,
    root_pct: 0,
};

const REGIONS: [&str; 3] = ["Valdoria", "Solmere", "Aethelwood"];

#[test]
fn all_catalog_references_reconstruct_the_same_wearable_or_regional_resource() {
    let mut names = std::collections::BTreeSet::new();
    for row in ITEM_CATALOG {
        assert!(names.insert(row.id));
        if let Some(slot) = row.slot {
            let runtime = gear(
                row.id,
                row.name,
                row.rarity,
                slot,
                row.piece_index,
                row.stats,
                row.desc,
            );
            assert_eq!(item_for_slot_piece(slot, row.piece_index), Some(&runtime));
            assert_eq!(row, runtime);
        } else {
            let region = match row.drop_region {
                Some("Valdoria") => RegionId::Valdoria,
                Some("Solmere") => RegionId::Solmere,
                Some("Aethelwood") => RegionId::Aethelwood,
                _ => panic!("missing drop region"),
            };
            assert_eq!(row, material(row.id, row.name, region, row.desc));
        }
    }
    for class in ClassId::PLAYABLE {
        let starters = starter_items_for_class(class);
        assert!(starters.iter().all(|id| names.contains(id)));
    }
}

const fn gear(
    id: &'static str,
    name: &'static str,
    rarity: ItemRarity,
    slot: EquipSlot,
    piece_index: u8,
    stats: StatBlock,
    desc: &'static str,
) -> ItemDef {
    ItemDef {
        id,
        name,
        kind: ItemKind::Gear,
        rarity,
        slot: Some(slot),
        piece_index,
        stats,
        desc,
        drop_region: Some(REGIONS[piece_index as usize - 1]),
    }
}

const fn material(
    id: &'static str,
    name: &'static str,
    region: RegionId,
    desc: &'static str,
) -> ItemDef {
    ItemDef {
        id,
        name,
        kind: ItemKind::Material,
        rarity: ItemRarity::Common,
        slot: None,
        piece_index: 0,
        stats: EMPTY,
        desc,
        drop_region: Some(REGIONS[region as usize]),
    }
}

use EquipSlot::{Cloak, Head, Offhand, Weapon};
use ItemRarity::{Common, Epic, Rare, Uncommon};

/// The twelve wearable models and three regional resources.
pub const ITEM_CATALOG: [ItemDef; 15] = [
    gear(
        "helm_sun_crest",
        "Sun-Crested Helm",
        Common,
        Head,
        1,
        StatBlock {
            max_hp: 15,
            lock: 4,
            ..EMPTY
        },
        "A bronze crest worn by the shrine guard.",
    ),
    gear(
        "helm_astral_crown",
        "Astral Crown",
        Rare,
        Head,
        2,
        StatBlock {
            max_hp: 10,
            tide_pct: 6,
            dodge: 4,
            ..EMPTY
        },
        "Pearls trace the stars above Solmere.",
    ),
    gear(
        "helm_ranger_hood",
        "Ranger Hood",
        Uncommon,
        Head,
        3,
        StatBlock {
            gale_pct: 8,
            dodge: 6,
            ..EMPTY
        },
        "A light hood for the canopy trails.",
    ),
    gear(
        "weapon_bell_hammer",
        "Bell-Hammer",
        Common,
        Weapon,
        1,
        StatBlock {
            solar_pct: 8,
            damage_pct: 4,
            lock: 4,
            ..EMPTY
        },
        "Its strikes ring like a shrine bell.",
    ),
    gear(
        "weapon_astral_staff",
        "Astral Staff",
        Rare,
        Weapon,
        2,
        StatBlock {
            tide_pct: 10,
            damage_pct: 5,
            ..EMPTY
        },
        "A conduit for the abbey tides.",
    ),
    gear(
        "weapon_crescent_blades",
        "Crescent Blades",
        Uncommon,
        Weapon,
        3,
        StatBlock {
            gale_pct: 10,
            damage_pct: 6,
            dodge: 3,
            ..EMPTY
        },
        "Twin edges that whistle in the wind.",
    ),
    gear(
        "offhand_aegis_tower",
        "Aegis Tower",
        Uncommon,
        Offhand,
        1,
        StatBlock {
            max_hp: 25,
            lock: 8,
            ..EMPTY
        },
        "A heavy shield built to hold a pass.",
    ),
    gear(
        "offhand_sun_buckler",
        "Sun-Bell Buckler",
        Rare,
        Offhand,
        2,
        StatBlock {
            max_hp: 15,
            solar_pct: 5,
            dodge: 4,
            ..EMPTY
        },
        "Polished brass catches the morning light.",
    ),
    gear(
        "offhand_spirit_orb",
        "Spirit Focus",
        Rare,
        Offhand,
        3,
        StatBlock {
            max_hp: 10,
            root_pct: 8,
            damage_pct: 4,
            ..EMPTY
        },
        "An orb of living amber.",
    ),
    gear(
        "cloak_warden_cape",
        "Warden Mantle",
        Common,
        Cloak,
        1,
        StatBlock {
            max_hp: 12,
            lock: 4,
            ..EMPTY
        },
        "A thick mantle for long watches.",
    ),
    gear(
        "cloak_guild_mantle",
        "Guild Mantle",
        Uncommon,
        Cloak,
        2,
        StatBlock {
            max_hp: 10,
            root_pct: 6,
            dodge: 4,
            ..EMPTY
        },
        "Guild colors woven into reed silk.",
    ),
    gear(
        "cloak_rune_pack",
        "Rune Pack",
        Epic,
        Cloak,
        3,
        StatBlock {
            max_hp: 15,
            damage_pct: 6,
            dodge: 5,
            ..EMPTY
        },
        "Runes lighten the burden of a full pack.",
    ),
    material(
        "mat_ley_herb",
        "Ley Herb",
        RegionId::Valdoria,
        "Picked along the shrine paths.",
    ),
    material(
        "mat_tide_pearl",
        "Tide Pearl",
        RegionId::Solmere,
        "Found in shallow abbey pools.",
    ),
    material(
        "mat_amber_shard",
        "Amber Shard",
        RegionId::Aethelwood,
        "Gathered from ancient trees.",
    ),
];

/// Resolve a persisted ID.
pub fn find_item(id: &str) -> Option<&'static ItemDef> {
    ITEM_CATALOG.iter().find(|item| item.id == id)
}

/// Resolve a socket selection. Empty and invalid selections have no item.
pub fn item_for_slot_piece(slot: EquipSlot, piece: u8) -> Option<&'static ItemDef> {
    ITEM_CATALOG
        .iter()
        .find(|item| item.slot == Some(slot) && item.piece_index == piece)
}

pub(crate) fn equipped(bytes: [u8; 4]) -> impl Iterator<Item = &'static ItemDef> {
    EquipSlot::ALL
        .into_iter()
        .zip(bytes)
        .filter_map(|(slot, piece)| item_for_slot_piece(slot, piece))
}

/// Class preset plus a spare common helm or cloak, distinct from the preset.
pub fn starter_items_for_class(class: ClassId) -> Vec<&'static str> {
    let mut ids: Vec<_> = equipped(default_equipment(class).to_bytes())
        .map(|item| item.id)
        .collect();
    if let Some(spare) = ITEM_CATALOG
        .iter()
        .find(|i| i.kind == ItemKind::Gear && i.rarity == Common && !ids.contains(&i.id))
    {
        ids.push(spare.id);
    }
    ids
}

pub(crate) fn initial_inventory(class: ClassId, bytes: [u8; 4]) -> BTreeMap<String, u32> {
    starter_items_for_class(class)
        .into_iter()
        .chain(equipped(bytes).map(|i| i.id))
        .map(|id| (id.to_owned(), 1))
        .collect()
}

/// Rotate through the region's gear deterministically, skipping owned pieces.
/// Unknown regions use the same starting region as the kernel.
pub fn deterministic_loot_drop(
    region_seal: u8,
    battles_seed: u64,
    owned_ids: &BTreeSet<String>,
) -> &'static str {
    let region = REGIONS[RegionId::from_u8(region_seal) as usize];
    let mut local = ITEM_CATALOG
        .iter()
        .filter(|i| i.drop_region == Some(region));
    let gear = local.clone().filter(|i| i.kind == ItemKind::Gear);
    let offset = usize::try_from(battles_seed % 4).unwrap_or_default();
    if let Some(item) = gear
        .cycle()
        .skip(offset)
        .take(4)
        .find(|i| !owned_ids.contains(i.id))
    {
        return item.id;
    }
    local
        .find(|i| i.kind == ItemKind::Material)
        .map_or("mat_ley_herb", |i| i.id)
}
