//! Play one accepted action at a time. Never use presentation state to validate input.
use super::{Burst, Event, Impact, Tactics, facing, tile};
use bevy_math::Vec3;
use kernel::{CellCoord as Cell, ClassId, Team};
use proto::{BattleSnapshot, BattleUnitSnapshot};
use sim_core::find_battle_path;
mod area;
mod pose;
mod step;
pub use pose::VisualUnit;
pub(super) use step::AnimStep;
pub use step::RELEASE;
use step::{POSE, flight};

pub struct Projectile {
    pub from: Vec3,
    pub to: Vec3,
    pub progress: f32,
    pub class: Option<ClassId>,
}

// Read states before the spell applies or consumes them, independently per target.
fn impact_style(sp: sim_core::ClassSpell, flags: u8) -> u8 {
    use sim_core::{Element, StateFlag};
    let burned = flags & StateFlag::Burned as u8 != 0;
    match sp.element {
        Element::Tide => 1,
        Element::Gale if sp.reactions & StateFlag::Wet as u8 != 0 => {
            2 + u8::from(flags & StateFlag::Wet as u8 != 0) + 4 * u8::from(burned)
        }
        Element::Solar => 4 + u8::from(burned),
        Element::Gale if burned => 5,
        _ => 0,
    }
}

const fn tick_kind(status: u8) -> Impact {
    match status {
        0 => Impact::Burn,
        1 => Impact::Poison,
        _ => Impact::Rooted,
    }
}

fn hit_kind(backstab: bool, flank: bool) -> Impact {
    if backstab {
        Impact::Backstab
    } else if flank {
        Impact::Flank
    } else {
        Impact::Hit
    }
}

impl Tactics {
    // The next contact belongs to the current wind-up. Never look through a
    // movement step into the next enemy's cast.
    pub fn cast_tint(&self) -> u8 {
        match self.steps.get(1) {
            Some(AnimStep::Impact(fx)) => fx.tint,
            _ => 0,
        }
    }

    pub fn projectiles(&self) -> impl Iterator<Item = Projectile> {
        let mut next = 0;
        std::iter::from_fn(move || {
            let AnimStep::Cast {
                caster,
                class,
                from,
                to,
                second,
            } = self.steps.first()?
            else {
                return None;
            };
            let age = self.visual[usize::from(*caster)].cast_age - RELEASE;
            if age < 0. {
                return None;
            }
            next += 1;
            let target = match next {
                1 => *to,
                2 => (*second)?,
                _ => return None,
            };
            Some(Projectile {
                from: *from + Vec3::Y * 0.95,
                to: target + Vec3::Y * 0.80,
                progress: (age / flight(*from, *to)).min(1.),
                class: *class,
            })
        })
    }

    pub fn result_pending(&self) -> bool {
        matches!(self.steps.last(), Some(AnimStep::Result))
    }

    pub(super) fn reset_poses(&mut self, b: &BattleSnapshot) {
        for (pose, unit) in self.visual.iter_mut().zip(&b.units) {
            *pose = VisualUnit {
                pos: tile(b, unit.pos),
                yaw: facing(unit.facing),
                hp: unit.hp,
                shield: unit.shield,
                ..VisualUnit::default()
            };
        }
    }

    fn walk(&mut self, b: &BattleSnapshot, units: &mut [BattleUnitSnapshot], unit: u8, to: Cell) {
        let i = usize::from(unit);
        let mut from = units[i].pos;
        let path = find_battle_path(b.origin, b.walkable_mask, units, from, to);
        let last = path.len().saturating_sub(1);
        for (n, p) in path.into_iter().enumerate() {
            self.steps.push(AnimStep::Walk {
                unit,
                from: tile(b, from),
                to: tile(b, p),
                ends: [n == 0, n == last],
            });
            from = p;
        }
        units[i].pos = to;
    }

    // One hero action per update. A collision is a second damage event after Push,
    // and a siphon or a combined heal/ward still has only one wind-up.
    fn hero_cast(&mut self, b: &BattleSnapshot, units: &[BattleUnitSnapshot], caster: u8) {
        let hero = units[usize::from(caster)];
        let from = tile(b, hero.pos);
        let mut victims = b
            .events
            .iter()
            .take_while(|e| !matches!(e, Event::Pushed { .. }))
            .filter_map(|e| match *e {
                Event::Damaged { unit, .. } => Some(tile(b, units.get(usize::from(unit))?.pos)),
                _ => None,
            });
        let first = victims.next();
        let to = first
            .or_else(|| self.aim(b).map(|p| tile(b, p)))
            .unwrap_or(from);
        self.steps.push(AnimStep::Cast {
            caster,
            class: hero.class,
            from,
            to,
            second: victims.next(),
        });
    }

    fn begin_action(&mut self, prev: &BattleSnapshot, b: &BattleSnapshot) {
        if b.phase == proto::BattlePhase::Placement {
            for (old, new) in prev.units.iter().zip(&b.units) {
                if new.team == Team::Ally && old.pos != new.pos {
                    self.steps.push(AnimStep::Walk {
                        unit: new.id,
                        from: tile(prev, old.pos),
                        to: tile(b, new.pos),
                        ends: [true; 2],
                    });
                }
            }
            return;
        }
        let casting = match b.events.first() {
            Some(Event::Damaged { unit, .. }) => b
                .units
                .get(usize::from(*unit))
                .is_some_and(|u| u.team == Team::Enemy),
            // Spell zero is the natural attack of an automatic enemy.
            Some(Event::CastStarted { spell_id, .. }) => *spell_id != 0,
            Some(Event::Shielded { .. } | Event::Healed { .. }) => true,
            None => self.cast_target.is_some(),
            _ => false,
        };
        if casting {
            self.hero_cast(b, &prev.units, prev.active_unit);
        }
    }

    fn damage_spell(
        &self,
        prev: &BattleSnapshot,
        b: &BattleSnapshot,
    ) -> Option<sim_core::ClassSpell> {
        let i = usize::from(prev.active_unit);
        let hero = prev.units[i];
        if let Some(Event::CastStarted { spell_id, .. }) = b.events.first() {
            return sim_core::way_spell(*spell_id);
        }
        if let Some((_, slot)) = self.cast_target {
            return hero.equipped_spell(slot);
        }
        let kit = sim_core::class_spells(hero.class?)?;
        // Peer events carry no slot. Only infer it if the resource spend is unique.
        let mut matches = kit.iter().filter(|s| {
            s.damage > 0
                && hero.ap.checked_sub(b.units[i].ap) == Some(s.ap_cost)
                && hero.lp.checked_sub(b.units[i].lp) == Some(s.lp_cost)
        });
        let first = *matches.next()?;
        matches.next().is_none().then_some(first)
    }

    pub(super) fn events(&mut self, prev: &BattleSnapshot, b: &BattleSnapshot) {
        let mut units = prev.units.clone();
        if units.len() != b.units.len() || units.is_empty() || units.len() > self.visual.len() {
            return;
        }
        let mut spell = self.damage_spell(prev, b);
        self.begin_action(prev, b);
        let mut tint = spell.map_or(0, |s| s.element as u8 + 1);
        let mut pulse = super::pulse_caster(prev, b);
        // Every blow pushes away from the body that struck it.
        let mut source = tile(b, units[usize::from(prev.active_unit)].pos);
        for &event in &b.events {
            let (unit, kind, amount) = match event {
                Event::CastStarted { unit, to, spell_id } => {
                    if spell_id == 0
                        && let Some(enemy) = units.get(usize::from(unit))
                    {
                        source = tile(b, enemy.pos);
                        let element = enemy.kind.and_then(sim_core::MobKind::element);
                        tint = element.map_or(0, |e| e as u8 + 1);
                        self.enemy_cast(source, tile(b, to), unit);
                    }
                    continue;
                }
                Event::Moved { unit, to } => {
                    if usize::from(unit) < units.len() {
                        self.walk(b, &mut units, unit, to);
                    }
                    continue;
                }
                Event::Damaged {
                    unit,
                    amount,
                    backstab,
                    flank,
                } => {
                    if units
                        .get(usize::from(unit))
                        .is_some_and(|u| u.team == Team::Ally)
                        && let Some(boss) = pulse.take()
                    {
                        let at = |id: u8| tile(b, units[usize::from(id)].pos);
                        source = at(boss);
                        self.enemy_cast(source, at(unit), boss);
                    }
                    (unit, hit_kind(backstab, flank), amount)
                }
                Event::Shielded { unit, amount } => (unit, Impact::Shield, amount),
                Event::Healed { unit, amount } => (unit, Impact::Heal, amount),
                Event::Teleported { unit, .. } => (unit, Impact::Blink, 0),
                Event::Pushed { unit, .. } => (unit, Impact::Push, 0),
                Event::StatusTick {
                    unit,
                    status,
                    amount,
                } => (unit, tick_kind(status), amount),
                Event::Tackled {
                    unit,
                    ap_lost,
                    mp_lost,
                } => (
                    unit,
                    Impact::Tackled,
                    u32::from(u16::from_be_bytes([ap_lost, mp_lost])),
                ),
                Event::Defeated(unit) => (unit, Impact::Defeated, 0),
            };
            let mut fx = Burst::new(unit, source, kind);
            fx.tint = tint;
            fx.amount = amount;
            // Keep the spell on the wave itself. Collision damage is neutral.
            if kind == Impact::Push {
                self.ground_flashes(prev, b, spell.take());
                tint = 0;
            }
            self.animate_impact(b, &mut units, event, fx, spell);
        }
        self.ground_flashes(prev, b, spell);
        self.enemy_playback = prev.phase == proto::BattlePhase::Active
            && (b.turn != prev.turn || b.active_unit != prev.active_unit)
            && !self.steps.is_empty();
        if b.phase == proto::BattlePhase::Finished && !self.steps.is_empty() {
            self.steps.push(AnimStep::Result);
        }
    }

    fn enemy_cast(&mut self, from: Vec3, to: Vec3, caster: u8) {
        self.steps.push(AnimStep::Cast {
            caster,
            class: None,
            from,
            to,
            second: None,
        });
    }

    fn animate_impact(
        &mut self,
        b: &BattleSnapshot,
        units: &mut [BattleUnitSnapshot],
        event: Event,
        fx: Burst,
        spell: Option<sim_core::ClassSpell>,
    ) {
        let (unit, kind) = (fx.unit, fx.kind);
        let Some(actor) = units.get_mut(usize::from(unit)) else {
            return;
        };
        let from = tile(b, actor.pos);
        if let Event::Teleported { to, .. } | Event::Pushed { to, .. } = event {
            actor.pos = to;
            let to = tile(b, to);
            if kind == Impact::Blink {
                self.burst(Burst {
                    tint: fx.tint,
                    direction: to - from,
                    ..Burst::new(unit, from, Impact::Departure)
                });
                self.steps.push(AnimStep::Blink { unit, from, to });
            } else {
                self.steps.push(AnimStep::Slide { unit, from, to });
            }
        }
        if kind == Impact::Defeated {
            actor.hp = 0;
        }
        let element = if matches!(event, Event::Damaged { .. }) && actor.team == Team::Enemy {
            spell.map_or(0, |sp| impact_style(sp, actor.status.flags))
        } else {
            0
        };
        let heavy = match kind {
            Impact::Backstab | Impact::Defeated => true,
            Impact::Hit | Impact::Flank => fx.amount * 4 >= actor.max_hp,
            _ => false,
        };
        // Until now the position held the source of the blow.
        let pos = tile(b, actor.pos);
        self.burst(Burst {
            pos,
            // Pull and push share one event. The confirmed landing gives
            // the sign, including diagonal casts that slide on one axis.
            direction: if kind == Impact::Push {
                pos - from
            } else {
                from - fx.pos
            },
            element,
            heavy,
            ..fx
        });
    }

    // Health, voice, lens jolt and burst all start on the contact frame.
    fn land(&mut self, b: &BattleSnapshot, mut fx: Burst, late: f32) {
        let pose = &mut self.visual[usize::from(fx.unit)];
        let guard = pose.shield;
        pose.impact(fx.kind, fx.amount);
        fx.absorbed = guard.saturating_sub(pose.shield);
        let voice = match fx.kind {
            Impact::Hit | Impact::Flank | Impact::Backstab | Impact::Poison | Impact::Burn => {
                Some(1)
            }
            Impact::Defeated => Some(2),
            _ => None,
        };
        if fx.heavy {
            let kick = if voice == Some(2) { 0.14 } else { 0.1 };
            self.kick = self.kick.max(kick);
        }
        if let (Some(cue), Some(kind)) = (voice, b.units[usize::from(fx.unit)].kind) {
            self.voices.push((kind as u8, cue));
        }
        fx.age = late;
        self.pending_bursts.push(fx);
    }

    // A faster receipt can overtake a flight. Finish the previous impacts
    // against the old poses so a guard still chimes and counts absorption.
    pub(super) fn finish_contacts(&mut self, b: &BattleSnapshot) {
        for i in 0..self.steps.len() {
            if let AnimStep::Impact(fx) = self.steps[i] {
                self.land(b, fx, 0.);
            }
        }
        self.steps.clear();
    }

    pub(super) fn animate(
        &mut self,
        b: &BattleSnapshot,
        local: kernel::CharId,
        mut dt: f32,
    ) -> (bool, bool) {
        let mut footstep = false;
        let mut cast_started = false;
        for (pose, unit) in self.visual.iter_mut().zip(&b.units) {
            if !matches!(self.steps.first(),Some(AnimStep::Walk{unit:id,..}) if *id==unit.id) {
                pose.stride *= (-18. * dt).exp();
            }
            if pose.cast_age > 0. {
                pose.cast_age += dt;
                if pose.cast_age >= POSE {
                    pose.cast_age = 0.;
                }
            }
            if matches!(self.steps.first(), None | Some(AnimStep::Result)) {
                pose.turn(facing(unit.facing), dt);
            }
        }
        // Carry frame overshoot across boundaries, including all impacts of one cast.
        while let Some(step) = self.steps.first() {
            if let AnimStep::Walk { unit, .. } | AnimStep::Cast { caster: unit, .. } = step {
                self.performer = Some(*unit);
            }
            let duration = step.duration();
            if duration > 0. {
                let used = dt.min(duration - self.elapsed);
                // A public Way already played the wind-up. A standalone
                // teleport has no preceding Cast and sounds at departure.
                if self.elapsed == 0.
                    && used > 0.
                    && (matches!(step, AnimStep::Cast { .. })
                        || self.performer.is_none() && matches!(step, AnimStep::Blink { .. }))
                {
                    if let AnimStep::Cast { caster, .. } = step
                        && let Some(kind) = b.units[usize::from(*caster)].kind
                    {
                        self.voices.push((kind as u8, 0));
                    }
                    cast_started = true;
                }
                self.elapsed += used;
                dt -= used;
                step.sample(&mut self.visual, b, self.elapsed / duration, used);
                if self.elapsed < duration {
                    break;
                }
            }
            self.elapsed = 0.;
            self.changed();
            match self.steps.remove(0) {
                AnimStep::Impact(fx) => self.land(b, fx, dt),
                AnimStep::Walk { unit, .. } if b.units[usize::from(unit)].owner == Some(local) => {
                    footstep = true;
                }
                AnimStep::Result => {
                    self.fanfare =
                        b.victory || b.outcome.is_some() || crate::dungeon::chest_victory(b);
                    self.changed();
                }
                _ => {}
            }
            if self.steps.is_empty() {
                if self.enemy_playback {
                    self.enemy_playback = false;
                    self.changed();
                }
                for (pose, unit) in self.visual.iter_mut().zip(&b.units) {
                    pose.pos = tile(b, unit.pos);
                    pose.hp = unit.hp;
                    pose.shield = unit.shield;
                }
            }
        }
        (footstep, cast_started)
    }
}
