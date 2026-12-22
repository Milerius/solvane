//! Play through the public view and submit only legal commands.
use kernel::{CellCoord as Cell, Team};
use proto::{BattleSnapshot, WorldClientIntent as Intent};
use sim_core::{BattlePreview, TileMark};

fn distance(a: Cell, frame: Cell) -> u16 {
    a.x.abs_diff(frame.x) + a.y.abs_diff(frame.y)
}

// Manhattan distance can trap the test player behind a pillar. Rank legal
// moves by the walk around terrain. Leave units out of this estimate so the
// occupied target is a valid endpoint. BattlePreview checks the actual move.
fn approach(frame: &BattleSnapshot, from: Cell, targets: &[Cell]) -> usize {
    targets
        .iter()
        .map(|&to| {
            sim_core::find_battle_path(frame.origin, frame.walkable_mask, &[], from, to).len()
        })
        .filter(|&steps| steps > 0)
        .min()
        .unwrap_or(usize::MAX)
}

pub(crate) fn choose(frame: &BattleSnapshot) -> Intent {
    let slot = usize::from(frame.active_unit);
    let hero = frame.units[slot];
    let Some((bar, spell)) = (0..10)
        .filter_map(|i| Some((i, hero.equipped_spell(i)?)))
        .find(|&(i, s)| {
            s.damage > 0
                && s.max_range >= 4
                && s.ap_cost <= hero.ap
                && s.lp_cost <= hero.lp
                && hero.book.cooldown[usize::from(i)] == 0
                && hero.book.casts[usize::from(i)]
                    < sim_core::spell_rule(s.id).map_or(10, |r| r[11])
        })
    else {
        return Intent::CombatEndTurn;
    };
    if hero.ap < spell.ap_cost {
        return Intent::CombatEndTurn;
    }
    let cast = |p: Cell| Intent::CombatCast {
        spell_slot: bar,
        gx: p.x.try_into().unwrap(),
        gz: p.y.try_into().unwrap(),
    };
    let targets: Vec<Cell> = if let Some(p) = frame.active_pillar {
        let p = kernel::dungeon::bell_pad(p);
        if BattlePreview::for_view(frame, Some(spell)).mark(p) == TileMark::SpellValidTarget {
            return cast(p);
        }
        vec![p]
    } else {
        let shots = BattlePreview::for_view(frame, Some(spell));
        let enemies = frame
            .units
            .iter()
            .filter(|v| v.team == Team::Enemy && v.hp > 0);
        if let Some(v) = enemies
            .clone()
            .filter(|v| shots.mark(v.pos) == TileMark::SpellValidTarget)
            .min_by_key(|v| v.hp)
        {
            return cast(v.pos);
        }
        enemies.map(|v| v.pos).collect()
    };
    let moves = BattlePreview::for_view(frame, None);
    let mut best = None;
    for z in 0..13 {
        for x in 0..13 {
            let p = Cell::new(x, z);
            if moves.mark(p) != TileMark::MoveReachable {
                continue;
            }
            let mut probe = frame.clone();
            probe.units[slot].pos = p;
            let shots = BattlePreview::for_view(&probe, Some(spell));
            let hit = targets
                .iter()
                .any(|&v| shots.mark(v) == TileMark::SpellValidTarget);
            let nearest = targets.iter().map(|&v| distance(v, p)).min().unwrap();
            let danger = frame.warning[usize::try_from(z).unwrap()] & (1 << x) != 0;
            let steps = if hit {
                usize::from(distance(hero.pos, p))
            } else {
                approach(frame, p, &targets)
            };
            let score = (!hit, danger, steps, nearest);
            if best.is_none_or(|(s, _)| score < s) {
                best = Some((score, p));
            }
        }
    }
    if let Some((_, p)) = best {
        return Intent::CombatMove {
            gx: p.x.try_into().unwrap(),
            gz: p.y.try_into().unwrap(),
        };
    }
    Intent::CombatEndTurn
}

pub(crate) fn public_units(
    mut units: Vec<proto::BattleUnitSnapshot>,
) -> Vec<proto::BattleUnitSnapshot> {
    for u in &mut units {
        u.book.slots = [0; 10];
        u.book.casts = [0; 10];
        u.book.cooldown = [0; 10];
    }
    units
}
