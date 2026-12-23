//! Orbit and projection share the same basis as steering and pointer picking.

use bevy_math::{Mat4, Vec2, Vec3, Vec4};
use kernel::SpaceId;
use sim_core::FreeWorldMap as Map;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

// Center the adult silhouettes between their boots and the tallest antlers.
pub const FIT_HEIGHT: f32 = 0.86;
const FIT_PITCH: f32 = 0.19;
const STUDIO_FAR: f32 = 5.2;
/// How far the title screen looks from the falls towards the plaza.
const BACKDROP_M: f32 = 6.75;
/// Beyond the interest radius the camera cuts instead of flying over the map.
const CUT_M: f32 = 24.;
/// Steady fight pitch, about 44.7 degrees.
const ARENA_PITCH: f32 = 0.78;
const SHOULDER: f32 = 0.44;

mod fight;
pub use fight::Shot;

#[derive(Default)]
struct Cinematic {
    actor: u8,
    feet: Option<Vec3>,
    remaining: f32,
    mouth: f32,
    flying: bool,
    track: fight::Track,
}

impl Cinematic {
    // Fraction of the remaining arc to travel. This samples the same quintic
    // at 30 and 144 Hz, without storing a second camera or easing twice.
    fn blend(&mut self, dt: f32) -> f32 {
        if self.remaining <= 0. {
            return 1. - (-8. * dt).exp();
        }
        let duration = if self.feet.is_some() { 0.45 } else { 0.30 };
        let curve = |x: f32| {
            let t = x / duration;
            t * t * t * (10. + t * (6. * t - 15.))
        };
        let last = curve(self.remaining);
        self.remaining = (self.remaining - dt).max(0.);
        1. - curve(self.remaining) / last
    }
}

// Deployment is immutable across placement edits. Active reconnects use the
// leader's fixed opening tile instead of following moving or defeated enemies.
pub fn battle_yaw(b: &proto::BattleSnapshot) -> f32 {
    let point = |p: kernel::CellCoord| Vec2::new(f32::from(p.x), f32::from(p.y));
    let delta = (b.placement_slots.map(point).into_iter().sum::<Vec2>()
        - b.red_slots.map(point).into_iter().sum::<Vec2>())
        / 6.;
    // Snap to eighth-turn diagonals, retaining a half-step bevel on axial approaches.
    let angle = delta.x.atan2(delta.y);
    let axis = (angle / FRAC_PI_2).round() * FRAC_PI_2;
    let bevel = (angle - axis) / FRAC_PI_4;
    axis + FRAC_PI_4 * (if bevel.abs() < 0.75 { 0.5_f32 } else { 1. }).copysign(bevel)
}

#[derive(bevy_ecs::prelude::Resource)]
pub struct Camera {
    pub target: Vec3,
    pub yaw: f32,
    pitch: f32,
    distance: f32,
    target_yaw: f32,
    home: SpaceId,
    target_pitch: f32,
    target_distance: f32,
    // The player's own yaw, pitch and distance, saved for the length of a fight.
    exploration: Option<[f32; 3]>,
    opening: f32,
    return_view: Option<[f32; 3]>,
    offset: Vec2,
    target_offset: Vec2,
    shot: Cinematic,
}

impl Camera {
    pub fn new(target: Vec3) -> Self {
        let yaw = crate::zone_view::yaw(crate::zone_view::MAINLAND);
        let pitch = 35.3_f32.to_radians();
        Self {
            target,
            yaw,
            home: crate::zone_view::MAINLAND,
            pitch,
            distance: 15.5,
            target_yaw: yaw,
            target_pitch: pitch,
            target_distance: 15.5,
            exploration: None,
            opening: 0.,
            return_view: None,
            offset: Vec2::ZERO,
            target_offset: Vec2::ZERO,
            shot: Cinematic::default(),
        }
    }

    fn home_pitch(&self) -> f32 {
        if crate::zone_view::interior(self.home) {
            44_f32.to_radians()
        } else {
            35.3_f32.to_radians()
        }
    }

    /// The hall opens toward the table. Restore the outdoor frame on exit.
    pub fn frame_spawn(&mut self, space: SpaceId, pos: kernel::WorldPos) {
        let door = crate::zone_view::interior(space) || crate::zone_view::interior(self.home);
        self.home = space;
        if self.exploration.is_none()
            && (door || pos == crate::zone_view::descriptor(space).default_spawn)
        {
            self.yaw = crate::zone_view::yaw(space);
            self.target_yaw = self.yaw;
            if door {
                self.pitch = self.home_pitch();
                self.target_pitch = self.pitch;
            }
        }
    }

    pub fn follow(&mut self, target: Vec3, dt: f32) {
        if self.shot.flying {
            return;
        }
        let k = self.shot.blend(dt);
        let target = self.shot.feet.map_or(target, |feet| {
            let eye = match self.shot.actor {
                4 => 1.397,
                20 => 1.294,
                21 => 1.443,
                _ => 1.348,
            };
            feet + Vec3::Y * eye
        });
        if self.target.distance(target) > CUT_M {
            self.target = target;
        }
        self.target = self.target.lerp(target, k);
        self.ease(k);
        // A high orbit brings the tip of a forward-pointing staff toward the eye.
        let mut distance = self.target_distance;
        if self.return_view.is_some() {
            distance *= 1. + 0.12 * (self.target_pitch - FIT_PITCH).max(0.);
        }
        self.distance += (distance - self.distance) * k;
    }

    fn ease(&mut self, k: f32) {
        self.offset = self.offset.lerp(self.target_offset, k);
        self.yaw += (self.target_yaw - self.yaw) * k;
        self.pitch += (self.target_pitch - self.pitch) * k;
    }

    /// Circle the plaza and falls, limiting jumps when a hidden tab resumes.
    pub fn backdrop_orbit(&mut self, elapsed: f32) {
        let plaza = crate::world_state::position(sim_core::SPAWN_POS);
        let falls = crate::world_state::position(sim_core::WATERFALL_POS);
        // A distant spawn point only sets the direction.
        let aside = (plaza - falls).clamp_length_max(BACKDROP_M);
        self.target = falls + aside * 0.5 + Vec3::Y * 0.3;
        self.yaw = (self.yaw + elapsed.clamp(0., 0.1) * 0.032) % TAU;
        self.pitch = 32_f32.to_radians();
        self.distance = 24.5;
        self.offset = Vec2::ZERO;
    }

    pub fn studio_fit(&mut self, x: f32, aspect: f32, empty: bool) {
        if self.return_view.is_none() {
            self.target_yaw = self.yaw;
            self.fit(0., Vec2::new(x, 0.), aspect);
            self.target_distance = self.target_distance.min(STUDIO_FAR);
        }
        self.target_offset.x = x;
        self.target_pitch = if empty { 0.55 } else { FIT_PITCH };
    }

    pub fn studio_zoom(&mut self, delta: f32) {
        self.target_distance = (self.target_distance + delta * 0.35).clamp(2.4, STUDIO_FAR);
    }

    pub fn studio_follow(&mut self, pos: Vec3, dt: f32, empty: bool) {
        // Raise the focus towards the face as the camera moves in.
        let height = if empty {
            0.1
        } else {
            FIT_HEIGHT + (4. - self.target_distance).max(0.) * 0.3
        };
        self.follow(pos + Vec3::Y * height, dt);
    }

    pub fn resume_backdrop(&mut self) {
        self.unfit();
        self.yaw = self.target_yaw;
        self.backdrop_orbit(0.);
    }

    pub fn battle(&mut self, view: Option<f32>) {
        self.shot.track.jolt = Vec2::ZERO;
        if let Some(yaw) = view {
            self.unfit();
            self.exploration = Some([self.target_yaw, self.target_pitch, self.target_distance]);
            self.opening = yaw;
            self.aim(yaw);
            self.target_pitch = ARENA_PITCH;
        } else if let Some([yaw, pitch, distance]) = self.exploration.take() {
            self.aim(yaw);
            self.target_pitch = pitch;
            self.target_distance = distance;
            self.target_offset = Vec2::ZERO;
        }
    }

    pub(crate) fn aim(&mut self, yaw: f32) {
        let (sin, cos) = (yaw - self.yaw).sin_cos();
        self.target_yaw = self.yaw + sin.atan2(cos);
    }

    pub fn fit(&mut self, yaw: f32, offset: Vec2, aspect: f32) {
        if self.return_view.is_none() {
            self.return_view = Some([self.target_yaw, self.target_pitch, self.target_distance]);
            self.aim(yaw);
            self.target_pitch = FIT_PITCH;
        }
        self.target_offset = offset;
        // At 34 degrees vertical FOV, leave room for the forked staff
        // to swing across the free width of a narrow fitting viewport.
        let height = (1. - offset.y).max(0.1);
        let width = ((1. + offset.x) * aspect).max(0.1);
        self.target_distance = (4.0 / height).max(3.94 / width);
    }

    pub fn dialogue(&mut self, actor: u8, feet: Option<Vec3>, hero: Vec3) {
        self.shot.flying = false;
        if let Some(pos) = feet {
            let d = hero - pos;
            self.return_view.get_or_insert([
                self.target_yaw,
                self.target_pitch,
                self.target_distance,
            ]);
            self.aim(d.x.atan2(d.z) + SHOULDER);
            self.target_offset = Vec2::new(-0.25, 0.20);
            self.target_distance = 2.12;
            self.target_pitch = 0.025;
            self.shot.remaining = 0.45;
        } else if self.shot.feet.is_some() {
            self.unfit();
            self.shot.remaining = 0.30;
        }
        self.shot.actor = actor;
        self.shot.feet = feet;
        self.shot.mouth = 0.;
    }

    // A roaming speaker holds their mark while the simulation keeps ticking.
    pub fn speaking(&self, actor: u8) -> Option<(Vec3, f32)> {
        (self.shot.actor == actor).then_some((self.shot.feet?, self.target_yaw - SHOULDER))
    }

    pub fn close_up(&self) -> bool {
        self.shot.feet.is_some() && self.distance < 3.5
    }

    pub fn mouth(&mut self, actor: u8, open: f32) {
        if actor == self.shot.actor {
            self.shot.mouth = if open.is_finite() {
                open.clamp(0., 1.)
            } else {
                0.
            };
        }
    }

    pub fn speaker(&self) -> (u8, f32) {
        (self.shot.actor, self.shot.mouth)
    }

    pub fn flyover(&mut self, home: Vec3, mark: Vec3, [yaw, pitch, range]: [f32; 3], weight: f32) {
        if self.return_view.is_some()
            || !mark.is_finite()
            || !(yaw + pitch + range + weight).is_finite()
        {
            return;
        }
        let k = weight.clamp(0., 1.);
        self.shot.flying = k > 0.;
        self.target = home.lerp(mark, k);
        // Pick the nearest copy of the user's orbit while the shot fully
        // owns the lens. During handoff keep that arc, even across +/- PI.
        if weight >= 1. {
            self.yaw = yaw;
            self.aim(self.target_yaw);
        }
        self.yaw = self.target_yaw + k * (yaw - self.target_yaw);
        self.pitch = self.target_pitch + k * (pitch - self.target_pitch);
        self.distance = self.target_distance + k * (range - self.target_distance);
    }

    pub fn unfit(&mut self) {
        self.shot = Cinematic::default();
        if let Some([yaw, pitch, distance]) = self.return_view.take() {
            self.aim(yaw);
            self.target_pitch = pitch;
            self.target_distance = distance;
            self.target_offset = Vec2::ZERO;
        }
    }

    pub fn turn(&mut self, direction: f32) {
        self.target_yaw += direction * FRAC_PI_2;
    }

    pub fn orbit(&mut self, dx: f32, dy: f32) {
        self.target_yaw -= dx * 0.007;
        let min = if self.return_view.is_some() {
            0.04
        } else if crate::zone_view::interior(self.home) {
            36_f32.to_radians()
        } else {
            22_f32.to_radians()
        };
        // Constant bounds only. A clamp with runtime bounds links the float
        // formatter for its panic text, which costs 22 KiB of WASM.
        self.target_pitch = (self.target_pitch + dy * 0.006)
            .clamp(0.04, 62_f32.to_radians())
            .max(min);
    }

    pub fn reset(&mut self) {
        let defaults = Self::new(self.target);
        self.aim(if self.exploration.is_some() {
            self.opening
        } else {
            crate::zone_view::yaw(self.home)
        });
        self.target_pitch = self.home_pitch();
        self.target_distance = defaults.distance;
        if self.exploration.is_some() {
            self.target_pitch = ARENA_PITCH;
            self.release(true);
        }
    }

    pub fn zoom(&mut self, delta: f32) {
        if self.return_view.is_none() {
            let (near, far) = if self.exploration.is_some() {
                (sim_math::MIN_FIGHT_DIST, sim_math::MAX_FIGHT_DIST)
            } else {
                (7.5, 25.)
            };
            self.target_distance = (self.target_distance + delta).max(near).min(far);
            self.shot.track.fitted = false;
        }
    }

    pub fn eye(&self) -> Vec3 {
        let (s, c) = self.yaw.sin_cos();
        let (up, out) = self.pitch.sin_cos();
        self.focus() + Vec3::new(s * out, up, c * out) * self.distance
    }

    // A jolt lifts the eye and its target together, so picking follows it.
    fn focus(&self) -> Vec3 {
        self.target + Vec3::Y * self.lift()
    }

    pub fn view_proj(&self, aspect: f32) -> Mat4 {
        // Keep projecting the antlers and held gear at bust distance.
        let near = (self.distance - 1.8).clamp(0.5, 1.5);
        let mut projection =
            glam::camera::rh::proj::opengl::perspective(34_f32.to_radians(), aspect, near, 95.0);
        if self.exploration.is_some() {
            let scale = aspect.min(1.);
            projection.x_axis.x *= scale;
            projection.y_axis.y *= scale;
        } else if crate::zone_view::interior(self.home)
            && self.return_view.is_none()
            && self.shot.feet.is_none()
        {
            // Look into the nave from either end. Move the frame, leaving
            // the orbit centred on the hero for turns and stair climbing.
            let end = self.target.z * self.yaw.cos();
            projection.z_axis.y += ((end - 5.) * 0.09).clamp(0., 0.34);
        }
        // Keep the hero centered in the uncovered part of the canvas.
        projection.z_axis.x -= self.offset.x;
        projection.z_axis.y -= self.offset.y;
        projection * glam::camera::rh::view::look_at_mat4(self.eye(), self.focus(), Vec3::Y)
    }

    pub fn screen_ray(&self, ndc_x: f32, ndc_y: f32, aspect: f32) -> (Vec3, Vec3) {
        let inv = self.view_proj(aspect).inverse();
        let point = inv.project_point3(Vec3::new(ndc_x, ndc_y, 0.98));
        let eye = self.eye();
        (eye, (point - eye).normalize())
    }
}

/// One set of world-space sphere tests shared by all camera passes.
pub(crate) struct Frustum {
    pub vp: Mat4,
    planes: [Vec4; 6],
}

impl Frustum {
    pub fn new(vp: Mat4) -> Self {
        // Gribb-Hartmann, including the OpenGL near plane -w <= z.
        let rows = vp.transpose();
        let (x, y, z, w) = (rows.x_axis, rows.y_axis, rows.z_axis, rows.w_axis);
        let planes = [w + x, w - x, w + y, w - y, w + z, w - z].map(|p| p / p.truncate().length());
        Self { vp, planes }
    }

    pub fn sphere(&self, center: Vec3, radius: f32) -> bool {
        let point = center.extend(1.);
        self.planes.iter().all(|p| p.dot(point) >= -radius)
    }

    pub fn actor(&self, pos: Vec3) -> bool {
        self.sphere(pos + Vec3::Y * 0.9, 1.35)
    }
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "World coordinates are within the continent"
)]
pub fn millimeters(m: f32) -> i32 {
    (m * 1000.0).round() as i32
}

#[expect(
    clippy::cast_precision_loss,
    reason = "Continent millimetres fit in 24 bits"
)]
pub fn meters(mm: i32) -> f32 {
    mm as f32 * 0.001
}

pub fn pick_terrain(space: SpaceId, origin: Vec3, dir: Vec3) -> Option<(i32, i32)> {
    if dir.y >= -0.001 {
        return None;
    }
    // Bound the search to the elevation band of the walk grid, then bisect
    // the first crossing. Several samples per cell catch the bridge crest.
    let (floor, ceiling) = Map::height_band_mm(space);
    let mut low = ((meters(ceiling.into()) + 0.1 - origin.y) / dir.y).max(0.0);
    let end = ((meters(floor.into()).min(0.) - 0.5 - origin.y) / dir.y).min(80.0);
    let point = |t| {
        let p: Vec3 = origin + dir * t;
        let (x, z) = (millimeters(p.x), millimeters(p.z));
        (x, z, p.y - meters(Map::sample_height_mm(space, x, z)))
    };
    while low < end {
        let mut high = low + 0.06;
        if point(high).2 <= 0.0 {
            for _ in 0..10 {
                let mid = f32::midpoint(low, high);
                if point(mid).2 > 0.0 {
                    low = mid;
                } else {
                    high = mid;
                }
            }
            let (x, z, _) = point(high);
            return Map::world_to_cell(space, x, z).map(|_| (x, z));
        }
        low = high;
    }
    None
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "Normalized direction scaled to ±100"
)]
pub fn wasd_to_world_steer(forward_back: f32, right_left: f32, yaw: f32) -> (i8, i8) {
    let (s, c) = yaw.sin_cos();
    let v = Vec2::new(
        c * right_left - s * forward_back,
        -s * right_left - c * forward_back,
    );
    let v = v.normalize_or_zero() * 100.0;
    (v.x.round() as i8, v.y.round() as i8)
}

#[cfg(test)]
mod tests;
