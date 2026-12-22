use super::{Cell, State, TileMark};
impl State<'_> {
    /// HUD record of the hovered tile, recomputed only when the tile changes.
    /// 1 walk: steps with the escape cost, AP lost, MP lost. 2 in range without a
    /// legal target. 3 hidden: blocking tile. 7 out of range. 4 blink and 6 cast:
    /// nine words per changed fighter (id, damage, facing bonus, tiles moved | pull << 8,
    /// collision, resistance + 100, health left, guard left, states | MP << 8).
    pub fn forecast(&self) -> Vec<u32> {
        let t = &self.combat.tactics;
        let (Some(b), Some(p), Some(map)) = (&self.combat.battle, t.hover, &t.targets) else {
            return vec![];
        };
        let spell = self.spell();
        let mut data = match (map.mark(p), spell) {
            (TileMark::None, None) => return vec![],
            (TileMark::None, _) => return vec![7],
            (TileMark::MoveReachable, _) => {
                let (ap, mp) = map.tackle;
                let steps = u32::try_from(map.path(p).len()).unwrap_or_default();
                return vec![1, steps + u32::from(mp), ap.into(), mp.into()];
            }
            (TileMark::SpellInRange, _) => return vec![2],
            (TileMark::SpellBlockedLoS, _) => {
                let tile = t.blocker.unwrap_or(p);
                return vec![3, u32::from((tile.y * 13 + tile.x).unsigned_abs())];
            }
            (_, Some(sp)) if sp.effect == sim_core::SpellEffect::Teleport => vec![4],
            _ => vec![6],
        };
        let far = |a: Cell, b: Cell| u32::from(a.x.abs_diff(b.x) + a.y.abs_diff(b.y));
        let hero = b.units[usize::from(b.active_unit)].pos;
        for hit in &t.hits {
            let from = b.units[usize::from(hit.unit)].pos;
            let to = hit.landing.unwrap_or(from);
            let pull = far(hero, to) < far(hero, from);
            data.extend([
                hit.unit.into(),
                hit.damage,
                u32::from(hit.facing_multiplier - 100),
                far(from, to) | u32::from(pull) << 8,
                hit.collision,
                u32::from(hit.resistance.saturating_add(100).unsigned_abs()),
                hit.hp_after,
                hit.shield_after,
                u32::from(hit.flags) | u32::from(hit.mp_gain) << 8,
            ]);
        }
        data
    }
}
