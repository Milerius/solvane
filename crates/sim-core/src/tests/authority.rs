//! Exercise the public starter API from saved turn states as well as a fresh spawn.
use super::*;

#[test]
fn restored_terminal_states_are_read_only_for_players_and_ai() -> Result<(), CommandError> {
    for winner in [Team::Ally, Team::Enemy] {
        let mut world = spawn_starter_world();
        let mut alive = UnitId(0);
        for mut unit in world.query::<&mut CombatUnit>().iter_mut(&mut world) {
            if unit.team == winner {
                alive = unit.id;
            } else {
                unit.hp = 0;
            }
        }
        let mut state = world.resource_mut::<MatchState>();
        state.active_index = state
            .turn_order
            .iter()
            .position(|&id| id == alive)
            .ok_or(CommandError::NotYourTurn)?;
        let end = CombatCommand::EndTurn { actor: alive };
        apply_command(&mut world, end)?;
        let terminal = snapshot_world(&mut world);
        assert_eq!(
            (terminal.state.winner, terminal.state.revision),
            (Some(winner), 1)
        );
        assert_eq!(
            apply_command(&mut world, end),
            Err(CommandError::MatchFinished)
        );
        run_enemy_turns(&mut world);
        assert_eq!(snapshot_world(&mut world), terminal);
    }
    Ok(())
}

#[test]
fn missing_dead_and_out_of_turn_units_never_spend_a_turn_or_move() {
    for case in 0..4 {
        let mut world = spawn_starter_world();
        let actor = UnitId(1);
        let mut state = world.resource_mut::<MatchState>();
        match case {
            0 => state.active_index = state.turn_order.len(),
            1 => state.turn_order[0] = UnitId(4),
            2 => state.turn_order[0] = UnitId(2),
            _ => {
                for mut u in world.query::<&mut CombatUnit>().iter_mut(&mut world) {
                    if u.id == actor {
                        u.hp = 0;
                    }
                }
            }
        }
        let start = snapshot_world(&mut world);
        let action = CombatCommand::Move {
            actor,
            to: CellCoord::new(1, 2),
        };
        assert_eq!(
            apply_command(&mut world, action),
            Err(CommandError::NotYourTurn)
        );
        if case != 2 {
            run_enemy_turns(&mut world);
        }
        assert_eq!(snapshot_world(&mut world), start);
    }
}
