//! Other players and bots, replayed slightly behind the server.
//!
//! Each peer owns its playback window. A frame can leave a pose out while
//! the reliable lane changes the view, so one shared 100 ms window froze a
//! walker in mid stride and then crammed the missing ground into one tick.
use super::{
    ActiveZoneState, CharId, ClassId, GaitState, InterpolatedPose, Peer, position, radians,
};
use bevy_ecs::prelude::*;

const TICK: f32 = 0.1;
/// One spare tick hides a single late or missing pose completely.
const SPARE: f32 = 0.1;
/// A longer gap is caught up at speed within this time.
const CATCH_UP: f32 = 0.35;
/// Nobody covers this in one gap on foot, on a mount or aboard.
const TELEPORT_M: f32 = 12.;
const STANDING_M: f32 = 0.001;
const STANDING_S: f32 = 0.15;

#[derive(Component, PartialEq)]
pub(in super::super) struct RemotePeer {
    pub(in super::super) char_id: CharId,
    pub(super) name: String,
    pub(super) class: ClassId,
    pub(super) appearance: [u8; 12],
    pub(super) equipment: [u8; 4],
    pub(super) ride: kernel::mount::Ride,
    pub(super) regalia: kernel::regalia::Regalia,
}

impl RemotePeer {
    pub(super) fn new(peer: Peer) -> Self {
        Self {
            char_id: peer.char_id,
            class: peer.class,
            name: peer.name,
            appearance: peer.appearance,
            equipment: peer.equipment,
            ride: peer.ride,
            regalia: peer.regalia,
        }
    }

    pub(super) fn sync(
        mut remote: Mut<Self>,
        peer: Peer,
        mut pose: Mut<InterpolatedPose>,
        mut gait: Mut<GaitState>,
        reset: bool,
        steps: u16,
    ) {
        let goal = position(peer.pos);
        let snap = reset
            || pose.aboard != peer.aboard_skiff
            || goal.distance_squared(pose.pos) > TELEPORT_M * TELEPORT_M;
        if snap {
            pose.pos = goal;
            pose.from = goal;
            pose.goal = goal;
            pose.window = 0.;
            pose.still = 0.;
            pose.held = 0;
            pose.yaw = radians(peer.yaw_mrad);
            pose.heading = peer.yaw_mrad;
            pose.aboard = peer.aboard_skiff;
            *gait = GaitState::default();
        } else if goal != pose.goal {
            // Ticks this displacement took. A walker without news has kept
            // walking. Somebody at rest set off within the last snapshot.
            let ticks = if gait.walking {
                pose.held.saturating_add(steps)
            } else {
                steps
            };
            // A 100 ms tick covers 0.26 m walking or 0.44 m running.
            let run =
                (goal - pose.goal).with_y(0.).length_squared() > (0.35 * f32::from(ticks)).powi(2);
            if gait.run != run {
                gait.run = run;
            }
            // Continue from the drawn position. In steady motion the spare
            // tick converges on the exact ground speed.
            pose.from = pose.pos;
            pose.goal = goal;
            pose.age = 0.;
            pose.window = (TICK * f32::from(ticks) + SPARE).min(CATCH_UP);
            pose.held = 0;
        } else if peer.moving && gait.walking {
            pose.held = pose.held.saturating_add(steps);
        }
        if pose.heading != peer.yaw_mrad {
            pose.heading = peer.yaw_mrad;
        }
        if gait.walking != peer.moving {
            gait.walking = peer.moving;
        }
        remote.set_if_neq(Self::new(peer));
    }

    pub(super) fn advance(
        &self,
        pose: &mut InterpolatedPose,
        gait: &mut GaitState,
        zone: &ActiveZoneState,
        seat: &mut usize,
        dt: f32,
    ) {
        if let Some((_, age)) = &mut pose.wave {
            *age += dt;
        }
        if pose.aboard {
            pose.pos = zone.skiff.passenger(*seat);
            *seat += 1;
            pose.yaw = zone.skiff.yaw;
            *gait = GaitState::default();
            return;
        }
        pose.age += dt;
        let next = if pose.age < pose.window {
            pose.from.lerp(pose.goal, pose.age / pose.window)
        } else {
            pose.goal
        };
        let mut travel = (next - pose.pos).with_y(0.).length();
        pose.pos = next;
        if travel >= STANDING_M {
            pose.still = 0.;
        } else {
            pose.still += dt;
            travel = 0.;
        }
        let (stride, phase) = (gait.stride, gait.phase);
        gait.animate(
            dt,
            travel,
            &mut pose.yaw,
            pose.heading,
            self.appearance[1] == 1,
        );
        // Hold the pose over a brief gap. After that the feet come to rest,
        // whatever the last flag said, and nobody walks on the spot.
        if gait.walking && pose.still > 0. && pose.still <= STANDING_S {
            gait.stride = stride;
            gait.phase = phase;
        }
    }
}
