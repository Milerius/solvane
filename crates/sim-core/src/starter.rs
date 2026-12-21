//! Reuse one Bevy query throughout a command or a whole enemy response.
//! Only the public snapshot copies names, the board and initiative order.
use super::{
    CellCoord, CombatCommand, CombatUnit, CommandError, MatchState, SpellId, TacticalBoard, Team,
    UnitId, starter_spells,
};
use super::{MatchSnapshot, assemble, initial_state, spawn_starter_world};
use bevy_ecs::prelude::{QueryState, World};
use sim_math::{apply_damage, manhattan_distance, spend_points};

type Units = QueryState<&'static mut CombatUnit>;

/// A fixed starter roster with one cached query for the lifetime of the match.
/// The owned world has no structural changes, including across resets.
pub struct StarterMatch {
    world: World,
    units: Units,
    initial: Vec<CombatUnit>,
}

impl Default for StarterMatch {
    fn default() -> Self {
        let mut world = spawn_starter_world();
        let mut units = world.query::<&mut CombatUnit>();
        let initial = units.iter(&world).cloned().collect();
        Self {
            world,
            units,
            initial,
        }
    }
}

impl StarterMatch {
    /// Update the display name for a joined hero.
    pub fn set_name(&mut self, id: UnitId, name: &str) {
        if let Some(mut unit) = self.units.iter_mut(&mut self.world).find(|u| u.id == id) {
            name.clone_into(&mut unit.name);
        }
    }

    /// Restore turn order and combat stats while keeping the roster's names.
    pub fn reset(&mut self) {
        let mut state = self.world.resource_mut::<MatchState>();
        *state = initial_state(std::mem::take(&mut state.turn_order));
        for (mut unit, initial) in self.units.iter_mut(&mut self.world).zip(&self.initial) {
            debug_assert_eq!(unit.id, initial.id);
            *unit = CombatUnit {
                name: std::mem::take(&mut unit.name),
                ..*initial
            };
        }
    }

    /// Apply the same rules as [`apply_command`].
    pub fn apply(&mut self, command: CombatCommand) -> Result<(), CommandError> {
        apply(&mut self.world, &mut self.units, command)
    }

    /// Advance the enemy response until the next allied turn.
    pub fn run_enemy_turns(&mut self) {
        enemies(&mut self.world, &mut self.units);
    }

    /// Extract the sorted state used by the wire codec.
    pub fn snapshot(&mut self) -> MatchSnapshot {
        assemble(&self.world, self.units.iter(&self.world))
    }
}

fn active(world: &World) -> Result<UnitId, CommandError> {
    let state = world.resource::<MatchState>();
    if state.winner.is_some() {
        return Err(CommandError::MatchFinished);
    }
    state
        .turn_order
        .get(state.active_index)
        .copied()
        .ok_or(CommandError::NotYourTurn)
}

/// Applies one deterministic command to the Bevy world.
pub fn apply_command(world: &mut World, cmd: CombatCommand) -> Result<(), CommandError> {
    let mut units = world.query::<&mut CombatUnit>();
    apply(world, &mut units, cmd)
}

fn apply(world: &mut World, units: &mut Units, cmd: CombatCommand) -> Result<(), CommandError> {
    let actor = active(world)?;
    if cmd.actor() != actor {
        return Err(CommandError::NotYourTurn);
    }
    match cmd {
        CombatCommand::Move { to, .. } => apply_move(world, units, actor, to)?,
        CombatCommand::Cast { spell, target, .. } => {
            apply_cast(world, units, actor, spell, target)?;
        }
        CombatCommand::EndTurn { .. } => advance_turn(world, units),
    }
    let mut ally = false;
    let mut enemy = false;
    for u in units.iter(world).filter(|u| u.hp > 0) {
        match u.team {
            Team::Ally => ally = true,
            Team::Enemy => enemy = true,
        }
    }
    let mut state = world.resource_mut::<MatchState>();
    if !enemy {
        state.winner = Some(Team::Ally);
    } else if !ally {
        state.winner = Some(Team::Enemy);
    }
    state.revision += 1;
    Ok(())
}

fn open(board: &TacticalBoard, cell: CellCoord) -> bool {
    board.in_bounds(cell) && !board.is_pillar(cell)
}

fn occupied(world: &World, units: &mut Units, cell: CellCoord) -> bool {
    units.iter(world).any(|u| u.hp > 0 && u.pos == cell)
}

fn apply_move(
    world: &mut World,
    units: &mut Units,
    actor: UnitId,
    to: CellCoord,
) -> Result<(), CommandError> {
    if !open(world.resource(), to) || occupied(world, units, to) {
        return Err(CommandError::InvalidCell);
    }
    let mut unit = units
        .iter_mut(world)
        .find(|u| u.id == actor && u.hp > 0)
        .ok_or(CommandError::NotYourTurn)?;
    let dist = manhattan_distance(unit.pos.x, unit.pos.y, to.x, to.y);
    let cost = u16::try_from(dist).map_err(|_| CommandError::InsufficientResources)?;
    let next_mp = spend_points(unit.mp, cost).ok_or(CommandError::InsufficientResources)?;
    unit.pos = to;
    unit.mp = next_mp;
    Ok(())
}

fn apply_cast(
    world: &mut World,
    units: &mut Units,
    actor: UnitId,
    spell: SpellId,
    target: CellCoord,
) -> Result<(), CommandError> {
    let spec = starter_spells()
        .into_iter()
        .find(|s| s.id == spell)
        .ok_or(CommandError::UnknownSpell)?;
    let board = world.resource::<TacticalBoard>();
    if !open(board, target) {
        return Err(CommandError::InvalidCell);
    }
    let caster = units
        .iter(world)
        .find(|u| u.id == actor && u.hp > 0)
        .ok_or(CommandError::NotYourTurn)?;
    let next_ap =
        spend_points(caster.ap, spec.ap_cost).ok_or(CommandError::InsufficientResources)?;
    let dist = manhattan_distance(caster.pos.x, caster.pos.y, target.x, target.y);
    if dist == 0 || dist > spec.range {
        return Err(CommandError::OutOfRange);
    }
    if !board.has_line_of_sight(caster.pos, target) {
        return Err(CommandError::BlockedLineOfSight);
    }
    for mut u in units.iter_mut(world) {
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

fn advance_turn(world: &mut World, units: &mut Units) {
    // The usual case visits just the next entry. Skip fallen or missing IDs
    // without materializing a second copy of the living initiative order.
    let state = world.resource::<MatchState>();
    let mut next = state.active_index;
    let mut wrapped = false;
    for _ in &state.turn_order {
        next = (next + 1) % state.turn_order.len();
        wrapped |= next == 0;
        let id = state.turn_order[next];
        if units.iter(world).any(|u| u.id == id && u.hp > 0) {
            let mut state = world.resource_mut::<MatchState>();
            state.active_index = next;
            state.round += u32::from(wrapped);
            break;
        }
    }
    if let Ok(id) = active(world) {
        for mut u in units.iter_mut(world).filter(|u| u.id == id) {
            u.ap = u.max_ap;
            u.mp = u.max_mp;
        }
    }
}

/// Runs deterministic enemy AI turns until an Ally unit is active or combat ends.
pub fn run_enemy_turns(world: &mut World) {
    let mut units = world.query::<&mut CombatUnit>();
    enemies(world, &mut units);
}

fn enemies(world: &mut World, units: &mut Units) {
    for _ in 0..16 {
        let Ok(actor) = active(world) else { return };
        let Some(unit) = units.iter(world).find(|u| u.id == actor && u.hp > 0) else {
            return;
        };
        if unit.team == Team::Ally {
            return;
        }
        let from = unit.pos;
        // Match the sorted snapshot's first living ally even after despawn
        // or archetype changes have reordered Bevy's tables.
        let target = units
            .iter(world)
            .filter(|u| u.team == Team::Ally && u.hp > 0)
            .min_by_key(|u| u.id)
            .map(|u| u.pos);
        if let Some(target) = target {
            if let Some(to) = next_step(world, units, from, target) {
                let _ = apply(world, units, CombatCommand::Move { actor, to });
            }
            let _ = apply(
                world,
                units,
                CombatCommand::Cast {
                    actor,
                    spell: SpellId(0),
                    target,
                },
            );
        }
        let _ = apply(world, units, CombatCommand::EndTurn { actor });
    }
}

fn next_step(
    world: &World,
    units: &mut Units,
    from: CellCoord,
    goal: CellCoord,
) -> Option<CellCoord> {
    let candidates = [
        CellCoord::new(from.x + (goal.x - from.x).signum(), from.y),
        CellCoord::new(from.x, from.y + (goal.y - from.y).signum()),
    ];
    candidates
        .into_iter()
        .find(|&c| c != from && open(world.resource(), c) && !occupied(world, units, c))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::snapshot_world;

    #[test]
    fn cached_query_and_resets_match_fresh_world_replay() {
        let mut arena = StarterMatch::default();
        for _ in 0..4 {
            let mut reference = spawn_starter_world();
            assert_eq!(arena.snapshot(), snapshot_world(&mut reference));
            for turn in 0..32 {
                let actor = UnitId(1);
                let commands = [
                    CombatCommand::Move {
                        actor,
                        to: CellCoord::new(1 + turn % 2, 3),
                    },
                    CombatCommand::Cast {
                        actor,
                        spell: SpellId(0),
                        target: CellCoord::new(5, 2),
                    },
                    CombatCommand::EndTurn { actor },
                    CombatCommand::EndTurn { actor },
                ];
                for command in commands {
                    assert_eq!(arena.apply(command), apply_command(&mut reference, command));
                    assert_eq!(arena.snapshot(), snapshot_world(&mut reference));
                }
                arena.run_enemy_turns();
                run_enemy_turns(&mut reference);
                assert_eq!(arena.snapshot(), snapshot_world(&mut reference));
            }
            arena.reset();
        }
        arena.set_name(UnitId(1), "Nim");
        arena.reset();
        assert_eq!(arena.snapshot().units[0].name, "Nim");
    }
}
