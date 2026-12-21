//! Play one accepted action at a time. Never use presentation state to validate input.
use super::{Burst, Event, Impact, Tactics, facing, tile};
use bevy_math::Vec3;
use kernel::{CellCoord as Cell, ClassId, Team};
use proto::{BattleSnapshot, BattleUnitSnapshot};
use sim_core::find_battle_path;
use std::f32::consts::PI;

const CAST: f32 = 0.22;
const SEGMENT: f32 = 0.16;

mod pose;
pub use pose::VisualUnit;

pub(super) enum AnimStep {
    Walk {
        unit: u8,
        from: Vec3,
        to: Vec3,
    },
    Cast {
        caster: u8,
        class: Option<ClassId>,
        from: Vec3,
        to: Vec3,
        second: Option<Vec3>,
    },
    Slide {
        unit: u8,
        from: Vec3,
        to: Vec3,
    },
    Blink {
        unit: u8,
        from: Vec3,
        to: Vec3,
    },
    Impact(Burst),
    Result,
}

impl AnimStep {
    fn duration(&self) -> f32 {
        match self {
            Self::Walk { .. } => SEGMENT,
            Self::Cast { .. } => CAST,
            Self::Slide { .. } => 0.20,
            Self::Blink { .. } => 0.26,
            Self::Impact(_) => 0.,
            Self::Result => 0.45,
        }
    }

    fn sample(&self, poses: &mut [VisualUnit; 8], b: &BattleSnapshot, t: f32, dt: f32) {
        match *self {
            Self::Walk { unit, from, to } => {
                let i = usize::from(unit);
                poses[i].walk(b.units[i].kind, from, to, t, dt);
            }
            Self::Cast {
                caster, from, to, ..
            } => {
                let pose = &mut poses[usize::from(caster)];
                pose.face(to - from, dt);
                pose.cast_age = t * CAST;
            }
            Self::Slide { unit, from, to } => {
                let pose = &mut poses[usize::from(unit)];
                pose.pos = from.lerp(to, t * (2. - t));
                pose.hop = 0.10 * (t * PI).sin();
                pose.tilt = -0.23 * (t * PI).sin();
            }
            Self::Blink { unit, from, to } => {
                let pose = &mut poses[usize::from(unit)];
                pose.pos = if t < 0.5 { from } else { to };
                pose.shrink = (t.min(1. - t) * 2.8).clamp(0., 1.);
                pose.face(to - from, dt);
            }
            Self::Impact(_) | Self::Result => {}
        }
    }
}

pub struct Projectile {
    pub from: Vec3,
    pub to: Vec3,
    pub progress: f32,
    pub class: Option<ClassId>,
}

// center.w carries the silhouette and reaction tier to the impact shader.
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
    pub fn projectiles(&self) -> impl Iterator<Item = Projectile> {
        let mut shots = [None, None];
        if let Some(AnimStep::Cast {
            class,
            from,
            to,
            second,
            ..
        }) = self.steps.first()
        {
            for (shot, pos) in shots
                .iter_mut()
                .zip([Some(*to), *second].into_iter().flatten())
            {
                *shot = Some(Projectile {
                    from: *from + Vec3::Y * 0.95,
                    to: pos + Vec3::Y * 0.80,
                    progress: self.elapsed / CAST,
                    class: *class,
                });
            }
        }
        shots.into_iter().flatten()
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
        for p in path {
            self.steps.push(AnimStep::Walk {
                unit,
                from: tile(b, from),
                to: tile(b, p),
            });
            from = p;
        }
        units[i].pos = to;
    }

    fn burst(
        &mut self,
        unit: u8,
        pos: Vec3,
        kind: Impact,
        amount: u32,
        direction: Vec3,
        element: u8,
    ) {
        self.steps.push(AnimStep::Impact(Burst {
            unit,
            pos,
            kind,
            amount,
            direction,
            element,
            age: 0.,
        }));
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
            .or_else(|| self.cast_target.map(|(p, _)| tile(b, p)))
            .unwrap_or(from);
        self.steps.push(AnimStep::Cast {
            caster,
            class: hero.class,
            from,
            to,
            second: victims.next(),
        });
        if b.events.is_empty() {
            self.burst(caster, to, Impact::Area, 0, Vec3::ZERO, 0);
        }
    }

    fn begin_action(&mut self, prev: &BattleSnapshot, b: &BattleSnapshot) {
        if b.phase == proto::BattlePhase::Placement {
            for (old, new) in prev.units.iter().zip(&b.units) {
                if new.team == Team::Ally && old.pos != new.pos {
                    self.steps.push(AnimStep::Walk {
                        unit: new.id,
                        from: tile(prev, old.pos),
                        to: tile(b, new.pos),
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
            Some(Event::CastStarted { .. } | Event::Shielded { .. } | Event::Healed { .. }) => true,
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
        self.begin_action(prev, b);
        let mut spell = self.damage_spell(prev, b);
        let mut attackers = super::attackers(prev, b);
        let hero = tile(b, units[usize::from(prev.active_unit)].pos);
        for &event in &b.events {
            let (unit, kind, amount) = match event {
                Event::CastStarted { .. } => continue,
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
                        && let Some(enemy) = attackers.next()
                    {
                        self.steps.push(AnimStep::Cast {
                            caster: enemy.id,
                            class: None,
                            from: tile(b, units[usize::from(enemy.id)].pos),
                            to: tile(b, units[usize::from(unit)].pos),
                            second: None,
                        });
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
                } => (
                    unit,
                    match status {
                        0 => Impact::Burn,
                        1 => Impact::Poison,
                        _ => Impact::Rooted,
                    },
                    amount,
                ),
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
            // Push collisions are a separate, non-elemental damage event.
            if kind == Impact::Push {
                spell = None;
            }
            self.animate_impact(b, &mut units, event, (unit, kind, amount), hero, spell);
        }
        self.enemy_playback = prev.phase == proto::BattlePhase::Active
            && (b.turn != prev.turn || b.active_unit != prev.active_unit)
            && !self.steps.is_empty();
        if b.phase == proto::BattlePhase::Finished && !self.steps.is_empty() {
            self.steps.push(AnimStep::Result);
        }
    }

    fn animate_impact(
        &mut self,
        b: &BattleSnapshot,
        units: &mut [BattleUnitSnapshot],
        event: Event,
        (unit, kind, amount): (u8, Impact, u32),
        hero: Vec3,
        spell: Option<sim_core::ClassSpell>,
    ) {
        let Some(actor) = units.get_mut(usize::from(unit)) else {
            return;
        };
        let from = tile(b, actor.pos);
        if let Event::Teleported { to, .. } | Event::Pushed { to, .. } = event {
            actor.pos = to;
            let to = tile(b, to);
            if kind == Impact::Blink {
                self.burst(unit, from, Impact::Departure, 0, Vec3::ZERO, 0);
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
        self.burst(unit, tile(b, actor.pos), kind, amount, from - hero, element);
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
                if pose.cast_age >= 0.38 {
                    pose.cast_age = 0.;
                }
            }
            if matches!(self.steps.first(), None | Some(AnimStep::Result)) {
                pose.turn(facing(unit.facing), dt);
            }
        }
        // Carry frame overshoot across boundaries, including all impacts of one cast.
        while let Some(step) = self.steps.first() {
            let duration = step.duration();
            if duration > 0. {
                let used = dt.min(duration - self.elapsed);
                if self.elapsed == 0.
                    && used > 0.
                    && matches!(step, AnimStep::Cast { .. } | AnimStep::Blink { .. })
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
                AnimStep::Impact(mut fx) => {
                    self.visual[usize::from(fx.unit)].impact(fx.kind, fx.amount);
                    if let Some(kind) = b.units[usize::from(fx.unit)].kind {
                        match fx.kind {
                            Impact::Hit
                            | Impact::Flank
                            | Impact::Backstab
                            | Impact::Poison
                            | Impact::Burn => self.voices.push((kind as u8, 1)),
                            Impact::Defeated => self.voices.push((kind as u8, 2)),
                            _ => {}
                        }
                    }
                    fx.age = dt;
                    self.pending_bursts.push(fx);
                }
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
