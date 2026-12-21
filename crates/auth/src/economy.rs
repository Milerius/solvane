//! Tally Altar prices and permanent bonuses shared by the store and HTTP catalog.

use crate::CharacterSummary;
use kernel::RegionId;
use serde::{Deserialize, Serialize};

/// Flat bonuses, with damage expressed in whole percentage points.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CharmBonuses {
    /// Extra maximum hit points.
    pub max_hp: u32,
    /// Additional damage in percent.
    pub damage_pct: u16,
    /// Extra Lock when engaging a foe.
    pub lock: u16,
    /// Extra Dodge when leaving a foe.
    pub dodge: u16,
}

/// One permanent unlock. The altar takes seals only from its own region.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct CraftRecipe {
    /// Stable identifier stored on the character.
    pub id: &'static str,
    /// Translation key for the reward.
    pub name_key: &'static str,
    /// Altar location and seal denomination.
    pub region: RegionId,
    /// Number of regional Vault Seals.
    pub seal_cost: u16,
    /// Price in Sunmarks.
    pub kamas_cost: u64,
    /// Permanent bonuses added once on unlock.
    pub stat_bonuses: CharmBonuses,
}

const BASE: CharmBonuses = CharmBonuses {
    max_hp: 0,
    damage_pct: 0,
    lock: 0,
    dodge: 0,
};

/// Server-authoritative catalog in display order.
pub const CRAFT_RECIPES: [CraftRecipe; 6] = [
    CraftRecipe {
        id: "sun_charm",
        name_key: "recipe_sun_charm",
        region: RegionId::Valdoria,
        seal_cost: 1,
        kamas_cost: 20,
        stat_bonuses: CharmBonuses {
            max_hp: 20,
            damage_pct: 5,
            ..BASE
        },
    },
    CraftRecipe {
        id: "tide_charm",
        name_key: "recipe_tide_charm",
        region: RegionId::Solmere,
        seal_cost: 1,
        kamas_cost: 25,
        stat_bonuses: CharmBonuses {
            dodge: 15,
            max_hp: 10,
            ..BASE
        },
    },
    CraftRecipe {
        id: "amber_charm",
        name_key: "recipe_amber_charm",
        region: RegionId::Aethelwood,
        seal_cost: 1,
        kamas_cost: 25,
        stat_bonuses: CharmBonuses {
            lock: 15,
            max_hp: 10,
            ..BASE
        },
    },
    CraftRecipe {
        id: "bell_crest_upgrade",
        name_key: "recipe_bell_crest",
        region: RegionId::Valdoria,
        seal_cost: 2,
        kamas_cost: 40,
        stat_bonuses: CharmBonuses {
            damage_pct: 12,
            max_hp: 15,
            ..BASE
        },
    },
    CraftRecipe {
        id: "astral_lens_upgrade",
        name_key: "recipe_astral_lens",
        region: RegionId::Solmere,
        seal_cost: 2,
        kamas_cost: 40,
        stat_bonuses: CharmBonuses {
            dodge: 20,
            damage_pct: 8,
            ..BASE
        },
    },
    CraftRecipe {
        id: "thorn_crown_upgrade",
        name_key: "recipe_thorn_crown",
        region: RegionId::Aethelwood,
        seal_cost: 2,
        kamas_cost: 40,
        stat_bonuses: CharmBonuses {
            lock: 20,
            max_hp: 25,
            ..BASE
        },
    },
];

impl CharacterSummary {
    /// Sum each catalog reward at most once, even for repeated or unknown saved IDs.
    #[must_use]
    pub fn stat_bonuses(&self) -> CharmBonuses {
        let mut total = CharmBonuses::default();
        // The story charm is awarded by Q0.4 outside the regional recipe catalog.
        if self.unlocked_charms.iter().any(|id| id == "initiate_charm") {
            total.max_hp = 5;
        }
        for recipe in CRAFT_RECIPES {
            if self.unlocked_charms.iter().any(|id| id == recipe.id) {
                total.max_hp += recipe.stat_bonuses.max_hp;
                total.damage_pct += recipe.stat_bonuses.damage_pct;
                total.lock += recipe.stat_bonuses.lock;
                total.dodge += recipe.stat_bonuses.dodge;
            }
        }
        total
    }
}
