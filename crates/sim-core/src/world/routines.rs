//! Synchronized work cycles. The replicated tick and zone completely determine each pose.

use super::{
    Actor, FreeWorldClock, FreeWorldMap as Map, Locomotion, SpaceMembership, WorldTransform, motion,
};
use crate::{CELL_SIZE_MM, dawnbreak_map::Stand, zone_descriptor};
use bevy_ecs::prelude::*;
use kernel::{CharId, SpaceId, WorldPos};

const SPEED_MM_S: u16 = 1050;
type Point = (i32, i32);

/// Local routine identity and grounded work stand. No combat lease or player input.
#[derive(Component, Clone, Copy, Debug)]
pub struct NpcRoutine {
    /// Index in the zone's NPC table.
    pub id: u8,
    /// Exported approach point.
    pub home: Stand,
    corners: [Point; 4],
    travel: i32,
    pause: i32,
}

/// Sample of a routine at a server tick.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NpcPose {
    /// Exported NPC index.
    pub id: u8,
    /// Grounded world position.
    pub pos: WorldPos,
    /// Facing in milliradians from south.
    pub yaw_mrad: i16,
    /// Whether this actor is between stops.
    pub walking: bool,
}

// can_slide checks neighboring cells, so test the entire perimeter in cell steps.
fn clear(space: SpaceId, corners: &[Point; 4], cells: i32) -> bool {
    for (i, &(x, z)) in corners.iter().enumerate() {
        let (tx, tz) = corners[(i + 1) % 4];
        let mut last = (x, z);
        for n in 1..=cells {
            let next = (x + (tx - x) * n / cells, z + (tz - z) * n / cells);
            if !Map::can_slide(space, last, next) {
                return false;
            }
            last = next;
        }
    }
    true
}

impl NpcRoutine {
    fn new(space: SpaceId, id: u8, home: Stand) -> Self {
        let origin = (home.pos.x_mm, home.pos.z_mm);
        let mut routine = Self {
            id,
            home,
            corners: [origin; 4],
            travel: 0,
            pause: 18 + i32::from(id) * 3 % 7,
        };
        // Start around the station, then shift towards open ground and shrink
        // in narrow alleys. Offsets and side lengths are in half-meter cells.
        for (cells, x, z) in [
            (6, -3, -3),
            (6, -2, -3),
            (5, -2, -1),
            (4, -2, 0),
            (4, -2, 1),
            (3, -1, 0),
            (2, 0, 0),
            (1, 0, 0),
        ] {
            let mut offsets = [
                (x, z),
                (x + cells, z),
                (x + cells, z + cells),
                (x, z + cells),
            ];
            for _ in 0..4 {
                let corners = offsets
                    .map(|(dx, dz)| (origin.0 + dx * CELL_SIZE_MM, origin.1 + dz * CELL_SIZE_MM));
                if clear(space, &corners, cells) {
                    routine.corners = corners;
                    if !id.is_multiple_of(2) {
                        routine.corners.reverse();
                    }
                    // Two extra ticks cover the acceleration and braking ramps.
                    let speed = i32::from(SPEED_MM_S) / 10;
                    routine.travel = (cells * CELL_SIZE_MM + speed / 2) / speed + 2;
                    return routine;
                }
                offsets = offsets.map(|(dx, dz)| (-dz, dx));
            }
        }
        routine
    }

    fn period(&self) -> u64 {
        4 * u64::try_from(self.travel + self.pause).unwrap_or(1)
    }

    fn sample(&self, space: SpaceId, tick: u64) -> NpcPose {
        let period = self.period();
        let phase = (tick % period + 17 * u64::from(self.id)) % period;
        let phase = i32::try_from(phase).unwrap_or_default();
        let leg = self.travel + self.pause;
        let index = usize::try_from(phase / leg).unwrap_or_default();
        let time = phase % leg;
        let (x, z) = self.corners[index];
        let (tx, tz) = self.corners[(index + 1) % 4];
        let (dx, dz) = (tx - x, tz - z);
        let elapsed = (time - self.pause).max(0);
        // Integrate a linear velocity ramp over the first and last two ticks.
        let duration = self.travel - 2;
        let progress = match elapsed {
            0 | 1 => elapsed,
            t if t == self.travel - 1 => 4 * duration - 1,
            t => 4 * (t - 1),
        };
        let x_mm = x + dx * progress / (4 * duration);
        let z_mm = z + dz * progress / (4 * duration);
        let y_mm = Map::sample_height_mm(space, x_mm, z_mm);
        let yaw_mrad = if self.travel == 0 {
            0
        } else {
            // Ease through the quarter turn while standing, before the next step.
            let t = (self.pause - time - 3).clamp(0, 10);
            let turn = 1571 * t * t * (30 - 2 * t) / 1000;
            let sign = if self.id.is_multiple_of(2) { 1 } else { -1 };
            let yaw = i32::from(motion::facing(dx, dz)) + sign * turn;
            i16::try_from((yaw + 3142).rem_euclid(6284) - 3142).unwrap_or_default()
        };
        NpcPose {
            id: self.id,
            pos: WorldPos { x_mm, y_mm, z_mm },
            yaw_mrad,
            walking: elapsed > 0 || time == 0 && self.travel > 0,
        }
    }
}

fn routines(space: SpaceId) -> impl Iterator<Item = NpcRoutine> {
    (0_u8..)
        .zip(zone_descriptor(space).routines)
        .map(move |(id, &home)| NpcRoutine::new(space, id, home))
}

/// Reconstruct the same stable, zone-local poses on receipt of a welcome or snapshot.
pub fn npc_routine_poses(space: SpaceId, tick: u64) -> impl Iterator<Item = NpcPose> {
    routines(space).map(move |routine| routine.sample(space, tick))
}

pub(super) fn spawn(world: &mut World) {
    for zone in crate::all_zones() {
        for routine in routines(zone.space) {
            // Database identities are positive signed SQLite integers.
            let id = CharId(u64::MAX - u64::from(routine.id) - (zone.space as u64) * 256);
            let mut actor = Actor::at_spawn(
                id,
                crate::dawnbreak_map::npc_name(routine.home.key).into(),
                [0; 12],
                None,
            );
            let pose = routine.sample(zone.space, 0);
            actor.travel().arrive(zone.space, pose.pos);
            actor.pose.yaw_mrad = pose.yaw_mrad;
            actor.gait.moving = pose.walking;
            actor.gait.sprint = false;
            actor.gait.speed_mm_s = SPEED_MM_S;
            world.spawn((actor.identity, actor.zone, actor.pose, actor.gait, routine));
        }
    }
}

pub(super) fn step_npc_routines(
    clock: Res<FreeWorldClock>,
    mut actors: Query<(
        &NpcRoutine,
        &SpaceMembership,
        &mut WorldTransform,
        &mut Locomotion,
    )>,
) {
    let clock = clock.into_inner();
    for (routine, zone, mut transform, mut gait) in &mut actors {
        let pose = routine.sample(zone.space, clock.tick);
        transform.pos = pose.pos;
        transform.yaw_mrad = pose.yaw_mrad;
        transform.surface = Map::surface_at_mm(zone.space, pose.pos.x_mm, pose.pos.z_mm);
        gait.moving = pose.walking;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{spawn_valdoria_world, step_free_world, tick_peers};

    #[test]
    fn a_stand_without_an_open_loop_remains_stationary_for_every_tick() {
        let space = crate::zone_registry::starting_zone(true).space;
        let mut stand = crate::dawnbreak_map::NPCS[0];
        stand.pos.x_mm = -1_000_000;
        let routine = NpcRoutine::new(space, 1, stand);
        assert_eq!(routine.travel, 0);
        for tick in [0, 1, routine.period(), u64::MAX] {
            let pose = routine.sample(space, tick);
            assert!(!pose.walking);
            assert_eq!(pose.yaw_mrad, 0);
            assert_eq!(pose.pos.x_mm, stand.pos.x_mm);
            assert_eq!(pose.pos.z_mm, stand.pos.z_mm);
        }
    }

    #[test]
    fn patrols_leave_the_stand_and_pause_briefly() {
        let space = crate::zone_registry::starting_zone(true).space;
        for routine in routines(space) {
            let home = routine.home.pos;
            let mut last = routine.sample(space, 0);
            let mut still = 0;
            let mut farthest = 0;
            let mut pauses = 0;
            let mut max_step = 0;
            let period = routine.period();
            for tick in 1..=period * 2 {
                let pose = routine.sample(space, tick);
                let a = last.pos;
                let b = pose.pos;
                assert_eq!(b.y_mm, Map::sample_height_mm(space, b.x_mm, b.z_mm));
                assert!(Map::surface_at_mm(space, b.x_mm, b.z_mm).is_walkable());
                assert!(Map::can_slide(space, (a.x_mm, a.z_mm), (b.x_mm, b.z_mm)));
                let step = (a.x_mm - b.x_mm).pow(2) + (a.z_mm - b.z_mm).pow(2);
                assert_eq!(pose, routine.sample(space, tick + period));
                let yaw = (i32::from(pose.yaw_mrad) - i32::from(last.yaw_mrad) + 3142)
                    .rem_euclid(6284)
                    - 3142;
                assert!(yaw.abs() <= 235);
                assert!(step <= 110 * 110);
                assert_eq!(pose.walking, step != 0);
                if step != 0 && still > 0 && tick > period {
                    assert!((18..=24).contains(&still));
                    pauses += 1;
                }
                max_step = max_step.max(step.isqrt());
                still = if step == 0 { still + 1 } else { 0 };
                assert!(still <= 25, "{} stuck at tick {tick}", routine.home.key);
                let offset = (home.x_mm - b.x_mm).pow(2) + (home.z_mm - b.z_mm).pow(2);
                farthest = farthest.max(offset);
                last = pose;
            }
            assert_eq!(pauses, 4);
            assert!((1500..=2850).contains(&farthest.isqrt()));
            let [(x, z), (tx, tz), ..] = routine.corners;
            let length = (tx - x).abs() + (tz - z).abs();
            assert!((2000..=4500).contains(&length));
            println!(
                "{}: {period} ticks, {length} mm legs, max radius {} mm, peak {max_step} mm/tick, {} ticks idle",
                routine.home.key,
                farthest.isqrt(),
                routine.pause
            );
        }
    }

    #[test]
    fn scheduled_work_cycles_match_replication_at_every_tick() {
        let mut world = spawn_valdoria_world();
        let space = crate::zone_registry::starting_zone(true).space;
        let mut moved = [false; 10];
        for tick in 1..=240 {
            step_free_world(&mut world, 100);
            let poses: Vec<_> = npc_routine_poses(space, tick).collect();
            assert_eq!(poses.len(), 10);
            assert_eq!(tick_peers(&world), []);
            for (routine, transform, gait) in world
                .query::<(&NpcRoutine, &WorldTransform, &Locomotion)>()
                .iter(&world)
            {
                let index = usize::from(routine.id);
                let pose = poses[index];
                assert_eq!(
                    (transform.pos, transform.yaw_mrad, gait.moving),
                    (pose.pos, pose.yaw_mrad, pose.walking)
                );
                assert!(transform.surface.is_walkable());
                assert_eq!(gait.speed_mm_s, SPEED_MM_S);
                moved[index] |= pose.walking && pose.pos != routine.home.pos;
            }
        }
        assert_eq!(moved, [true; 10]);
    }
}
