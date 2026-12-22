//! Packs between fights. The leader, its followers and what they are doing all
//! come from fields the snapshot already carries, so nothing is added to it.
use super::{Vec3, ground, position, radians};
use crate::camera::millimeters;
use proto::MobSnapshot;
use sim_core::{Errand, FreeWorldMap as Map, MobKind};
use std::f32::consts::{PI, TAU};

/// Drawn companions of a leader. The rest of a large pack stays implied.
pub const FOLLOWERS: usize = 2;
/// A leader outside combat turns to a hero this close.
const NOTICE_M: f32 = 5.;

/// Slots in the order of the snapshot.
pub type Packs<T> = [T; sim_core::dawnbreak_map::MONSTER_PATROL_ANCHORS.len() + 2];

#[derive(Clone, Copy, Default)]
pub struct PatrolPose {
    pub pos: Vec3,
    pub yaw: f32,
    velocity: Vec3,
    /// Radians through the stride, driven by the ground really covered.
    pub phase: f32,
    /// Walking above zero, feeding below it.
    pub effort: f32,
    /// Head turn relative to the body.
    pub look: f32,
    // World angle from the leader to this follower.
    bearing: f32,
    pub errand: Errand,
}

pub(super) struct Scene {
    pub hero: Vec3,
    pub space: kernel::SpaceId,
    pub tick: u64,
    pub calm: bool,
}

fn walkable(space: kernel::SpaceId, p: Vec3) -> bool {
    Map::surface_at_mm(space, millimeters(p.x), millimeters(p.z)).is_walkable()
}

fn wrap(angle: f32) -> f32 {
    (angle + PI).rem_euclid(TAU) - PI
}

// One slow turn in the given number of ticks. It repeats exactly, so a long
// uptime never costs precision.
fn swing(tick: u64, period: u16, offset: u8) -> f32 {
    let step = u16::try_from(tick % u64::from(period)).unwrap_or_default();
    (TAU * f32::from(step) / f32::from(period) + f32::from(offset)).sin()
}

// Radians of stride per meter. Short legs take more steps.
fn cadence(kind: u8) -> f32 {
    match kind {
        7 => 10.,
        1 | 9 | 10 => 4.8,
        _ => 7.,
    }
}

impl PatrolPose {
    fn at(pos: Vec3, yaw: f32) -> Self {
        Self {
            pos,
            yaw,
            bearing: yaw + PI,
            ..Self::default()
        }
    }

    pub fn trot(&self) -> f32 {
        self.effort.max(0.)
    }

    pub fn feeding(&self) -> f32 {
        (-self.effort).max(0.)
    }

    // A critically damped spring. It turns the 10 Hz steps of the room into a
    // smooth speed and comes to a complete stop.
    fn walk(&mut self, goal: Vec3, stiffness: f32, kind: u8, dt: f32) -> f32 {
        let decay = (-stiffness * dt).exp();
        let gap = self.pos - goal;
        let pull = (self.velocity + gap * stiffness) * dt;
        self.velocity = (self.velocity - pull * stiffness) * decay;
        let next = goal + (gap + pull) * decay;
        self.phase = (self.phase + (next - self.pos).with_y(0.).length() * cadence(kind)) % TAU;
        self.pos = next;
        if self.velocity.length_squared() < 1e-6 && next.distance_squared(goal) < 1e-7 {
            self.velocity = Vec3::ZERO;
            self.pos = goal;
        }
        self.velocity.with_y(0.).length()
    }

    // The straight line to a new place can cross a fence. Slide along it.
    fn hug_ground(&mut self, before: &Self, space: kernel::SpaceId) {
        let Vec3 { x, y, z } = self.pos;
        if walkable(space, self.pos) || !walkable(space, before.pos) {
            return;
        }
        let along_x = Vec3::new(x, y, before.pos.z);
        let along_z = Vec3::new(before.pos.x, y, z);
        if walkable(space, along_x) {
            self.pos = along_x;
            self.velocity.z = 0.;
        } else if walkable(space, along_z) {
            self.pos = along_z;
            self.velocity.x = 0.;
        } else {
            self.pos = before.pos;
            self.phase = before.phase;
            self.velocity = Vec3::ZERO;
        }
    }

    fn settle(&mut self, heading: f32, look: f32, effort: f32, dt: f32) {
        let k = 1. - (-7. * dt).exp();
        self.yaw += wrap(heading - self.yaw) * k;
        self.look += (look - self.look) * k;
        self.effort += (effort - self.effort) * k;
        if effort == 0. && self.effort.abs() < 0.001 {
            self.effort = 0.;
        }
    }

    // Head turn and effort of a standing animal.
    fn pastime(&self, scene: &Scene, id: u8) -> (f32, f32) {
        let look = match self.errand {
            Errand::Look => 0.72 * swing(scene.tick, 70, id),
            Errand::Rest => 0.24 * swing(scene.tick, 110, id),
            _ => 0.,
        };
        let effort = match self.errand {
            Errand::Graze | Errand::Drink => -1.,
            Errand::Sniff => -0.55,
            _ => 0.,
        };
        if scene.calm { (0., 0.) } else { (look, effort) }
    }

    fn lead(&mut self, m: &MobSnapshot, scene: &Scene, dt: f32) {
        let goal = position(m.pos);
        let speed = self.walk(goal, 14., m.kind, dt);
        let walking = speed > 0.12;
        let leader = MobKind::ALL
            .get(usize::from(m.kind))
            .copied()
            .unwrap_or(MobKind::HollowEcho);
        self.errand = sim_core::errand(m.id, leader, scene.space, m.pos, scene.tick);
        let toward = scene.hero - self.pos;
        let noticed = !m.in_combat && toward.length_squared() < NOTICE_M * NOTICE_M;
        let angle = wrap(toward.x.atan2(toward.z) - self.yaw);
        let (look, effort) = if walking || m.in_combat || noticed {
            (0., 0.)
        } else {
            self.pastime(scene, m.id)
        };
        let look = if noticed {
            angle.clamp(-0.9, 0.9)
        } else {
            look
        };
        let heading = if noticed && !walking {
            self.yaw + angle
        } else {
            radians(m.yaw_mrad)
        };
        let effort = if walking {
            (speed / 0.6).min(1.)
        } else {
            effort
        };
        self.settle(heading, look, effort, dt);
    }

    // Trail on one side of the leader's heading. While the leader noses about,
    // drift around it. A follower never stands in water or inside a wall.
    fn follow(&mut self, lead: &Self, m: &MobSnapshot, slot: u8, scene: &Scene, dt: f32) {
        let kind = m.pack.members[usize::from(slot) + 1].kind;
        let side = if slot == 0 { -1. } else { 1. };
        let mut bearing = radians(m.yaw_mrad) + PI + side * 0.8;
        let circling = lead.errand == Errand::Sniff && lead.trot() < 0.2 && !m.in_combat;
        if circling && !scene.calm {
            bearing += 1.1 * swing(scene.tick, 160, m.id);
        }
        let turn = 1.3 * dt;
        self.bearing += wrap(bearing - self.bearing).max(-turn).min(turn);
        // On a narrow quay the usual side may be water. Take the closest open one.
        let place = |angle: f32, reach: f32| {
            let (sin, cos) = (self.bearing + angle).sin_cos();
            let p = lead.pos + Vec3::new(sin, 0., cos) * reach;
            walkable(scene.space, p).then_some(p)
        };
        let reach = [0., 0.8, -0.8, 1.6, -1.6, PI]
            .into_iter()
            .find_map(|a| place(a, 1.45).or_else(|| place(a, 1.1)));
        let fresh = self.pos == Vec3::ZERO || self.pos.distance_squared(lead.pos) > 16.;
        let goal = match reach {
            Some(p) => p,
            None if fresh => lead.pos,
            None => self.pos,
        };
        if fresh {
            *self = Self {
                bearing: self.bearing,
                ..Self::at(goal, radians(m.yaw_mrad))
            };
        }
        let before = *self;
        // A lead of 0.9 m keeps the spring at a trot of 1.8 m/s.
        let ahead = self.pos + (goal - self.pos).clamp_length_max(0.9);
        self.walk(ahead, 4., kind, dt);
        // Step out of the way of a leader that turns around.
        let gap = (self.pos - lead.pos).with_y(0.);
        if gap.length_squared() < 0.49 {
            let aside = gap.normalize_or(Vec3::X) * 0.7;
            self.pos += (aside - gap).clamp_length_max(1.5 * dt);
        }
        self.hug_ground(&before, scene.space);
        let speed = self.velocity.with_y(0.).length();
        self.pos.y = ground(
            scene.space,
            (millimeters(self.pos.x), millimeters(self.pos.z)),
        )
        .y;
        let walking = speed > 0.12;
        let toward = lead.pos - self.pos;
        let heading = if walking {
            self.velocity.x.atan2(self.velocity.z)
        } else {
            toward.x.atan2(toward.z)
        };
        // The second follower keeps watch while the first one eats.
        self.errand = match lead.errand {
            Errand::Graze | Errand::Drink if slot == 1 => Errand::Look,
            Errand::Look => Errand::Sniff,
            other => other,
        };
        let (look, effort) = if walking || m.in_combat {
            (0., 0.)
        } else {
            self.pastime(scene, m.id + slot + 1)
        };
        let effort = if walking {
            (speed / 0.6).min(1.)
        } else {
            effort
        };
        self.settle(heading, look, effort, dt);
    }
}

/// Followers of this encounter that are drawn next to their leader.
pub fn followers(m: &MobSnapshot) -> impl Iterator<Item = (usize, u8)> + '_ {
    let count = usize::from(m.pack.count).saturating_sub(1).min(FOLLOWERS);
    m.pack.members[1..]
        .iter()
        .take(count)
        .map(|p| p.kind)
        .enumerate()
}

/// Advance one display frame. `leads` and `packs` share the snapshot's order.
pub(super) fn advance(
    leads: &mut Packs<PatrolPose>,
    packs: &mut Packs<[PatrolPose; FOLLOWERS]>,
    mobs: &[MobSnapshot],
    scene: &Scene,
    dt: f32,
) {
    for ((lead, pack), m) in leads.iter_mut().zip(packs).zip(mobs) {
        let goal = position(m.pos);
        if lead.pos == Vec3::ZERO || lead.pos.distance_squared(goal) > 2. {
            *lead = PatrolPose::at(goal, radians(m.yaw_mrad));
            *pack = [PatrolPose::default(); FOLLOWERS];
        }
        lead.lead(m, scene, dt);
        for (slot, _) in followers(m) {
            let id = u8::try_from(slot).unwrap_or_default();
            pack[slot].follow(lead, m, id, scene, dt);
        }
    }
}
