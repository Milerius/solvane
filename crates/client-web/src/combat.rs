//! M0 combat preview regressions retained after retiring the old canvas.

use bevy_math::DVec2;
use kernel::{CellCoord, Team, UnitId};
use sim_core::{
    CombatCommand, CombatUnit, MatchSnapshot, SpellSpec, snapshot_world, spawn_starter_world,
};

const SIZE: DVec2 = DVec2::new(760.0, 440.0);
const HALF: DVec2 = DVec2::new(49.0, 27.0);
fn center(cell: CellCoord) -> DVec2 {
    let x = f64::from(cell.x);
    let y = f64::from(cell.y);
    DVec2::new(380.0, 48.0) + DVec2::new(x - y, x + y) * HALF
}

fn cells(snapshot: &MatchSnapshot) -> impl Iterator<Item = CellCoord> {
    let board = &snapshot.board;
    (0..board.height).flat_map(|y| (0..board.width).map(move |x| CellCoord::new(x, y)))
}

fn pick(snapshot: &MatchSnapshot, cursor: DVec2) -> Option<CellCoord> {
    cells(snapshot).find(|&c| ((cursor - center(c)) / HALF).abs().element_sum() <= 1.0)
}

struct ClientState {
    unit_id: Option<UnitId>,
    snapshot: MatchSnapshot,
    spell: Option<SpellSpec>,
}
impl ClientState {
    fn preview() -> Self {
        Self {
            unit_id: None,
            snapshot: snapshot_world(&mut spawn_starter_world()),
            spell: None,
        }
    }

    fn hero(&self) -> Option<&CombatUnit> {
        self.snapshot.units.iter().find(|u| u.team == Team::Ally)
    }

    fn can_act(&self) -> bool {
        let turn = &self.snapshot.state;
        turn.winner.is_none()
            && self
                .unit_id
                .is_some_and(|id| turn.turn_order.get(turn.active_index) == Some(&id))
    }

    fn distance(&self, to: CellCoord) -> u32 {
        self.hero().map_or(0, |hero| {
            u32::from(hero.pos.x.abs_diff(to.x)) + u32::from(hero.pos.y.abs_diff(to.y))
        })
    }

    // Drawing and clicks consult the same local preview. Only the room spends points.
    fn command(&self, to: CellCoord) -> Result<CombatCommand, &'static str> {
        let actor = self.unit_id.ok_or("join_first")?;
        if !self.can_act() {
            return Err("not_your_turn");
        }
        let board = &self.snapshot.board;
        let hero = self.hero().ok_or("finished")?;
        if !board.in_bounds(to) || board.is_pillar(to) {
            return Err("invalid_cell");
        }
        let distance = self.distance(to);
        if let Some(spell) = self.spell {
            if hero.ap < spell.ap_cost {
                return Err("no_points");
            }
            if distance == 0 || distance > spell.range {
                return Err("out_of_range");
            }
            if !board.has_line_of_sight(hero.pos, to) {
                return Err("blocked");
            }
            return Ok(CombatCommand::Cast {
                actor,
                spell: spell.id,
                target: to,
            });
        }
        if self.snapshot.units.iter().any(|u| u.hp > 0 && u.pos == to) {
            return Err("invalid_cell");
        }
        if distance > u32::from(hero.mp) {
            return Err("no_points");
        }
        Ok(CombatCommand::Move { actor, to })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim_core::{apply_command, starter_spells};

    #[test]
    fn previews_match_simulation_on_every_starter_cell() {
        let mut state = ClientState::preview();
        assert!(!state.can_act());
        let start = state.snapshot.clone();
        state.unit_id = Some(UnitId(1));
        for spell in std::iter::once(None).chain(starter_spells().map(Some)) {
            state.spell = spell;
            for x in 0..7 {
                for y in 0..7 {
                    let to = CellCoord::new(x, y);
                    let actor = UnitId(1);
                    let request = match spell {
                        Some(spec) => CombatCommand::Cast {
                            actor,
                            spell: spec.id,
                            target: to,
                        },
                        None => CombatCommand::Move { actor, to },
                    };
                    let valid = apply_command(&mut spawn_starter_world(), request).is_ok();
                    assert_eq!(state.command(to).ok(), valid.then_some(request));
                }
            }
        }
        assert_eq!(state.snapshot, start);
    }
    #[test]
    fn every_diamond_is_pickable_and_margins_are_not() {
        let snapshot = ClientState::preview().snapshot;
        assert_eq!(cells(&snapshot).count(), 49);
        for cell in cells(&snapshot) {
            assert_eq!(pick(&snapshot, center(cell)), Some(cell));
        }
        assert_eq!(pick(&snapshot, DVec2::ZERO), None);
        assert_eq!(pick(&snapshot, SIZE), None);
    }
}
