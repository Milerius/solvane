//! Body language derived from accepted poses and burst ages. It holds no state,
//! so a snapshot that resets every pose cannot interrupt a recoil or a fall.
//! Both renderers read the same matrices and bone palettes.
use super::{AnimStep, BattleSnapshot, Cell, Impact, Tactics, Vec3, tile};
use bevy_math::Mat4;
use sim_core::MobKind;
use std::f32::consts::PI;

const RECOIL: f32 = 0.32;
const FALL: f32 = 0.6;

#[derive(Clone, Copy, Default)]
pub struct Life {
    /// One below 30 percent of maximum health.
    pub wounded: f32,
    /// One for the fighter whose action is on screen.
    pub acting: f32,
    /// Metres along the direction of the newest hit.
    pub recoil: Vec3,
    /// Zero standing, one on the ground.
    pub fall: f32,
    /// The fall has ended. Nothing remains to draw.
    pub gone: bool,
}

impl Tactics {
    pub fn life(&self, b: &BattleSnapshot, id: u8) -> Life {
        let i = usize::from(id);
        let (Some(u), Some(pose)) = (b.units.get(i), self.visual.get(i)) else {
            return Life::default();
        };
        let mut life = Life {
            wounded: f32::from(pose.hp * 10 < u.max_hp * 3),
            acting: f32::from(b.turn > 0 && self.displayed_actor(b.active_unit) == id),
            gone: pose.hp == 0,
            ..Life::default()
        };
        for fx in self
            .bursts
            .iter()
            .chain(&self.pending_bursts)
            .filter(|fx| fx.unit == id && fx.age >= 0.)
        {
            match fx.kind {
                Impact::Defeated if life.gone => {
                    life.fall = (fx.age / FALL).min(1.);
                    life.gone = fx.age >= FALL;
                }
                Impact::Hit | Impact::Flank | Impact::Backstab if fx.age < RECOIL => {
                    let part = fx.amount.saturating_mul(100) / u.max_hp.max(1);
                    let push = if part < 10 {
                        0.05
                    } else if part < 25 {
                        0.10
                    } else {
                        0.16
                    };
                    let k = fx.age / RECOIL;
                    life.recoil =
                        fx.direction.normalize_or_zero() * push * (PI * k).sin() * (1. - k);
                }
                _ => {}
            }
        }
        life
    }

    /// Point of interest of the accepted action on screen.
    pub fn focus(&self, b: &BattleSnapshot) -> Vec3 {
        let unit = match self.steps.first() {
            Some(AnimStep::Cast { from, to, .. }) => return from.midpoint(*to),
            Some(AnimStep::Impact(fx)) => return fx.pos,
            Some(AnimStep::Slide { unit, .. }) => *unit,
            _ if b.phase == proto::BattlePhase::Active => self.displayed_actor(b.active_unit),
            _ => {
                let center = tile(b, Cell::new(6, 6));
                return self.bursts.last().map_or(center, |fx| fx.pos);
            }
        };
        self.visual[usize::from(unit) & 7].pos
    }
}

/// Breath depth and rate, side sway, float, then the fall: pitch, roll, sink
/// and how much of the body fades into the ground.
const fn temper(kind: MobKind) -> [f32; 8] {
    use MobKind::{
        BelfryEcho, BellArchon, BellHound, BellPup, Briarback, BronzeSentinel, ChalkBeetle,
        CloisterSentinel, HollowEcho, Latchback, TideSentinel, WildBellHound,
    };
    match kind {
        BellHound | BellPup | WildBellHound | Briarback => [0.020, 2.6, 0.022, 0., 0., 1.4, 0., 0.],
        ChalkBeetle | Latchback => [0.014, 3.6, 0.012, 0., 0., 2.9, 0.35, 0.],
        TideSentinel | CloisterSentinel | BronzeSentinel => {
            [0.006, 1.3, 0.034, 0., -1.4, 0., 0., 0.]
        }
        BellArchon | BelfryEcho | HollowEcho => [0.008, 1.1, 0.042, 0., -0.5, 0.3, -0.9, 0.3],
        // Wisps, sprouts, the lurker and the stalker hover on their own light.
        _ => [0.018, 2.0, 0.030, 0.05, 0., 0.5, 0.4, 0.9],
    }
}

impl Life {
    /// Local body transform of a rigid monster. A frozen clock keeps every
    /// informative pose and removes the idle motion.
    pub fn body(self, kind: MobKind, t: f32, id: u8) -> Mat4 {
        let [breath, rate, sway, float, pitch, roll, sink, shrink] = temper(kind);
        let fall = self.fall * self.fall;
        let alive = 1. - fall;
        let beat = if t == 0. {
            0.
        } else {
            (t * rate * (1. + 0.5 * self.wounded) + f32::from(id) * 1.7).sin()
        };
        let swell = breath * (1. + 0.8 * self.acting) * beat * alive - 0.10 * self.wounded;
        let flinch = self.recoil.length() * 1.8;
        let up = float * (1. + beat) * alive + sink * fall;
        Mat4::from_translation(Vec3::Y * up)
            * Mat4::from_rotation_z(sway * beat * alive + roll * fall)
            * Mat4::from_rotation_x(0.10 * self.wounded * alive - flinch + pitch * fall)
            * Mat4::from_scale(
                Vec3::new(1. - 0.5 * swell, 1. + swell, 1. - 0.5 * swell) * (1. - shrink * fall),
            )
    }
}
