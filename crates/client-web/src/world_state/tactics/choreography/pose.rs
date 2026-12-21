//! Smooth the visual pose between accepted battle actions.
use super::{Impact, PI, Vec3};
use sim_core::MobKind;
use std::f32::consts::TAU;

#[derive(Default, Clone, Copy)]
pub struct VisualUnit {
    pub pos: Vec3,
    pub yaw: f32,
    pub stride: f32,
    pub phase: f32,
    pub(super) right_stance: bool,
    pub hop: f32,
    pub tilt: f32,
    pub cast_age: f32,
    pub shrink: f32,
    pub hp: u32,
    pub shield: u32,
}

impl VisualUnit {
    pub(super) fn turn(&mut self, angle: f32, dt: f32) {
        let delta = (angle - self.yaw + PI).rem_euclid(TAU) - PI;
        self.yaw += delta * (1. - (-26. * dt).exp());
    }

    pub(super) fn face(&mut self, delta: Vec3, dt: f32) {
        if delta.x != 0. || delta.z != 0. {
            self.turn(delta.x.atan2(delta.z), dt);
        }
    }

    pub(super) fn walk(&mut self, kind: Option<MobKind>, from: Vec3, to: Vec3, t: f32, dt: f32) {
        self.pos = from.lerp(to, t);
        self.face(to - from, dt);
        // Each cardinal metre ends at the plant that emits the step cue.
        self.stride += (1. - self.stride) * (1. - (-36. * dt).exp());
        self.phase = (f32::from(self.right_stance) + t) * PI;
        if t >= 1. {
            self.right_stance = !self.right_stance;
            self.phase = f32::from(self.right_stance) * PI;
        }
        let lift = (t * PI).sin();
        (self.hop, self.tilt) = match kind {
            Some(
                MobKind::BellHound | MobKind::BellPup | MobKind::WildBellHound | MobKind::Briarback,
            ) => (0.155 * lift, -0.17 * (TAU * t).sin()),
            Some(MobKind::ChalkBeetle | MobKind::Latchback) => {
                (0.046 * lift, 0.095 * lift * self.phase.sin())
            }
            Some(MobKind::TideSentinel | MobKind::CloisterSentinel) => {
                (0.08 * lift, 0.25 * lift * self.phase.sin())
            }
            Some(_) => (0.14 * lift, 0.38 * lift * (2. * self.phase).sin()),
            None => (0., 0.),
        };
    }

    pub fn lunge(self) -> f32 {
        if self.cast_age > 0. {
            0.26 * (PI * (self.cast_age / 0.32).min(1.)).sin()
        } else {
            0.
        }
    }

    pub(super) fn impact(&mut self, kind: Impact, amount: u32) {
        match kind {
            Impact::Hit | Impact::Flank | Impact::Backstab | Impact::Burn | Impact::Poison => {
                self.hp = self.hp.saturating_sub(amount.saturating_sub(self.shield));
                self.shield = self.shield.saturating_sub(amount);
            }
            Impact::Heal => self.hp = self.hp.saturating_add(amount),
            Impact::Shield => self.shield = self.shield.saturating_add(amount),
            Impact::Defeated => self.hp = 0,
            Impact::Blink
            | Impact::Push
            | Impact::Departure
            | Impact::Area
            | Impact::Rooted
            | Impact::Tackled => {}
        }
    }
}
