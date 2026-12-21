//! Combatant state shared by combat resolution, forecasts and the wire.
use super::{Cell, CharId, ClassId, MobKind, Team, WorldPeerState, facing};
use serde::{Deserialize, Serialize};

/// Remaining turns. Reapplication refreshes a duration without stacking it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnitStatus {
    /// Independent state bits, indexed by `StateFlag`.
    pub flags: u8,
    /// Solar damage at turn start.
    pub burning: u8,
    /// Root damage at turn start.
    pub poisoned: u8,
    /// Reduced movement at turn start.
    pub rooted: u8,
}

/// Status codes carried by combat log ticks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum StatusKind {
    /// Solar damage.
    Burning = 0,
    /// Root damage.
    Poisoned = 1,
    /// Lost movement points.
    Rooted = 2,
}

/// Saved level and permanent modifiers, sampled once on entry by the room.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct HeroStats {
    /// Extra priority.
    pub initiative: u16,
    /// Character level before any rewards in this encounter.
    pub level: u16,
    /// Deck and equipment riders.
    #[serde(default)]
    pub book: super::Book,
    /// Flat health bonus.
    pub max_hp: u32,
    /// Direct spell damage bonus in percentage points.
    pub damage_pct: u16,
    /// Extra AP and MP from equipment.
    pub points: [u8; 2],
    /// Permanent mastery by affinity.
    pub mastery: [u16; 4],
    /// Additional lock.
    pub lock: u16,
    /// Additional dodge.
    pub dodge: u16,
}

impl From<u16> for HeroStats {
    fn from(level: u16) -> Self {
        Self {
            level,
            ..Self::default()
        }
    }
}

/// Combatant slots follow the turn order and remain stable during combat.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BattleUnitSnapshot {
    /// Stable index, also used in events.
    pub id: u8,
    /// Stable identity across placement roster changes. Red starts at four.
    pub actor_id: u8,
    /// Frozen combat level.
    pub level: u16,
    /// Deck and equipment riders.
    #[serde(default)]
    pub book: super::Book,
    /// Turn priority.
    pub initiative: u16,
    /// Named champion, zero for ordinary units.
    pub archmonster: u8,
    /// Side used for targeting and movement control.
    pub team: Team,
    /// Character controlling an ally.
    pub owner: Option<CharId>,
    /// Spell kit for a player-controlled hero.
    pub class: Option<ClassId>,
    /// True for the original patrol leader, independent of ally count.
    pub leader: bool,
    /// Strength of this unit's zone of control.
    pub lock: u16,
    /// Ability to escape adjacent enemies.
    pub dodge: u16,
    /// Permanent direct spell damage bonus in percentage points.
    pub damage_pct: u16,
    /// Extra AP and MP on refill.
    pub points: [u8; 2],
    /// Solar, Tide, Gale and Root mastery.
    pub mastery: [u16; 4],
    /// Start-of-turn effects.
    pub status: UnitStatus,
    /// None for heroes.
    pub kind: Option<MobKind>,
    /// Local column and row.
    pub pos: Cell,
    /// Clockwise from north.
    pub facing: super::Facing,
    /// Current health.
    pub hp: u32,
    /// Health cap.
    pub max_hp: u32,
    /// Guard absorbed before HP.
    pub shield: u32,
    /// Action points remaining.
    pub ap: u8,
    /// Movement points remaining.
    pub mp: u8,
    /// Ley points remaining.
    pub lp: u8,
    /// Ley point capacity.
    pub max_lp: u8,
}

impl BattleUnitSnapshot {
    /// Base strike power before facing and target resistance.
    pub fn spell_damage(&self, spell: super::ClassSpell) -> u32 {
        sim_math::scale_damage_permille(
            spell.damage.into(),
            1000_u16.saturating_add(
                self.damage_pct
                    .saturating_add(self.mastery[spell.element as usize])
                    .saturating_mul(10),
            ),
        )
    }

    /// Resolve the three archetypes and the two roles in a hound pack.
    pub fn mob_name_key(&self, mob_id: u8) -> Option<&'static str> {
        Some(self.kind?.name_key(mob_id, self.leader))
    }

    pub(super) fn hero(id: u8, player: &WorldPeerState, pos: Cell, level: u16) -> Self {
        let (lock, dodge) = player.class.tackle_stats();
        let hp = 140 + 12 * u32::from(level.saturating_sub(1));
        Self {
            id,
            team: Team::Ally,
            book: super::Book::default(),
            actor_id: id,
            level,
            initiative: 55_u16.saturating_add(level / 5),
            archmonster: 0,
            owner: Some(player.char_id),
            class: Some(player.class),
            kind: None,
            leader: false,
            pos,
            facing: facing(pos, Cell::new(6, 6)),
            hp,
            max_hp: hp,
            shield: 0,
            ap: 6,
            mp: 3,
            lp: 6,
            max_lp: 6,
            lock,
            dodge,
            damage_pct: 0,
            points: [0; 2],
            mastery: [0; 4],
            status: UnitStatus::default(),
        }
    }

    pub(super) fn monster(id: u8, pos: Cell, target: Cell, kind: MobKind, leader: bool) -> Self {
        let (hp, lock, dodge) = kind.stats(leader);
        let (ap, mp) = kind.points();
        Self {
            id,
            team: Team::Enemy,
            book: super::Book::default(),
            actor_id: 4,
            level: 1,
            initiative: kind.initiative(1),
            archmonster: 0,
            owner: None,
            class: None,
            kind: Some(kind),
            leader,
            pos,
            facing: facing(pos, target),
            hp,
            max_hp: hp,
            shield: 0,
            ap,
            mp,
            lp: 0,
            max_lp: 0,
            lock,
            dodge,
            damage_pct: 0,
            points: [0; 2],
            mastery: [0; 4],
            status: UnitStatus::default(),
        }
    }
}

impl BattleUnitSnapshot {
    pub(super) fn apply_stats(&mut self, stats: HeroStats) {
        self.max_hp = self.max_hp.saturating_add(stats.max_hp);
        self.hp = self.max_hp;
        self.lock = self.lock.saturating_add(stats.lock);
        self.dodge = self.dodge.saturating_add(stats.dodge);
        self.book = stats.book;
        if let Some(c) = self.class
            && self.book.slots != [0; 10]
        {
            let saved = kernel::deck::Deck {
                slots: self.book.slots,
                passive_id: 0,
            };
            if !saved.valid(c, self.level) {
                self.book.slots = kernel::deck::Deck::BLANK.fill(c, self.level).slots;
            }
            self.initiative = c.initiative().saturating_add(stats.initiative);
        }
        self.damage_pct = stats.damage_pct.min(50);
        self.points = stats.points;
        self.mastery = stats.mastery.map(|v| v.min(150));
        self.ap = self.ap.saturating_add(stats.points[0]);
        self.mp = self.mp.saturating_add(stats.points[1]);
    }
}
