//! Set membership uses equipped item IDs. Inventory quantities never count.
use auth::{Character, CharacterSummary, EquipSlot, item_for_slot_piece};
use serde::Serialize;

pub use kernel::gear::SetBonus;
use kernel::{
    GearId,
    gear::{SetView, THRESHOLDS},
};
/// Three distinct sockets with two independent thresholds.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct EquipmentSet {
    /// Stable catalog identifier.
    pub id: &'static str,
    /// Display name.
    pub name: &'static str,
    /// Existing regional gear models, also available at workshops.
    pub pieces: [&'static str; 3],
    /// Grant when at least two pieces are equipped.
    pub two_piece: SetBonus,
    /// Additional grant for all three pieces.
    pub three_piece: SetBonus,
}

/// Set order is stable across catalog and character responses.
pub const EQUIPMENT_SETS: [EquipmentSet; 4] = [
    EquipmentSet {
        id: "dawnbreak_initiate",
        name: "Dawnbreak Initiate",
        pieces: [
            "helm_sun_crest",
            "weapon_crescent_blades",
            "cloak_warden_cape",
        ],
        two_piece: THRESHOLDS[0][0],
        three_piece: THRESHOLDS[0][1],
    },
    EquipmentSet {
        id: "sun_dew_artisan",
        name: "Sun-Dew Artisan",
        pieces: [
            "helm_astral_crown",
            "offhand_spirit_orb",
            "cloak_guild_mantle",
        ],
        two_piece: THRESHOLDS[1][0],
        three_piece: THRESHOLDS[1][1],
    },
    EquipmentSet {
        id: "valdoria_vanguard",
        name: "Valdoria Vanguard",
        pieces: [
            "helm_ranger_hood",
            "weapon_bell_hammer",
            "offhand_sun_buckler",
        ],
        two_piece: THRESHOLDS[2][0],
        three_piece: THRESHOLDS[2][1],
    },
    EquipmentSet {
        id: "bell_archon_relic",
        name: "Bell-Archon Relic",
        pieces: [
            "weapon_astral_staff",
            "offhand_aegis_tower",
            "cloak_rune_pack",
        ],
        two_piece: THRESHOLDS[3][0],
        three_piece: THRESHOLDS[3][1],
    },
];

fn projection(bytes: [u8; 4]) -> SetView {
    // At this boundary all nonempty sockets have already passed ownership
    // and slot validation. Piece indices repeat between different sockets.
    let ids = EquipSlot::ALL.map(|slot| {
        let item = item_for_slot_piece(slot, bytes[slot as usize])?;
        let i = crate::WORKSHOP_RECIPES
            .iter()
            .position(|r| r.output == item.id)?;
        Some(GearId(u8::try_from(i + 1).ok()?))
    });
    kernel::gear::equipped_sets(ids).unwrap_or_default()
}

/// Nonempty sets in catalog order, including incomplete ones.
pub fn equipped_sets(bytes: [u8; 4]) -> impl Iterator<Item = (&'static EquipmentSet, u8)> {
    EQUIPMENT_SETS
        .iter()
        .zip(projection(bytes).pieces)
        .filter(|(_, count)| *count > 0)
}

/// Project a freshly loaded roster character exactly once, including set thresholds.
pub fn character_summary(hero: &Character) -> CharacterSummary {
    with_sets(CharacterSummary::from(hero))
}

// Legacy charm receipts are stored as raw auth summaries. Project those on read too.
pub(super) fn with_sets(mut sheet: CharacterSummary) -> CharacterSummary {
    let s = &mut sheet.stats;
    let b = projection(sheet.equipment_bytes).bonus;
    s.max_hp += b.max_hp;
    s.combat_bonus.max_hp += b.max_hp;
    s.ap += b.ap;
    s.mp += b.mp;
    let (lock, dodge) = kernel::ClassId(sheet.appearance_bytes[0]).tackle_stats();
    s.combat_bonus.lock = s.combat_bonus.lock.saturating_add(b.lock);
    s.combat_bonus.dodge = s.combat_bonus.dodge.saturating_add(b.dodge);
    s.lock = lock.saturating_add(s.combat_bonus.lock);
    s.dodge = dodge.saturating_add(s.combat_bonus.dodge);
    for mastery in [
        &mut s.solar_pct,
        &mut s.tide_pct,
        &mut s.gale_pct,
        &mut s.root_pct,
    ] {
        *mastery = mastery.saturating_add(b.mastery);
    }
    sheet
}
