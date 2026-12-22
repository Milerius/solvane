//! Directly owned browser prediction. No ECS world or scheduler is linked into this path.

use super::{
    Actor, CharId, ClassId, Locomotion, RUN_MM_S, SpaceMembership, Travel, WorldPeerState,
    WorldTransform, gait_speed, validate_player_appearance,
};

use kernel::mount::Ride;

/// A local peer with unacknowledged movement input. Never stored on room entities.
#[derive(Debug)]
pub struct FreePlayer {
    peer: WorldPeerState,
    paths: super::PathScratch,
    /// Predicted horizontal speed.
    pub speed_mm_s: u16,
    /// Running gait.
    pub sprint: bool,
    /// Remaining route.
    pub waypoints: Vec<(u16, u16)>,
    /// Signed horizontal steering.
    pub steer_x: i8,
    /// Signed depth steering.
    pub steer_z: i8,
}

impl std::ops::Deref for FreePlayer {
    type Target = WorldPeerState;
    fn deref(&self) -> &Self::Target {
        &self.peer
    }
}

impl std::ops::DerefMut for FreePlayer {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.peer
    }
}

impl From<&FreePlayer> for WorldPeerState {
    fn from(player: &FreePlayer) -> Self {
        player.peer.clone()
    }
}

impl FreePlayer {
    /// Begin local prediction before a character ID has been assigned.
    pub fn predicted(
        name: String,
        appearance: [u8; 12],
        equipment: [u8; 4],
    ) -> Result<Self, &'static str> {
        validate_player_appearance(appearance, Some(&name))?;
        let actor = Actor::at_spawn(CharId(0), name, appearance, Some(equipment));
        Ok(Self {
            peer: actor.peer(),
            paths: super::PathScratch::default(),
            speed_mm_s: RUN_MM_S,
            sprint: true,
            waypoints: vec![],
            steer_x: 0,
            steer_z: 0,
        })
    }

    // Borrow the same movement implementation as room entities without copying a route.
    fn with_travel<T>(&mut self, f: impl FnOnce(&mut Travel<'_>) -> T) -> T {
        let mut zone = SpaceMembership {
            space: self.space,
            region: self.region,
            attuned_mask: self.attuned_mask,
            return_exterior_pos: self.pos,
        };
        let mut pose = WorldTransform {
            pos: self.pos,
            yaw_mrad: self.yaw_mrad,
            surface: self.surface,
        };
        let mut gait = Locomotion {
            aboard_skiff: self.aboard_skiff,
            moving: self.moving,
            speed_mm_s: self.speed_mm_s,
            ride: self.ride,
            sprint: self.sprint,
            waypoints: std::mem::take(&mut self.waypoints),
            steer_x: self.steer_x,
            steer_z: self.steer_z,
            pending_steer: None,
        };
        let value = f(&mut Travel {
            zone: &mut zone,
            pose: &mut pose,
            gait: &mut gait,
        });
        self.region = zone.region;
        self.attuned_mask = zone.attuned_mask;
        self.pos = pose.pos;
        self.yaw_mrad = pose.yaw_mrad;
        self.surface = pose.surface;
        self.moving = gait.moving;
        self.waypoints = gait.waypoints;
        self.steer_x = gait.steer_x;
        self.steer_z = gait.steer_z;
        value
    }

    /// Simulate one grounded step. The server alone assigns skiff seats.
    pub fn step_on_foot(&mut self, dt_ms: u16) {
        if !self.aboard_skiff {
            self.with_travel(|travel| travel.step_on_foot(dt_ms));
        }
    }

    /// Replace steering with a validated route.
    pub fn destination(&mut self, x_mm: i32, z_mm: i32) -> Result<Vec<(i32, i32)>, &'static str> {
        let mut paths = std::mem::take(&mut self.paths);
        let route = self.with_travel(|travel| {
            travel.gait.route(
                travel.zone.space,
                travel.pose.pos,
                (x_mm, z_mm),
                &mut paths,
                true,
            )
        });
        self.paths = paths;
        route
    }

    /// Cancel the route and steer on foot.
    pub fn steer(&mut self, dir_x: i8, dir_z: i8) {
        self.with_travel(|travel| travel.gait.steer(dir_x, dir_z));
    }

    /// Set gait without interrupting the route.
    pub fn set_run_mode(&mut self, sprint: bool) {
        self.sprint = sprint;
        self.speed_mm_s = gait_speed(sprint, self.ride);
    }

    /// Adopt the authoritative saddle. Only the server mounts a hero.
    pub fn set_ride(&mut self, ride: Ride) {
        self.ride = ride;
        self.set_run_mode(self.sprint);
    }

    /// Change Order without resetting travel.
    pub fn switch_class(&mut self, class: ClassId) {
        if class.playable() && self.class != class {
            self.class = class;
            self.appearance[0] = class.0;
            self.equipment = kernel::dye_catalog::default_equipment(class).to_bytes();
        }
    }
}
