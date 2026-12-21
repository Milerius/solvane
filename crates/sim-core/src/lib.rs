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
use sim_math::{apply_damage, manhattan_distance, spend_points};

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

/// Creates a deterministic Bevy `World` pre-populated with a 1v2 starter combat encounter.
pub fn spawn_starter_world() -> World {
    let mut world = World::new();
    world.insert_resource(TacticalBoard::starter_arena());
    world.insert_resource(MatchState {
        round: 1,
        revision: 0,
        turn_order: vec![UnitId(1), UnitId(2), UnitId(3)],
        active_index: 0,
        winner: None,
    });
    world.spawn(CombatUnit {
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
    });
    world.spawn(CombatUnit {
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
    });
    world.spawn(CombatUnit {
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
    });
    world
}

/// Extracts a deterministic, sorted snapshot from a `World`.
pub fn snapshot_world(world: &mut World) -> MatchSnapshot {
    let board = world.resource::<TacticalBoard>().clone();
    let state = world.resource::<MatchState>().clone();
    let mut query = world.query::<&CombatUnit>();
    let mut units: Vec<CombatUnit> = query.iter(world).cloned().collect();
    units.sort_by_key(|u| u.id);
    MatchSnapshot {
        board,
        state,
        units,
    }
}

/// Applies one deterministic command to the Bevy `World`.
pub fn apply_command(world: &mut World, cmd: CombatCommand) -> Result<(), CommandError> {
    let active_unit = {
        let state = world.resource::<MatchState>();
        if state.winner.is_some() {
            return Err(CommandError::MatchFinished);
        }
        state
            .turn_order
            .get(state.active_index)
            .copied()
            .ok_or(CommandError::NotYourTurn)?
    };

    let actor = match cmd {
        CombatCommand::Move { actor, .. }
        | CombatCommand::Cast { actor, .. }
        | CombatCommand::EndTurn { actor } => actor,
    };
    if actor != active_unit {
        return Err(CommandError::NotYourTurn);
    }

    match cmd {
        CombatCommand::Move { actor, to } => apply_move(world, actor, to)?,
        CombatCommand::Cast {
            actor,
            spell,
            target,
        } => apply_cast(world, actor, spell, target)?,
        CombatCommand::EndTurn { .. } => advance_turn(world),
    }

    update_winner(world);
    world.resource_mut::<MatchState>().revision += 1;
    Ok(())
}

fn apply_move(world: &mut World, actor: UnitId, to: CellCoord) -> Result<(), CommandError> {
    let board = world.resource::<TacticalBoard>().clone();
    if !board.in_bounds(to) || board.is_pillar(to) {
        return Err(CommandError::InvalidCell);
    }
    let mut query = world.query::<&mut CombatUnit>();
    let occupied = query.iter(world).any(|u| u.hp > 0 && u.pos == to);
    if occupied {
        return Err(CommandError::InvalidCell);
    }
    for mut unit in query.iter_mut(world) {
        if unit.id == actor && unit.hp > 0 {
            let dist = manhattan_distance(unit.pos.x, unit.pos.y, to.x, to.y);
            let cost = u16::try_from(dist).map_err(|_| CommandError::InsufficientResources)?;
            let next_mp = spend_points(unit.mp, cost).ok_or(CommandError::InsufficientResources)?;
            unit.pos = to;
            unit.mp = next_mp;
            return Ok(());
        }
    }
    Err(CommandError::NotYourTurn)
}

fn apply_cast(
    world: &mut World,
    actor: UnitId,
    spell_id: SpellId,
    target: CellCoord,
) -> Result<(), CommandError> {
    let spec = starter_spells()
        .into_iter()
        .find(|s| s.id == spell_id)
        .ok_or(CommandError::UnknownSpell)?;
    let board = world.resource::<TacticalBoard>().clone();
    if !board.in_bounds(target) || board.is_pillar(target) {
        return Err(CommandError::InvalidCell);
    }

    let (caster_pos, caster_ap) = {
        let mut q = world.query::<&CombatUnit>();
        q.iter(world)
            .find(|u| u.id == actor && u.hp > 0)
            .map(|u| (u.pos, u.ap))
            .ok_or(CommandError::NotYourTurn)?
    };
    let next_ap =
        spend_points(caster_ap, spec.ap_cost).ok_or(CommandError::InsufficientResources)?;
    let dist = manhattan_distance(caster_pos.x, caster_pos.y, target.x, target.y);
    if dist == 0 || dist > spec.range {
        return Err(CommandError::OutOfRange);
    }
    if !board.has_line_of_sight(caster_pos, target) {
        return Err(CommandError::BlockedLineOfSight);
    }

    let mut q = world.query::<&mut CombatUnit>();
    for mut u in q.iter_mut(world) {
        if u.id == actor {
            u.ap = next_ap;
            u.shield = u.shield.saturating_add(spec.self_shield);
        } else if u.hp > 0 && u.pos == target {
            let outcome = apply_damage(u.hp, u.shield, spec.damage);
            u.hp = outcome.hp_after;
            u.shield = outcome.shield_after;
        }
    }
    Ok(())
}

fn advance_turn(world: &mut World) {
    let alive_ids: Vec<UnitId> = {
        let mut q = world.query::<&CombatUnit>();
        q.iter(world).filter(|u| u.hp > 0).map(|u| u.id).collect()
    };
    let (next_unit, wrapped) = {
        let mut state = world.resource_mut::<MatchState>();
        let len = state.turn_order.len();
        let mut wrapped = false;
        let mut idx = state.active_index;
        for _ in 0..len {
            idx = (idx + 1) % len;
            if idx == 0 {
                wrapped = true;
            }
            if let Some(uid) = state.turn_order.get(idx)
                && alive_ids.contains(uid)
            {
                state.active_index = idx;
                if wrapped {
                    state.round += 1;
                }
                break;
            }
        }
        (state.turn_order.get(state.active_index).copied(), wrapped)
    };
    let _ = wrapped;
    if let Some(uid) = next_unit {
        let mut q = world.query::<&mut CombatUnit>();
        for mut u in q.iter_mut(world) {
            if u.id == uid {
                u.ap = u.max_ap;
                u.mp = u.max_mp;
            }
        }
    }
}

fn update_winner(world: &mut World) {
    let (ally_alive, enemy_alive) = {
        let mut q = world.query::<&CombatUnit>();
        let mut a = false;
        let mut e = false;
        for u in q.iter(world) {
            if u.hp > 0 {
                match u.team {
                    Team::Ally => a = true,
                    Team::Enemy => e = true,
                }
            }
        }
        (a, e)
    };
    let mut state = world.resource_mut::<MatchState>();
    if !enemy_alive {
        state.winner = Some(Team::Ally);
    } else if !ally_alive {
        state.winner = Some(Team::Enemy);
    }
}

/// Runs deterministic enemy AI turns until an Ally unit is active or combat ends.
pub fn run_enemy_turns(world: &mut World) {
    for _ in 0..16 {
        let snap = snapshot_world(world);
        if snap.state.winner.is_some() {
            return;
        }
        let Some(active_id) = snap.state.turn_order.get(snap.state.active_index).copied() else {
            return;
        };
        let Some(actor) = snap.units.iter().find(|u| u.id == active_id && u.hp > 0) else {
            return;
        };
        if actor.team == Team::Ally {
            return;
        }
        if let Some(target) = snap.units.iter().find(|u| u.team == Team::Ally && u.hp > 0) {
            let step = next_step_toward(&snap.board, &snap.units, actor.pos, target.pos);
            if let Some(dest) = step {
                let _ = apply_command(
                    world,
                    CombatCommand::Move {
                        actor: active_id,
                        to: dest,
                    },
                );
            }
            let _ = apply_command(
                world,
                CombatCommand::Cast {
                    actor: active_id,
                    spell: SpellId(0),
                    target: target.pos,
                },
            );
        }
        let _ = apply_command(world, CombatCommand::EndTurn { actor: active_id });
    }
}

fn next_step_toward(
    board: &TacticalBoard,
    units: &[CombatUnit],
    from: CellCoord,
    goal: CellCoord,
) -> Option<CellCoord> {
    let candidates = [
        CellCoord::new(from.x + (goal.x - from.x).signum(), from.y),
        CellCoord::new(from.x, from.y + (goal.y - from.y).signum()),
    ];
    candidates.into_iter().find(|&c| {
        c != from
            && board.in_bounds(c)
            && !board.is_pillar(c)
            && !units.iter().any(|u| u.hp > 0 && u.pos == c)
    })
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
