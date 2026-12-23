//! Ground-only contacts use the same clipped cells as the hover forecast.
use super::{BattleSnapshot, Burst, Cell, Event, Impact, Tactics, tile};
use sim_core::{ClassSpell, SpellEffect};

impl Tactics {
    pub(super) fn aim(&self, b: &BattleSnapshot) -> Option<Cell> {
        match b.events.first() {
            Some(Event::CastStarted { to, .. }) => Some(*to),
            _ => self.cast_target.map(|(p, _)| p),
        }
    }

    pub(super) fn ground_flashes(
        &mut self,
        prev: &BattleSnapshot,
        b: &BattleSnapshot,
        cast: Option<ClassSpell>,
    ) {
        let (Some(spell), Some(to)) = (cast, self.aim(b)) else {
            return;
        };
        let mut flash = |cell| {
            let mut burst = Burst::new(prev.active_unit, tile(b, cell), Impact::Area);
            burst.tint = spell.element as u8 + 1;
            self.burst(burst);
        };
        // Some Ways combine a support or displacement effect with an area.
        let area = sim_core::spell_rule(spell.id)
            .map_or(spell.effect == SpellEffect::CrossAoe, |r| r[9] != 0);
        if area {
            let rows = sim_core::preview_cast(prev, spell, to).1;
            for (z, row) in (0_i16..).zip(rows) {
                for x in 0..13 {
                    if row & (1 << x) != 0 {
                        flash(Cell::new(x, z));
                    }
                }
            }
        } else if matches!(b.events.as_slice(), [] | [Event::CastStarted { .. }]) {
            flash(to);
        }
    }
}
