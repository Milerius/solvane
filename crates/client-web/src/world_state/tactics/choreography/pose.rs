//! Smooth the visual pose between accepted battle actions.
use super::{Impact, RELEASE, Vec3};
use sim_core::MobKind;
use std::f32::consts::{PI, TAU};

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
        self.yaw += delta * (1. - (-18. * dt).exp());
    }

    pub(super) fn face(&mut self, delta: Vec3, dt: f32) {
        if delta.x != 0. || delta.z != 0. {
            self.turn(delta.x.atan2(delta.z), dt);
        }
    }

    /// `ends` marks the first and last tile of a path, which ease from and to rest.
    pub(super) fn walk(
        &mut self,
        kind: Option<MobKind>,
        [from, to]: [Vec3; 2],
        ends: [bool; 2],
        t: f32,
        dt: f32,
    ) {
        // The eased tiles last 1.25 times longer and join at full speed.
        let start = |t: f32| t * t * (1.75 - 0.75 * t);
        let t = match ends {
            [true, true] => t * t * (3. - 2. * t),
            [true, false] => start(t),
            [false, true] => 1. - start(1. - t),
            _ => t,
        };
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
        let ease = |x: f32| {
            let x = x.clamp(0., 1.);
            x * x * (3. - 2. * x)
        };
        let age = self.cast_age;
        // Gather backwards, drive through the release, then settle.
        0.38 * ease((age - RELEASE) / 0.07)
            - 0.10 * ease(age / 0.12)
            - 0.28 * ease((age - RELEASE - 0.08) / 0.20)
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
