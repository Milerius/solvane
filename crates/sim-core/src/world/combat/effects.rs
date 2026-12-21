//! Ordered instructions for a single cast. Each affected enemy resolves in slot order.
use super::{
    ActiveBattle, BattleUnitSnapshot, Cell, ClassSpell, CombatLogEvent, SpellEffect, UnitStatus,
    distance, forecast,
};

/// Masks for independent states. Durations use the existing turn counters.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum StateFlag {
    /// Solar burn, consumed by wind.
    Burned = 1,
    /// Conductive until a lightning strike.
    Wet = 2,
    /// Cannot tackle until the next activation.
    Shocked = 4,
    /// No MP on next activation.
    Rooted = 8,
    /// Guard lasts until the shield breaks.
    Guarded = 16,
    /// One additional MP on next activation.
    Hasted = 32,
    /// Next damaging cast loses a quarter of its power.
    Weakened = 64,
    /// Two turns of Root damage.
    Poisoned = 128,
}

impl UnitStatus {
    /// Whether a state is currently active.
    pub const fn has(self, flag: StateFlag) -> bool {
        self.flags & flag as u8 != 0
    }

    pub(super) fn apply(&mut self, flag: StateFlag) {
        self.flags |= flag as u8;
        match flag {
            StateFlag::Burned => self.burning = 2,
            StateFlag::Rooted => self.rooted = 1,
            StateFlag::Poisoned => self.poisoned = 2,
            _ => {}
        }
    }

    pub(super) fn consume(&mut self, flag: StateFlag) {
        self.flags &= !(flag as u8);
        match flag {
            StateFlag::Burned => self.burning = 0,
            StateFlag::Rooted => self.rooted = 0,
            StateFlag::Poisoned => self.poisoned = 0,
            _ => {}
        }
    }
}

/// Damage, displacement and states affect enemies. Restoration and blink affect the caster.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EffectOp {
    /// Direct elemental power.
    Damage(u16),
    /// One-charge, nonblocking field.
    PlaceCairn,
    /// Restore up to the health cap.
    Heal(u16),
    /// Add guard.
    Shield(u16),
    /// Move away from the caster.
    Push(u8),
    /// Move towards the caster.
    Pull(u8),
    /// Blink to a validated empty tile.
    Teleport,
    /// Apply or refresh a state.
    ApplyState(StateFlag),
    /// React with and remove a state after the strike.
    ConsumeState(StateFlag),
}

impl BattleUnitSnapshot {
    pub(super) fn strike_power(self, spell: ClassSpell, target: UnitStatus) -> u32 {
        let mut power = self.spell_damage(spell);
        if self.status.has(StateFlag::Weakened) {
            power = sim_math::scale_damage_permille(power, 750);
        }
        // Flare and Conductive each add 25% of the same pre-resistance power.
        let reactions = (spell.reactions & target.flags).count_ones();
        let multiplier = 1000 + 250 * u16::try_from(reactions).unwrap_or_default();
        sim_math::scale_damage_permille(power, multiplier)
    }
}

impl ActiveBattle {
    pub(super) fn resolve_spell(&mut self, index: usize, spell: ClassSpell, target: Cell) {
        use EffectOp::{ApplyState, Heal, Shield, Teleport};
        if let Some(r) = super::spell_rule(spell.id) {
            self.execute(index, spell, target, r);
            return;
        }

        let caster = self.units[index];
        let radius = u32::from(spell.effect == SpellEffect::CrossAoe);
        // Freeze recipients at cast time so a push cannot lose the next instruction.
        let mut targets = 0_u16;
        for (i, u) in self.units.iter().enumerate() {
            if u.team != caster.team && u.hp > 0 && distance(u.pos, target) <= radius {
                targets |= 1 << i;
            }
        }
        for &op in spell.ops() {
            if matches!(op, Heal(_) | Shield(_) | Teleport)
                || (spell.damage == 0 && matches!(op, ApplyState(_)))
            {
                self.effect(index, index, op, Some(spell), target);
                continue;
            }
            for i in 0..self.units.len() {
                if targets & (1 << i) != 0 && self.units[i].hp > 0 {
                    self.effect(index, i, op, Some(spell), target);
                }
            }
        }
        if spell.damage > 0 {
            self.units[index].status.consume(StateFlag::Weakened);
        }
    }

    fn execute(&mut self, i: usize, s: ClassSpell, to: Cell, r: &[u8; 21]) {
        let caster = self.units[i];
        let allies = r[8] == 1 || (r[8] == 2 && r[9] != 3);
        let mut targets: Vec<_> = self
            .units
            .iter()
            .enumerate()
            .filter(|(j, u)| {
                if r[8] == 3 {
                    return *j == i;
                }
                u.hp > 0
                    && (u.team == caster.team) == allies
                    && self.arena.affected(s, caster.pos, to, u.pos)
                    && (allies || forecast::incoming(self, u.kind, 1) != 0)
            })
            .map(|(j, u)| (u.actor_id, j))
            .collect();
        targets.sort_unstable();
        for (op, own) in s.program() {
            if own {
                if self.units[i].hp > 0 {
                    self.effect(i, i, op, Some(s), to);
                }
            } else {
                for &(_, j) in &targets {
                    if self.units[j].hp > 0 || matches!(op, EffectOp::ConsumeState(_)) {
                        self.effect(i, j, op, Some(s), to);
                    }
                }
            }
        }
        if s.damage > 0 {
            self.units[i].status.consume(StateFlag::Weakened);
        }
    }

    fn displace_unit(&mut self, source: usize, index: usize, steps: u8, pull: bool) {
        let from = self.units[source].pos;
        let unit = self.units[index].id;
        let pos = self.units[index].pos;
        let (to, collision) = forecast::displace(&self.arena, &self.units, from, pos, steps, pull);
        self.units[index].pos = to;
        self.events.push(CombatLogEvent::Pushed { unit, to });
        if collision > 0 {
            self.apply_damage(index, collision, 1000, None);
            if collision == 12 && self.units[index].hp > 0 {
                self.afflict(source, index, StateFlag::Rooted);
            }
        }
        if pos != to {
            self.field_entry(index);
        }
    }

    pub(super) fn effect(
        &mut self,
        source: usize,
        index: usize,
        op: EffectOp,
        spell: Option<ClassSpell>,
        target: Cell,
    ) {
        let caster = self.units[source];
        let from = caster.pos;
        let u = &mut self.units[index];
        let unit = u.id;
        match op {
            EffectOp::PlaceCairn => {
                u.book.cairn = [
                    u8::try_from(target.y * 13 + target.x).unwrap_or_default(),
                    2,
                ];
            }
            EffectOp::Teleport => {
                u.pos = target;
                self.events
                    .push(CombatLogEvent::Teleported { unit, to: target });
                self.blink(index);
            }
            EffectOp::Damage(n) => {
                let base = spell.map_or(u32::from(n), |s| {
                    caster.strike_power(ClassSpell { damage: n, ..s }, u.status)
                });
                let factor = forecast::factor(from, *u);
                let reactions = spell.map_or(0, |s| (s.reactions & u.status.flags).count_ones());
                let element = spell
                    .map(|s| s.element)
                    .or_else(|| match caster.kind?.archetype() {
                        super::AiArchetype::Controller => Some(super::Element::Solar),
                        super::AiArchetype::Skirmisher => Some(super::Element::Tide),
                        super::AiArchetype::Protector => Some(super::Element::Root),
                        super::AiArchetype::Pursuer => None,
                    });
                let shield = u.shield;
                self.damage(index, base, factor, element);
                if self.units[index].shield < shield {
                    self.absorbed(index, source);
                }
                if spell.is_some() {
                    self.on_strike(source, index, factor, reactions);
                }
            }
            EffectOp::Heal(n) => {
                let amount = u32::from(spell.map_or(n, |s| caster.aid(s, n))).min(u.max_hp - u.hp);
                u.hp += amount;
                self.events.push(CombatLogEvent::Healed { unit, amount });
                if amount > 0 && spell.is_some() {
                    self.on_heal(source, index);
                }
            }
            EffectOp::Shield(n) => {
                let amount = u32::from(spell.map_or(n, |s| caster.aid(s, n)))
                    .min((u.max_hp / 2).saturating_sub(u.shield));
                u.shield += amount;
                u.status.apply(StateFlag::Guarded);
                self.events.push(CombatLogEvent::Shielded { unit, amount });
            }
            EffectOp::Push(n) => self.displace_unit(source, index, n, false),
            EffectOp::Pull(n) => self.displace_unit(source, index, n, true),
            EffectOp::ApplyState(flag) => self.afflict(source, index, flag),
            EffectOp::ConsumeState(flag) => {
                if u.status.has(flag) {
                    u.status.consume(flag);
                    self.on_cleanse(source, index, flag);
                }
            }
        }
    }
}
