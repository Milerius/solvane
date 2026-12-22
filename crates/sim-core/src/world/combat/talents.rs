//! Persistent per-actor book, resource counters and one-shot triggers.
use super::{
    ActiveBattle, BattleUnitSnapshot as Unit, Cell, ClassSpell, EffectOp as Op, StateFlag as Flag,
    Team, distance, spell_rule, way_spell,
};
use serde::{Deserialize, Serialize};

/// Frozen build with activation-local limits. Zero slots identify legacy saves.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Default, Serialize, Deserialize)]
pub struct Book {
    /// Spell ids or 255 for empty.
    pub slots: [u8; 10],
    /// Cast count since refill.
    pub casts: [u8; 10],
    /// Remaining own refills before available.
    pub cooldown: [u8; 10],
    /// Equipment resistance.
    pub resist: [u8; 4],
    /// Signature and set riders.
    pub gear: u8,
    /// Activation and round triggers.
    pub used: u8,
    /// Cell index and remaining charges in turns.
    pub cairn: [u8; 2],
    /// Frozen tick magnitudes.
    pub ticks: [u8; 2],
    /// Root protection through the next refill.
    pub free_step: bool,
    /// Flags present on entry to the activation.
    pub fading: u8,
}

impl Unit {
    /// Resolve a bar position, including old four-spell checkpoints.
    pub fn equipped_spell(&self, slot: u8) -> Option<ClassSpell> {
        let i = usize::from(slot);
        if self.book.slots == [0; 10] {
            return super::class_spells(self.class?)?.get(i).copied();
        }
        let id = *self.book.slots.get(i)?;
        if id.checked_sub(32)? / 12 != self.class?.order()? {
            return None;
        }
        way_spell(id)
    }
    pub(super) fn available(&self, s: ClassSpell) -> bool {
        let Some(r) = spell_rule(s.id) else {
            return true;
        };
        self.mp >= r[1]
            && self
                .book
                .slots
                .iter()
                .position(|&id| id == s.id)
                .is_some_and(|i| self.book.cooldown[i] == 0 && self.book.casts[i] < r[11])
    }
    pub(super) fn pay(&mut self, s: ClassSpell) {
        self.ap -= s.ap_cost;
        self.lp -= s.lp_cost;
        if let Some(r) = spell_rule(s.id)
            && let Some(i) = self.book.slots.iter().position(|&id| id == s.id)
        {
            self.mp -= r[1];
            self.book.casts[i] += 1;
            if r[10] > 0 {
                self.book.cooldown[i] = r[10] + 1;
            }
        }
    }
    /// Scale elemental healing and shields. Utility and legacy aid are flat.
    pub fn aid(&self, s: ClassSpell, n: u16) -> u16 {
        if spell_rule(s.id).is_none_or(|r| r[5] == 4) {
            return n;
        }
        self.scaled(n, s.element as usize)
    }
    fn scaled(&self, n: u16, element: usize) -> u16 {
        n.saturating_mul(100 + self.mastery[element].min(150) / 2) / 100
    }
    fn trigger(&mut self, id: u8) -> bool {
        let bit = 1 << (id % 2);
        if self.hp == 0
            || self.level < if id.is_multiple_of(2) { 4 } else { 12 }
            || self.book.used & bit != 0
            || self.class.and_then(kernel::ClassId::order) != Some((id - 128) / 2)
            || self.book.slots == [0; 10]
        {
            return false;
        }
        self.book.used |= bit;
        true
    }
    fn charge(&mut self) {
        self.mp = (self.mp + 1).min(7);
    }
    pub(super) fn field(&self) -> Option<Cell> {
        let [n, turns] = self.book.cairn;
        (turns != 0).then(|| Cell::new((n % 13).into(), (n / 13).into()))
    }
}

impl ActiveBattle {
    pub(super) fn sigils(&mut self, i: usize) {
        let u = self.units[i];
        let near = |team| {
            self.units
                .iter()
                .any(|o| o.hp > 0 && o.team == team && distance(o.pos, u.pos) == 1)
        };
        let foe = near(Team::Enemy);
        let values = [
            (u.hp <= u.max_hp / 2, 8),
            (foe, 4),
            (!foe, 6),
            (near(Team::Ally), 6),
        ];
        for (bit, (yes, n)) in values.into_iter().enumerate() {
            if yes && u.book.gear & (1 << bit) != 0 {
                self.grant(i, n);
            }
        }
    }
    // The passives below share one indexed access. The browser module keeps a
    // panic site with its source position for every separate one.
    fn trigger(&mut self, i: usize, spell: u8) -> bool {
        self.units[i].trigger(spell)
    }
    pub(super) fn alive(&self, i: usize) -> bool {
        self.units[i].hp > 0
    }
    fn grant(&mut self, i: usize, n: u16) {
        // Only a blink reads the target tile.
        if self.alive(i) {
            self.effect(i, i, Op::Shield(n), None, Cell::new(0, 0));
        }
    }
    pub(super) fn field_entry(&mut self, i: usize) {
        let target = self.units[i];
        if target.hp == 0 {
            return;
        }
        if let Some(j) = self
            .units
            .iter()
            .position(|u| u.field() == Some(target.pos))
        {
            let owner = &mut self.units[j];
            owner.book.cairn = [0; 2];
            if owner.team == target.team {
                self.grant(i, 18);
            } else {
                self.apply_damage(i, 14, 1000, None);
            }
            if self.trigger(j, 134) {
                self.grant(j, 10);
            }
        }
    }
    pub(super) fn absorbed(&mut self, i: usize, j: usize) {
        if self.trigger(i, 129) {
            let u = &mut self.units[i];
            u.status.apply(Flag::Hasted);
            let from = u.pos;
            let foe = self.units[j];
            if foe.hp > 0 && distance(from, foe.pos) == 1 {
                self.effect(i, j, Op::Push(1), None, foe.pos);
            }
        }
    }
    pub(super) fn afflict(&mut self, i: usize, j: usize, f: Flag) {
        let source = self.units[i];
        let target = &mut self.units[j];
        if f == Flag::Rooted && target.book.free_step {
            return;
        }
        target.status.apply(f);
        target.book.fading &= !(f as u8);
        if f == Flag::Burned || f == Flag::Poisoned {
            let burned = f == Flag::Burned;
            let base = if burned {
                8 + 2 * u16::from(source.book.gear & 16 != 0)
            } else {
                7
            };
            let tick = source.scaled(base, if burned { 0 } else { 3 });
            target.book.ticks[usize::from(!burned)] = u8::try_from(tick).unwrap_or_default();
        }
        if f == Flag::Burned && self.trigger(i, 128) {
            self.grant(i, 6);
        }
        if f == Flag::Poisoned && self.trigger(i, 136) {
            self.grant(i, 5);
        }
    }
    pub(super) fn on_strike(&mut self, i: usize, j: usize, factor: u16, reactions: u32) {
        let target = self.units[j];
        if target.hp > 0
            && self.units[i]
                .field()
                .is_some_and(|p| distance(p, target.pos) <= 2)
            && self.trigger(i, 135)
        {
            self.afflict(i, j, Flag::Burned);
        }
        if reactions >= 2 && self.trigger(i, 137) {
            let u = &mut self.units[i];
            u.lp = (u.lp + 1).min(6);
        }
        if factor > 1000 && self.trigger(i, 138) {
            self.units[i].charge();
        }
        if factor == 1250 && self.trigger(i, 139) {
            self.grant(i, 12);
        }
    }
    pub(super) fn on_heal(&mut self, i: usize, j: usize) {
        if i != j && self.trigger(i, 132) {
            self.effect(i, i, Op::Heal(6), None, Cell::new(0, 0));
        }
        let book = &mut self.units[i].book;
        if book.gear & 32 != 0 && book.used & 4 == 0 {
            book.used |= 4;
            self.grant(j, 5);
        }
    }
    pub(super) fn on_cleanse(&mut self, i: usize, j: usize, f: Flag) {
        if f == Flag::Wet && self.trigger(i, 131) {
            self.units[i].charge();
        }
        if self.units[i].team == self.units[j].team
            && matches!(f, Flag::Burned | Flag::Poisoned)
            && self.trigger(i, 133)
        {
            self.grant(j, 10);
        }
    }
    pub(super) fn blink(&mut self, i: usize) {
        self.field_entry(i);
        if self.trigger(i, 130) {
            self.grant(i, 8);
        }
    }
}
