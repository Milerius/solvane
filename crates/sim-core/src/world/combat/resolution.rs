//! Resolution of validated steps, spells and damage events.
use super::{ActiveBattle, Cell, CombatLogEvent, Element, Team, arena, facing, forecast};

impl ActiveBattle {
    #[cfg(test)]
    pub(super) fn occupied(&self) -> Vec<Cell> {
        self.units
            .iter()
            .filter(|u| u.hp > 0)
            .map(|u| u.pos)
            .collect()
    }

    pub(super) fn move_hero(&mut self, index: usize, to: Cell) -> Result<(), &'static str> {
        let hero = self.units[index];
        let path = self
            .arena
            .route(hero.pos, &self.units, |p| p == to)
            .filter(|p| !p.is_empty())
            .ok_or("invalid_cell")?;
        self.tackle(index);
        if path.len() > usize::from(self.units[index].mp) {
            return Err("no_points");
        }
        self.walk(index, &path);
        Ok(())
    }

    pub(super) fn tackle(&mut self, index: usize) {
        let (ap_lost, mp_lost) = arena::tackle_cost(self.units[index], &self.units);
        if ap_lost != 0 || mp_lost != 0 {
            let unit = &mut self.units[index];
            unit.ap -= ap_lost;
            unit.mp -= mp_lost;
            self.events.push(CombatLogEvent::Tackled {
                unit: unit.id,
                ap_lost,
                mp_lost,
            });
        }
    }

    pub(super) fn walk(&mut self, index: usize, path: &[Cell]) {
        let u = &mut self.units[index];
        for &to in path.iter().take(usize::from(u.mp)) {
            u.facing = facing(u.pos, to);
            u.pos = to;
            u.mp -= 1;
            self.events.push(CombatLogEvent::Moved { unit: u.id, to });
        }
        if !path.is_empty() {
            self.field_entry(index);
        }
    }

    pub(super) fn cast(
        &mut self,
        index: usize,
        slot: u8,
        target: Cell,
    ) -> Result<(), &'static str> {
        let caster = self.units[index];
        let spell = caster.equipped_spell(slot).ok_or("unknown_spell")?;
        #[cfg(not(target_arch = "wasm32"))]
        let spell = self.rules.tune(spell);
        #[cfg(not(target_arch = "wasm32"))]
        if self.strike_bell(index, spell, target)? {
            return Ok(());
        }
        self.arena.validate(&self.units, caster, spell, target)?;
        if matches!(spell.id, 71 | 79)
            && self
                .dungeon
                .pillar
                .is_some_and(|p| target == p || target == kernel::dungeon::bell_pad(p))
        {
            return Err("invalid_cell");
        }
        if spell.id >= 32 {
            self.events.push(CombatLogEvent::CastStarted {
                unit: caster.id,
                spell_id: spell.id,
                to: target,
            });
        }
        let hero = &mut self.units[index];
        hero.pay(spell);
        if hero.pos != target {
            hero.facing = facing(hero.pos, target);
        }
        self.resolve_spell(index, spell, target);
        Ok(())
    }

    pub(super) fn damage(
        &mut self,
        index: usize,
        base: u32,
        factor: u16,
        element: Option<Element>,
    ) {
        let base = forecast::incoming(self, self.units[index].kind, base);
        self.apply_damage(index, base, factor, element);
    }
    pub(super) fn apply_damage(
        &mut self,
        index: usize,
        base: u32,
        factor: u16,
        element: Option<Element>,
    ) {
        if base == 0 {
            return;
        }
        let u = &mut self.units[index];
        let amount = forecast::deal(u, base, factor, element);
        self.events.push(CombatLogEvent::Damaged {
            unit: u.id,
            amount,
            backstab: factor == 1250,
            flank: factor == 1100,
        });
        if u.hp == 0 {
            self.events.push(CombatLogEvent::Defeated(u.id));
            if u.team == Team::Enemy && !self.has_living(Team::Enemy) {
                self.challenge.final_blow(element.is_some());
            }
        }
    }
}
