//! Integer movement in the glTF horizontal plane.

use super::{FreeWorldMap as Map, Travel};
use crate::CELL_SIZE_MM;

// Project each component at twice the desired distance, then round to the
// nearest millimeter. Dividing the squares before taking the root preserves
// the exact ratio for equivalent directions like (1, 1) and (127, 127).
fn direction(dx: i32, dz: i32, distance: i32) -> (i32, i32) {
    let norm_squared = i64::from(dx).pow(2) + i64::from(dz).pow(2);
    let project = |v: i32| {
        let scaled = i64::from(v) * i64::from(distance) * 2;
        let twice = (scaled.pow(2) / norm_squared).isqrt();
        v.signum() * i32::try_from((twice + 1) / 2).unwrap_or_default()
    };
    (project(dx), project(dz))
}

// Integer atan2(dx, dz), approximating atan(t) on [0, 1] to within 5 mrad.
pub(super) fn facing(dx: i32, dz: i32) -> i16 {
    let (x, z) = (dx.abs(), dz.abs());
    let t = x.min(z) * 1000 / x.max(z);
    let angle = t * (785_000 + 273 * (1000 - t)) / 1_000_000;
    let angle = if x > z { 1571 - angle } else { angle };
    let angle = if dz < 0 { 3142 - angle } else { angle };
    i16::try_from(if dx < 0 { -angle } else { angle }).unwrap_or_default()
}

impl Travel<'_> {
    pub(super) fn advance(&mut self, dt_ms: u16) {
        let distance = u32::from(self.gait.speed_mm_s) * u32::from(dt_ms) / 1000;
        let mut budget = i32::try_from(distance).unwrap_or_default();
        let start = self.pose.pos;
        let steering = self.gait.steer_x != 0 || self.gait.steer_z != 0;
        if steering {
            while budget > 0 {
                let step = budget.min(CELL_SIZE_MM - 1);
                let (dx, dz) = direction(
                    i32::from(self.gait.steer_x),
                    i32::from(self.gait.steer_z),
                    step,
                );
                self.slide(dx, dz);
                self.attune();
                budget -= step;
            }
        } else {
            self.follow_path(budget);
        }
        let (x, z) = (self.pose.pos.x_mm, self.pose.pos.z_mm);
        let moved = self.pose.pos != start;
        self.gait.moving = moved && (steering || !self.gait.waypoints.is_empty());
        if moved {
            self.pose.yaw_mrad = facing(x - start.x_mm, z - start.z_mm);
            self.pose.surface = Map::surface_at_mm(self.zone.space, x, z);
            self.pose.pos.y_mm = Map::sample_height_mm(self.zone.space, x, z);
        }
    }

    // A substep cannot skip a cell. Try each axis independently, retaining
    // the tangential component at walls and checking both sides of corners.
    fn slide(&mut self, dx: i32, dz: i32) {
        let (x, z) = (self.pose.pos.x_mm, self.pose.pos.z_mm);
        let grid = crate::zone_registry::grid(self.zone.space);
        self.pose.pos.x_mm = if Map::can_slide(self.zone.space, (x, z), (x + dx, z)) {
            x + dx
        } else {
            grid.clamp_x(x, dx)
        };
        self.pose.pos.z_mm =
            if Map::can_slide(self.zone.space, (x, z), (self.pose.pos.x_mm, z + dz)) {
                z + dz
            } else {
                grid.clamp_z(z, dz)
            };
    }

    // A* guarantees both side cells of a diagonal are clear. Travel directly
    // between centers and carry unused distance through turns in the same tick.
    fn follow_path(&mut self, mut budget: i32) {
        let mut completed = 0;
        while budget > 0 {
            let Some(&(cx, cz)) = self.gait.waypoints.get(completed) else {
                break;
            };
            let (x, z) = Map::cell_center_mm(self.zone.space, cx, cz);
            let (dx, dz) = (x - self.pose.pos.x_mm, z - self.pose.pos.z_mm);
            let distance = (dx * dx + dz * dz).isqrt();
            if distance > budget {
                let (sx, sz) = direction(dx, dz, budget);
                self.pose.pos.x_mm += sx;
                self.pose.pos.z_mm += sz;
                break;
            }
            self.pose.pos.x_mm = x;
            self.pose.pos.z_mm = z;
            self.attune();
            completed += 1;
            budget -= distance;
        }
        if completed > 0 {
            self.gait.waypoints.drain(..completed);
        }
    }
}
