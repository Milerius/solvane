//! Characteristic point accounting and combat projections.

use crate::{CharacterSummary, CharmBonuses, StoreError, items::equipped};
use serde::{Deserialize, Serialize};

/// Additive combat modifiers, excluding the simulation's level and class bases.
pub type StatBonus = CharmBonuses;

/// A characteristic that can receive points.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StatKind {
    /// Maximum health.
    Vitality,
    /// Direct damage percentage.
    Power,
    /// Lock rating.
    Lock,
    /// Dodge rating.
    Dodge,
    /// Solar mastery.
    Solar,
    /// Tide mastery.
    Tide,
    /// Gale mastery.
    Gale,
    /// Root mastery.
    Root,
}

impl std::str::FromStr for StatKind {
    type Err = StoreError;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::deserialize(serde::de::value::StrDeserializer::<serde::de::value::Error>::new(value))
            .map_err(|_| StoreError::InvalidStatKind)
    }
}

/// Permanent point balances before applying characteristic multipliers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AllocatedStats {
    /// Available for allocation.
    pub unspent_points: u16,
    /// Five health per point.
    pub vitality: u16,
    /// One damage percentage point each.
    pub power: u16,
    /// Two Lock per point.
    pub lock: u16,
    /// Two Dodge per point.
    pub dodge: u16,
    /// Two Solar percentage points each.
    pub solar: u16,
    /// Two Tide percentage points each.
    pub tide: u16,
    /// Two Gale percentage points each.
    pub gale: u16,
    /// Two Root percentage points each.
    pub root: u16,
}

impl AllocatedStats {
    /// Spend a positive amount without publishing partial changes.
    pub fn allocate(&mut self, kind: StatKind, points: u16) -> Result<(), StoreError> {
        if points == 0 || points > self.unspent_points {
            return Err(StoreError::InsufficientStatPoints);
        }
        let stat = match kind {
            StatKind::Vitality => &mut self.vitality,
            StatKind::Power => &mut self.power,
            StatKind::Lock => &mut self.lock,
            StatKind::Dodge => &mut self.dodge,
            StatKind::Solar => &mut self.solar,
            StatKind::Tide => &mut self.tide,
            StatKind::Gale => &mut self.gale,
            StatKind::Root => &mut self.root,
        };
        *stat = stat.checked_add(points).ok_or(StoreError::RewardOverflow)?;
        self.unspent_points -= points;
        Ok(())
    }
}

/// Authoritative sheet totals and the additive subset accepted by combat.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComputedStats {
    /// Current level.
    pub level: u16,
    /// Maximum hit points including level growth.
    pub max_hp: u32,
    /// Action points.
    pub ap: u8,
    /// Movement points.
    pub mp: u8,
    /// Starting LP.
    pub lp: u8,
    /// Direct damage bonus.
    pub damage_pct: u16,
    /// Lock including the sheet baseline.
    pub lock: u16,
    /// Dodge including the sheet baseline.
    pub dodge: u16,
    /// Solar mastery.
    pub solar_pct: u16,
    /// Tide mastery.
    pub tide_pct: u16,
    /// Gale mastery.
    pub gale_pct: u16,
    /// Root mastery.
    pub root_pct: u16,
    /// Points still available.
    pub unspent_points: u16,
    /// Source points before scaling.
    pub allocated: AllocatedStats,
    /// Modifiers to pass alongside level on combat entry.
    pub combat_bonus: StatBonus,
}

impl ComputedStats {
    pub(crate) fn for_summary(hero: &CharacterSummary) -> Self {
        let a = hero.allocated_stats;
        let mut bonus = hero.stat_bonuses();
        let mut solar = a.solar.saturating_mul(2);
        let mut tide = a.tide.saturating_mul(2);
        let mut gale = a.gale.saturating_mul(2);
        let mut root = a.root.saturating_mul(2);
        bonus.max_hp += 5 * u32::from(a.vitality);
        bonus.damage_pct = bonus.damage_pct.saturating_add(a.power);
        bonus.lock = bonus.lock.saturating_add(a.lock.saturating_mul(2));
        bonus.dodge = bonus.dodge.saturating_add(a.dodge.saturating_mul(2));
        for gear in equipped(hero.equipment_bytes) {
            let g = gear.stats;
            bonus.max_hp += g.max_hp;
            bonus.damage_pct = bonus.damage_pct.saturating_add(g.damage_pct);
            bonus.lock = bonus.lock.saturating_add(g.lock);
            bonus.dodge = bonus.dodge.saturating_add(g.dodge);
            solar = solar.saturating_add(g.solar_pct);
            tide = tide.saturating_add(g.tide_pct);
            gale = gale.saturating_add(g.gale_pct);
            root = root.saturating_add(g.root_pct);
        }
        Self {
            level: hero.level,
            max_hp: 140 + 12 * u32::from(hero.level.saturating_sub(1)) + bonus.max_hp,
            ap: 6,
            mp: 3,
            lp: 6,
            damage_pct: bonus.damage_pct,
            lock: 30u16.saturating_add(bonus.lock),
            dodge: 25u16.saturating_add(bonus.dodge),
            solar_pct: solar,
            tide_pct: tide,
            gale_pct: gale,
            root_pct: root,
            unspent_points: a.unspent_points,
            allocated: a,
            combat_bonus: bonus,
        }
    }
}
