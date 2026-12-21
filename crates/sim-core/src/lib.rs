//! Pure deterministic Bevy ECS tactical and Free-World simulation (zero IO, zero render).
//!
//! Shared identically between headless authoritative `server-zone` and browser `client-web`
//! for 0ms local hover/LoS previews and byte-identical deterministic replay.

pub mod continent_map;
pub mod dawnbreak_map;
pub mod valdoria_map;
pub mod world;
pub mod world_time;
pub mod zone_registry;
pub use continent_map::*;
pub use valdoria_map::{
    CANOPY_PIVOT_MM, LANTERN_POSITIONS_MM, POND_CENTER, SHRINE_DOOR_POS, WATERFALL_POS,
    WAYSTONE_ARCH_POS,
};
pub use world::*;
pub use zone_registry::{ZoneDescriptor, ZoneRegistry, all_zones, zone_descriptor};

use bevy_ecs::prelude::*;
use kernel::{CellCoord, SpellId, Team, UnitId};
use serde::{Deserialize, Serialize};

mod board;
pub use board::TacticalBoard;

/// Static spell definition in the shared catalog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpellSpec {
    /// Spell identifier.
    pub id: SpellId,
    /// Action Point cost.
    pub ap_cost: u16,
    /// Maximum Manhattan cast range.
    pub range: u32,
    /// Base raw damage.
    pub damage: u32,
    /// Shield granted to caster on cast.
    pub self_shield: u32,
}

/// Returns the starter spell catalog for M0 proof-of-architecture.
pub fn starter_spells() -> [SpellSpec; 3] {
    [
        SpellSpec {
            id: SpellId(0),
            ap_cost: 2,
            range: 3,
            damage: 26,
            self_shield: 0,
        },
        SpellSpec {
            id: SpellId(1),
            ap_cost: 3,
            range: 5,
            damage: 34,
            self_shield: 0,
        },
        SpellSpec {
            id: SpellId(2),
            ap_cost: 2,
            range: 2,
            damage: 16,
            self_shield: 18,
        },
    ]
}

/// Combatant ECS component.
#[derive(Debug, Clone, Component, Serialize, Deserialize, PartialEq, Eq)]
pub struct CombatUnit {
    /// Stable unit ID.
    pub id: UnitId,
    /// Display name.
    pub name: String,
    /// Team affiliation.
    pub team: Team,
    /// Current grid cell.
    pub pos: CellCoord,
    /// Current hit points.
    pub hp: u32,
    /// Maximum hit points.
    pub max_hp: u32,
    /// Current damage-absorbing shield.
    pub shield: u32,
    /// Remaining Action Points this turn.
    pub ap: u16,
    /// Maximum Action Points per turn.
    pub max_ap: u16,
    /// Remaining Movement Points this turn.
    pub mp: u16,
    /// Maximum Movement Points per turn.
    pub max_mp: u16,
}

/// Authoritative match turn & revision clock.
#[derive(Debug, Clone, Resource, Serialize, Deserialize, PartialEq, Eq)]
pub struct MatchState {
    /// Current round counter (`1..`).
    pub round: u32,
    /// Monotonic state revision incremented on every accepted command.
    pub revision: u64,
    /// Ordered unit IDs participating in initiative order.
    pub turn_order: Vec<UnitId>,
    /// Index into `turn_order` for the active unit.
    pub active_index: usize,
    /// Winning team once combat concludes.
    pub winner: Option<Team>,
}

/// Deterministic player or AI tactical command.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CombatCommand {
    /// Move active unit to target grid cell (Manhattan distance <= MP).
    Move {
        /// Acting unit.
        actor: UnitId,
        /// Destination cell.
        to: CellCoord,
    },
    /// Cast a spell on a target cell.
    Cast {
        /// Acting unit.
        actor: UnitId,
        /// Spell identifier.
        spell: SpellId,
        /// Target cell.
        target: CellCoord,
    },
    /// End the active unit's turn and advance turn order.
    EndTurn {
        /// Acting unit.
        actor: UnitId,
    },
}

/// Reason a command was deterministically rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CommandError {
    /// Match has already ended.
    MatchFinished,
    /// Command actor is not the active turn owner.
    NotYourTurn,
    /// Target cell is outside the board or blocked by a pillar/unit.
    InvalidCell,
    /// Insufficient AP or MP.
    InsufficientResources,
    /// Target is outside spell range.
    OutOfRange,
    /// Line of Sight is obstructed by a cover pillar.
    BlockedLineOfSight,
    /// Unknown spell ID.
    UnknownSpell,
}

/// Snapshot of a full match state suitable for network replication and replay checks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MatchSnapshot {
    /// Static board layout.
    pub board: TacticalBoard,
    /// Match turn & revision metadata.
    pub state: MatchState,
    /// All combat units sorted by `UnitId`.
    pub units: Vec<CombatUnit>,
}

fn initial_state(turn_order: Vec<UnitId>) -> MatchState {
    MatchState {
        round: 1,
        revision: 0,
        turn_order,
        active_index: 0,
        winner: None,
    }
}

/// Creates a deterministic Bevy `World` pre-populated with a 1v2 starter combat encounter.
pub fn spawn_starter_world() -> World {
    let mut world = World::new();
    world.insert_resource(TacticalBoard::starter_arena());
    world.insert_resource(initial_state(vec![UnitId(1), UnitId(2), UnitId(3)]));
    world.spawn_batch([
        CombatUnit {
            id: UnitId(1),
            name: "Hero".into(),
            team: Team::Ally,
            pos: CellCoord::new(1, 3),
            hp: 140,
            max_hp: 140,
            shield: 10,
            ap: 6,
            max_ap: 6,
            mp: 3,
            max_mp: 3,
        },
        CombatUnit {
            id: UnitId(2),
            name: "Golem".into(),
            team: Team::Enemy,
            pos: CellCoord::new(5, 2),
            hp: 90,
            max_hp: 90,
            shield: 0,
            ap: 6,
            max_ap: 6,
            mp: 3,
            max_mp: 3,
        },
        CombatUnit {
            id: UnitId(3),
            name: "Scout".into(),
            team: Team::Enemy,
            pos: CellCoord::new(5, 4),
            hp: 75,
            max_hp: 75,
            shield: 0,
            ap: 6,
            max_ap: 6,
            mp: 3,
            max_mp: 3,
        },
    ]);
    world
}

/// Extracts a deterministic, sorted snapshot from a `World`.
pub fn snapshot_world(world: &mut World) -> MatchSnapshot {
    let mut query = world.query::<&CombatUnit>();
    assemble(world, query.iter(world))
}

fn assemble<'a>(world: &World, rows: impl Iterator<Item = &'a CombatUnit>) -> MatchSnapshot {
    let board = world.resource::<TacticalBoard>().clone();
    let state = world.resource::<MatchState>().clone();
    let mut units: Vec<_> = rows.cloned().collect();
    units.sort_by_key(|u| u.id);
    MatchSnapshot {
        board,
        state,
        units,
    }
}

mod starter;
pub use starter::{StarterMatch, apply_command, run_enemy_turns};

impl CombatCommand {
    /// The proposed actor, independent of validation and turn order.
    pub fn actor(self) -> UnitId {
        match self {
            Self::Move { actor, .. } | Self::Cast { actor, .. } | Self::EndTurn { actor } => actor,
        }
    }
}

#[cfg(test)]
mod tests {
    mod authority;
    use super::*;

    #[test]
    fn pillar_blocks_line_of_sight() {
        let board = TacticalBoard::starter_arena();
        assert!(!board.has_line_of_sight(CellCoord::new(1, 2), CellCoord::new(5, 2)));
        assert!(board.has_line_of_sight(CellCoord::new(1, 3), CellCoord::new(5, 3)));
    }

    #[test]
    fn deterministic_replay_matches_byte_for_byte() {
        let script = [
            CombatCommand::Move {
                actor: UnitId(1),
                to: CellCoord::new(3, 3),
            },
            CombatCommand::Cast {
                actor: UnitId(1),
                spell: SpellId(0),
                target: CellCoord::new(5, 2),
            },
            CombatCommand::EndTurn { actor: UnitId(1) },
        ];
        let mut w1 = spawn_starter_world();
        let mut w2 = spawn_starter_world();
        for cmd in script {
            assert_eq!(apply_command(&mut w1, cmd), Ok(()));
            assert_eq!(apply_command(&mut w2, cmd), Ok(()));
        }
        run_enemy_turns(&mut w1);
        run_enemy_turns(&mut w2);
        assert_eq!(snapshot_world(&mut w1), snapshot_world(&mut w2));
    }
}
