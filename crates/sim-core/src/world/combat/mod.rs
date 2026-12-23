//! Deterministic private encounters on the shared continent.

#[cfg(not(target_arch = "wasm32"))]
mod ai;
mod arena;
#[cfg(not(target_arch = "wasm32"))]
mod balance;
#[cfg(not(target_arch = "wasm32"))]
pub use balance::BattleRules;
#[cfg(not(target_arch = "wasm32"))]
mod companions;
mod templates;
pub use templates::{CellKind, Layout};
#[cfg(not(target_arch = "wasm32"))]
mod belfry;
#[cfg(not(target_arch = "wasm32"))]
mod descent;
#[cfg(not(target_arch = "wasm32"))]
pub use descent::*;
pub use kernel::dungeon::BELFRY_DUNGEON;
mod challenge;
mod ecology;
mod effects;
pub use challenge::{Challenge, ChallengeStatus};
pub use ecology::{Errand, errand};
pub use effects::{EffectOp, StateFlag};
pub use kernel::{
    Facing, GearId,
    gear::{GearError, SetBonus, SetView, equipped_sets},
};
mod admission;
mod encounters;
pub use encounters::*;
mod forecast;
#[cfg(not(target_arch = "wasm32"))]
mod generator;
mod leases;
mod patrol;
mod roaming;
pub use admission::*;
pub(crate) use roaming::Anchor;
pub use roaming::{MobSpec, PACK_SLOTS, ROAMING_MOBS, mainland_mob, public_mob};
mod packs;
mod resolution;
pub use packs::{Pack, PackMember};
mod sanctuary;
mod species;
pub use sanctuary::{CRYPT_REHEARSAL, SILENT_CRYPT, crypt_room, crypt_stripes, sanctuary_loot};
pub use species::{AiArchetype, MobKind};
mod spells;
mod ways;
pub use ways::*;
pub mod spine;
mod talents;
mod walking;
pub use talents::Book;
pub use walking::*;
mod turns;
mod units;

use crate::WorldPeerState;
#[cfg(test)]
use arena::CENTER;
use arena::{Arena, STEPS, distance, facing, offset};
pub use arena::{BattlePreview, TileMark, find_battle_path};
pub use forecast::{
    BattleView, HitPreview, Threat, preview_cast, preview_hit, sight_blocker, threat_rows,
};
use kernel::{CellCoord as Cell, CharId, ClassId, RegionId, Team, WorldPos};
pub use patrol::*;
use serde::{Deserialize, Serialize};
pub use spells::*;
pub use units::*;

mod actions;
pub use actions::*;

/// One encounter. Only validated transitions can alter its combat state.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ActiveBattle {
    #[cfg(not(target_arch = "wasm32"))]
    #[serde(default)]
    rules: BattleRules,
    #[cfg(not(target_arch = "wasm32"))]
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    invitations: Vec<CharId>,
    battle_id: kernel::MatchId,
    mob_id: u8,
    arena: Arena,
    placement_slots: [Cell; 6],
    red_slots: [Cell; 6],
    timeline: Vec<u8>,
    pack: Pack,
    placement_ms: u16,
    backstabs: u8,
    independent: bool,
    human_count: u8,
    abandon: u8,
    loot_track: bool,
    // Ground positions and travel progress in hero slot order, for reconnects.
    anchors: Vec<(WorldPos, u8)>,
    turn: u16,
    active_unit: u8,
    units: Vec<BattleUnitSnapshot>,
    events: Vec<CombatLogEvent>,
    retreated: bool,
    dungeon: DungeonState,
    #[serde(default)]
    walk: Option<Walk>,
    #[serde(default)]
    entry_hp: [u32; 4],
    challenge: challenge::Objective,
}

/// Mechanism state carried between accepted actions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DungeonState {
    /// One-based chamber or zero outside dungeons.
    pub room: u8,
    /// Story zero, Resonance one through three.
    pub tier: u8,
    /// Archon phase or zero.
    pub phase: u8,
    /// Lit bell in signed asset coordinates.
    pub pillar: Option<Cell>,
    /// Remaining vulnerable rounds.
    pub exposed: u8,
    /// Spent tonic bits by seat.
    pub drank: u8,
    /// Ready bits by seat.
    pub ready: u8,
    /// Frozen pulse rows, one bit per column.
    pub warning: [u16; 13],
    /// Power of the next pulse.
    pub power: u8,
    /// Current chamber attempt, persisted at Ready and incremented on wipes.
    #[cfg(not(target_arch = "wasm32"))]
    pub attempt: u32,
    /// Durable key allocated at first Ready.
    pub run: u64,
    /// Committed action counter.
    pub revision: u64,
    pattern: u8,
    managed: bool,
}

impl ActiveBattle {
    /// True if this seat landed a rear strike during this encounter.
    pub fn rear_strike(&self, id: CharId) -> bool {
        self.hero_index(id)
            .is_some_and(|i| self.backstabs & (1 << i) != 0)
    }
    /// Current dungeon progress and pending mechanism.
    pub fn dungeon(&self) -> DungeonState {
        self.dungeon
    }

    #[cfg(test)]
    fn new(
        player: &WorldPeerState,
        level: u16,
        spec: MobSpec,
        center: WorldPos,
    ) -> Result<Self, &'static str> {
        Self::from_pack(
            player,
            level,
            spec.id,
            center,
            Pack::profile(spec.id, spec.enemies[0], 0),
        )
    }

    fn from_pack(
        player: &WorldPeerState,
        level: u16,
        mob_id: u8,
        center: WorldPos,
        pack: Pack,
    ) -> Result<Self, &'static str> {
        let layout = Layout::new(pack.board_id, 0).ok_or("combat_unavailable")?;
        let origin = WorldPos {
            x_mm: center.x_mm - 6000,
            z_mm: center.z_mm - 6000,
            ..center
        };
        let mut b = Self {
            #[cfg(not(target_arch = "wasm32"))]
            rules: BattleRules::default(),
            #[cfg(not(target_arch = "wasm32"))]
            invitations: Vec::new(),
            battle_id: kernel::MatchId(0),
            mob_id,
            arena: Arena::instance(origin, player.space, layout),
            placement_slots: layout.blue,
            red_slots: layout.red,
            timeline: vec![],
            pack,
            placement_ms: 30000,
            backstabs: 0,
            independent: false,
            human_count: 1,
            abandon: 0,
            loot_track: false,
            anchors: vec![(player.pos, player.attuned_mask)],
            turn: 0,
            active_unit: 0,
            units: vec![BattleUnitSnapshot::hero(0, player, layout.blue[0], level)],
            events: vec![],
            retreated: false,
            dungeon: DungeonState::default(),
            walk: None,
            entry_hp: [0; 4],
            challenge: challenge::Objective::new(1),
        };
        b.deploy_pack(pack, layout);
        Ok(b)
    }

    fn ring(player: &WorldPeerState, level: u16) -> Result<Self, &'static str> {
        Self::from_pack(
            player,
            level,
            HOLLOW_ECHO.id,
            HOLLOW_ECHO.pos,
            HOLLOW_ECHO.pack,
        )
    }

    fn join(&mut self, player: &WorldPeerState, level: u16) -> Result<(), &'static str> {
        if self.phase() != BattlePhase::Placement
            || self.placement_ms == 0
            || self.anchors.len() >= 4
            || self.dungeon.run != 0
        {
            return Err("combat_unavailable");
        }
        let pos = self
            .placement_slots
            .into_iter()
            .find(|&p| self.units.iter().all(|u| u.pos != p))
            .ok_or("combat_unavailable")?;
        for enemy in self.units.iter_mut().filter(|u| u.team == Team::Enemy) {
            enemy.id += 1;
        }
        let seat = self.anchors.len();
        self.anchors.push((player.pos, player.attuned_mask));
        let mut hero =
            BattleUnitSnapshot::hero(u8::try_from(seat).unwrap_or_default(), player, pos, level);
        hero.actor_id = (0..4)
            .find(|&n| self.units.iter().all(|u| u.actor_id != n))
            .ok_or("combat_unavailable")?;
        self.units.insert(seat, hero);
        self.human_count = self.human_count.saturating_add(1);
        self.pack.revision = self.pack.revision.wrapping_add(1);
        self.reset_consent();
        self.face_teams();
        self.events.clear();
        Ok(())
    }

    fn reset_consent(&mut self) {
        self.dungeon.ready = self
            .units
            .iter()
            .take(self.anchors.len())
            .filter(|u| u.owner.is_none())
            .fold(0, |mask, u| mask | (1 << u.id));
    }

    fn hero_index(&self, id: CharId) -> Option<usize> {
        self.units.iter().position(|u| u.owner == Some(id))
    }

    /// True for the materials track, false for the default XP track.
    pub fn loot_track(&self) -> bool {
        self.loot_track
    }

    /// Human seats in admission order, including defeated allies.
    pub fn participants(&self) -> impl Iterator<Item = CharId> + '_ {
        self.units.iter().filter_map(|u| u.owner)
    }

    /// Only a live encounter at round zero permits joining and deployment.
    pub fn phase(&self) -> BattlePhase {
        if self.status() != BattleStatus::Active {
            BattlePhase::Finished
        } else if self.turn == 0 {
            BattlePhase::Placement
        } else {
            BattlePhase::Active
        }
    }

    /// Legal starting tiles, including the default deployment.
    pub fn placement_slots(&self) -> [Cell; 6] {
        self.placement_slots
    }

    /// Acting slot. Enemies resolve synchronously within an end-turn action.
    pub fn active_unit(&self) -> u8 {
        self.active_unit
    }

    /// Unique within the room for the entire reservation, including reconnects.
    pub fn battle_id(&self) -> kernel::MatchId {
        self.battle_id
    }

    /// Group index for the world marker.
    pub fn mob_id(&self) -> u8 {
        self.mob_id
    }

    /// World position of tile (0, 0). Adjacent tiles are 1000 mm apart.
    pub fn origin(&self) -> WorldPos {
        self.arena.origin
    }

    /// Bit x in row z indicates walkable terrain.
    pub fn walkable_mask(&self) -> [u16; 13] {
        self.arena.mask
    }

    /// One-based round number, zero in placement.
    pub fn turn(&self) -> u16 {
        self.turn
    }

    /// Stable unit order, including defeated units.
    pub fn units(&self) -> &[BattleUnitSnapshot] {
        &self.units
    }

    /// Events for the latest accepted action.
    pub fn events(&self) -> &[CombatLogEvent] {
        &self.events
    }

    /// Each successive region raises the reward by ten.
    pub fn status(&self) -> BattleStatus {
        if self.retreated {
            BattleStatus::Retreat
        } else if self.walk.is_some() {
            BattleStatus::Active
        } else if !self.has_living(Team::Ally) {
            BattleStatus::Defeat
        } else if !self.has_living(Team::Enemy) {
            if self.mob_id == BELFRY_DUNGEON || self.dungeon.tier > 0 {
                return BattleStatus::Victory(BattleLoot {
                    xp_gained: 0,
                    kamas_gained: 0,
                    region_seal: RegionId::Valdoria,
                });
            }
            if let Some(loot) = sanctuary_loot(self.mob_id) {
                return BattleStatus::Victory(loot);
            }
            let mut loot = mainland_mob(self.mob_id).unwrap_or(&ROAMING_MOBS[0]).loot();
            let extra = u32::from(self.human_count.saturating_sub(1));
            let challenge = u32::from(self.challenge_status() == ChallengeStatus::Completed);
            loot.xp_gained = loot.xp_gained
                * (100 + 5 * (u32::from(self.pack.stars) + extra) + 25 * challenge)
                / 100;
            BattleStatus::Victory(loot)
        } else {
            BattleStatus::Active
        }
    }

    fn has_living(&self, team: Team) -> bool {
        self.units
            .iter()
            .any(|u| u.team == team && u.hp > 0 && (team == Team::Enemy || u.owner.is_some()))
    }

    /// Locally advance the current hero. Network requests must use `after_for`.
    pub fn after(&self, action: BattleAction) -> Result<Self, &'static str> {
        let owner = self.units[usize::from(self.active_unit)]
            .owner
            .ok_or("not_your_turn")?;
        self.after_for(owner, action)
    }

    /// Stage an action from an authenticated participant before any reward is saved.
    pub fn after_for(&self, id: CharId, action: BattleAction) -> Result<Self, &'static str> {
        let index = self.hero_index(id).ok_or("not_your_turn")?;
        let phase = self.phase();
        if phase == BattlePhase::Finished || self.walk.is_some() {
            return Err("not_your_turn");
        }
        if self.units.len() > 8 {
            return Err("combat_unavailable");
        }
        let mut next = self.clone();
        next.events.clear();
        match action {
            BattleAction::CombatRetreat => next.withdraw(index)?,
            BattleAction::CombatUnready if phase == BattlePhase::Placement => {
                next.dungeon.ready &= !(1 << index);
            }
            BattleAction::CombatPlace(to)
                if phase == BattlePhase::Placement && self.dungeon.ready & (1 << index) == 0 =>
            {
                if !self.placement_slots.contains(&to) {
                    return Err("invalid_cell");
                }
                if let Some(held) = self.units.iter().position(|u| u.pos == to) {
                    // Only an unowned companion yields its pad. Humans consent
                    // by moving themselves (ADR-0026).
                    if held >= self.anchors.len() || self.units[held].owner.is_some() {
                        return Err("invalid_cell");
                    }
                    next.units[held].pos = self.units[index].pos;
                }
                next.units[index].pos = to;
                next.face_teams();
            }
            BattleAction::CombatReady if phase == BattlePhase::Placement => {
                if self.dungeon.ready & (1 << index) != 0 {
                    return Err("not_your_turn");
                }
                next.dungeon.ready |= 1 << index;
                if (self.independent || self.dungeon.managed)
                    && next.dungeon.ready.count_ones()
                        < u32::try_from(self.anchors.len()).unwrap_or_default()
                {
                    return Ok(next);
                }
                next.begin_rounds();
            }
            _ if phase != BattlePhase::Active || index != usize::from(self.active_unit) => {
                return Err("not_your_turn");
            }
            BattleAction::FaceDirection(direction) => next.units[index].facing = direction,
            BattleAction::CombatMove(to) => next.move_hero(index, to)?,
            BattleAction::CombatCast { spell_slot, target } => {
                next.cast(index, spell_slot, target)?;
                if next
                    .events
                    .iter()
                    .any(|e| matches!(e, CombatLogEvent::Damaged { backstab: true, .. }))
                {
                    next.backstabs |= 1 << index;
                }
            }
            #[cfg(not(target_arch = "wasm32"))]
            BattleAction::UseTonic(code) => next.drink(index, code)?,
            #[cfg(not(target_arch = "wasm32"))]
            BattleAction::CombatEndTurn => next.end_turn(index),
            // Browser previews never resolve a server monster turn.
            #[cfg(target_arch = "wasm32")]
            BattleAction::CombatEndTurn => return Err("not_your_turn"),
            BattleAction::CombatUnready
            | BattleAction::CombatReady
            | BattleAction::CombatPlace(_) => {
                return Err("not_your_turn");
            }
        }
        if next.events.len() > 256 {
            return Err("combat_unavailable");
        }
        if action == BattleAction::CombatRetreat && !next.retreated {
            return Ok(next);
        }
        next.track_challenge(self, action, index);
        next.advance_crypt();
        #[cfg(not(target_arch = "wasm32"))]
        next.advance_belfry(self, action, index);
        Ok(next)
    }
}

#[cfg(test)]
mod tests;
