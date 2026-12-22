//! One accepted action is a short queue of timed steps.
use super::{BattleSnapshot, Burst, Impact, VisualUnit};
use bevy_math::Vec3;
use kernel::ClassId;
use std::f32::consts::PI;

/// The body gathers for this long before the projectile leaves the hand.
pub const RELEASE: f32 = 0.16;
/// The whole pose, from the first gather to rest.
pub(super) const POSE: f32 = 0.46;
const SEGMENT: f32 = 0.16;
/// Automatic fighters act faster, so an enemy round stays short.
const HASTE: f32 = 0.7;

pub enum AnimStep {
    Walk {
        unit: u8,
        from: Vec3,
        to: Vec3,
        ends: [bool; 2],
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
    // Hit-stop. Bursts keep their own clocks, only the next motion waits.
    Pause(f32),
    Result,
}

// Longer shots fly longer, between 0.14 and 0.22 seconds.
pub(super) fn flight(from: Vec3, to: Vec3) -> f32 {
    (0.12 + 0.0125 * from.distance(to)).clamp(0.14, 0.22)
}

// All impacts of one cast land together. The pause follows the last of them.
pub(super) fn hit_stop(steps: Vec<AnimStep>) -> Vec<AnimStep> {
    let mut out = Vec::with_capacity(steps.len() + 4);
    let mut rest = 0_f32;
    let mut cast = false;
    for step in steps {
        match &step {
            AnimStep::Impact(fx) if cast => {
                rest = rest.max(match fx.kind {
                    Impact::Hit | Impact::Flank => 0.05,
                    Impact::Backstab | Impact::Defeated => 0.08,
                    _ => 0.,
                });
            }
            _ => {
                if rest > 0. {
                    out.push(AnimStep::Pause(rest));
                }
                rest = 0.;
                cast = matches!(step, AnimStep::Cast { .. });
            }
        }
        out.push(step);
    }
    if rest > 0. {
        out.push(AnimStep::Pause(rest));
    }
    out
}

impl AnimStep {
    pub(super) fn duration(&self) -> f32 {
        match self {
            Self::Walk { ends, .. } => SEGMENT * if ends[0] || ends[1] { 1.25 } else { 1. },
            Self::Cast {
                class, from, to, ..
            } => (RELEASE + flight(*from, *to)) * if class.is_some() { 1. } else { HASTE },
            Self::Slide { .. } => 0.20,
            Self::Blink { .. } => 0.26,
            Self::Impact(_) => 0.,
            Self::Pause(rest) => *rest,
            Self::Result => 0.45,
        }
    }

    pub(super) fn sample(&self, poses: &mut [VisualUnit; 8], b: &BattleSnapshot, t: f32, dt: f32) {
        match *self {
            Self::Walk {
                unit,
                from,
                to,
                ends,
            } => {
                let i = usize::from(unit);
                poses[i].walk(b.units[i].kind, [from, to], ends, t, dt);
            }
            Self::Cast {
                caster, from, to, ..
            } => {
                let pose = &mut poses[usize::from(caster)];
                pose.face(to - from, dt);
                pose.cast_age = t * (RELEASE + flight(from, to));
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
            Self::Impact(_) | Self::Pause(_) | Self::Result => {}
        }
    }
}
