use super::{State, TileMark};
impl State<'_> {
    // HUD discriminant followed by move cost, support amounts or one eight-word
    // record per enemy (id, damage, facing bonus, displacement, collision, resistance + 100, HP and shield left).
    pub fn forecast(&self) -> Vec<u32> {
        use sim_core::SpellEffect;
        let t = &self.combat.tactics;
        let (Some(b), Some(p), Some(map)) = (&self.combat.battle, t.hover, &t.targets) else {
            return vec![];
        };
        match map.mark(p) {
            TileMark::None => return vec![],
            TileMark::MoveReachable => {
                let (ap, mp) = map.tackle;
                let steps = u32::try_from(map.path(p).len()).unwrap_or_default();
                return vec![1, steps + u32::from(mp), ap.into(), mp.into()];
            }
            TileMark::SpellInRange => return vec![2],
            TileMark::SpellBlockedLoS => return vec![3],
            TileMark::SpellValidTarget => {}
        }
        let Some(sp) = self.spell() else {
            return vec![];
        };
        let hero = b.units[usize::from(b.active_unit)];
        let patient = if sim_core::spell_rule(sp.id).is_some_and(|r| r[8] == 1) {
            b.units
                .iter()
                .find(|u| u.hp > 0 && u.pos == p)
                .copied()
                .unwrap_or(hero)
        } else {
            hero
        };
        let heal = u32::from(hero.aid(sp, sp.heal)).min(patient.max_hp.saturating_sub(patient.hp));
        match sp.effect {
            SpellEffect::Teleport => return vec![4],
            SpellEffect::SelfShield | SpellEffect::SelfHeal => {
                return vec![
                    5,
                    heal,
                    u32::from(hero.aid(sp, sp.shield))
                        .min((patient.max_hp / 2).saturating_sub(patient.shield)),
                ];
            }
            _ => {}
        }
        let mut data = vec![6, heal];
        for hit in &t.hits {
            let bonus = u32::from(hit.facing_multiplier - 100);
            let push = hit.landing.map_or(0, |to| {
                let from = b.units[usize::from(hit.unit)].pos;
                u32::from(from.x.abs_diff(to.x) + from.y.abs_diff(to.y))
            });
            data.extend([
                hit.unit.into(),
                hit.damage,
                bonus,
                push,
                hit.collision,
                u32::from(hit.resistance.saturating_add(100).unsigned_abs()),
                hit.hp_after,
                hit.shield_after,
            ]);
        }
        data
    }
}

// Cache once per hover. The shared geometry handles oriented lines, cones
// and hollow rings. Pits transmit a blast, opaque pillars stop it.
pub(super) fn footprint(
    b: &proto::BattleSnapshot,
    sp: sim_core::ClassSpell,
    to: kernel::CellCoord,
) -> [u16; 13] {
    use kernel::CellCoord as Cell;
    let mut rows = [0; 13];
    let Some(hero) = b.units.get(usize::from(b.active_unit)) else {
        return rows;
    };
    let mut board = sim_core::TacticalBoard {
        width: 13,
        height: 13,
        pillars: vec![],
    };
    for (y, mask) in (0..).zip(b.pillar_mask) {
        for x in 0..13 {
            if mask & (1 << x) != 0 {
                board.pillars.push(Cell::new(x, y));
            }
        }
    }
    for (y, (row, floor)) in (0..).zip(rows.iter_mut().zip(b.walkable_mask)) {
        for x in 0..13 {
            let p = Cell::new(x, y);
            if floor & (1 << x) != 0 && sp.covers(hero.pos, to, p) && board.has_line_of_sight(to, p)
            {
                *row |= 1 << x;
            }
        }
    }
    rows
}
