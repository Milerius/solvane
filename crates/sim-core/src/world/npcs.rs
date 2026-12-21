//! Regional guide patrols sampled directly from the shared 10 Hz world clock.

use super::{FreeWorldMap as Map, motion::facing};
use kernel::{SpaceId::Exterior, WorldPos};

/// The Bellkeeper, Ferrymaster and Grove Archivist, in site order.
pub const NPC_COUNT: usize = 3;
const PAUSE: u64 = 40;
const MM_PER_TICK: i32 = 140;

// XZ in millimeters, followed by whether the guide pauses here. Bends allow
// the Archivist to follow the terrace around the spring without crossing it.
type Point = (i32, i32, bool);
const PATROLS: [&[Point]; NPC_COUNT] = [
    &[(5250, -250, true), (-3250, 750, true), (1750, 1250, true)],
    &[
        (19250, -5750, true),
        (19750, -3750, false),
        (20250, -5750, true),
    ],
    &[
        (2250, -25250, true),
        (2750, -23750, false),
        (2750, -21250, true),
        (2250, -19750, false),
        (2250, -18750, false),
        (-5750, -18750, true),
        (2250, -18750, false),
        (2250, -19750, false),
        (2750, -21250, false),
        (2750, -23750, false),
    ],
];

fn legs(path: &[Point]) -> impl Iterator<Item = (Point, Point, u64)> {
    path.iter()
        .copied()
        .zip(path.iter().copied().cycle().skip(1))
        .map(|(a, b)| {
            let length = ((a.0 - b.0).pow(2) + (a.1 - b.1).pow(2)).isqrt();
            let travel = (length + MM_PER_TICK - 1) / MM_PER_TICK;
            (a, b, u64::try_from(travel).unwrap_or(1))
        })
}

fn period(path: &[Point]) -> u64 {
    legs(path)
        .map(|(a, _, travel)| travel + if a.2 { PAUSE } else { 0 })
        .sum()
}

/// Grounded position, facing in milliradians and walking flag at an absolute tick.
/// Unknown guide IDs fall back to the Bellkeeper.
pub fn npc_pose(id: u8, tick: u64) -> (WorldPos, i16, bool) {
    let path = PATROLS.get(usize::from(id)).copied().unwrap_or(PATROLS[0]);
    let mut time = tick % period(path);
    for ((x, z, stop), (tx, tz, _), travel) in legs(path) {
        let dwell = if stop { PAUSE } else { 0 };
        if time >= dwell + travel {
            time -= dwell + travel;
            continue;
        }
        let elapsed = i32::try_from(time.saturating_sub(dwell)).unwrap_or_default();
        let duration = i32::try_from(travel).unwrap_or(1);
        let x_mm = x + (tx - x) * elapsed / duration;
        let z_mm = z + (tz - z) * elapsed / duration;
        let y_mm = Map::sample_height_mm(Exterior, x_mm, z_mm);
        return (
            WorldPos { x_mm, y_mm, z_mm },
            facing(tx - x, tz - z),
            time >= dwell,
        );
    }
    unreachable!("tick modulo the patrol period belongs to one leg")
}

#[cfg(test)]
mod tests {
    use super::*;
    use kernel::RegionId;

    #[test]
    fn complete_loops_stay_on_connected_walkable_ground() {
        for (id, path) in (0_u8..).zip(PATROLS) {
            let duration = period(path);
            let mut previous = npc_pose(id, duration - 1).0;
            let mut resting = 0;
            for tick in 0..duration {
                let (p, yaw, walking) = npc_pose(id, tick);
                let here = (p.x_mm, p.z_mm);
                assert!(
                    Map::surface_at_mm(Exterior, p.x_mm, p.z_mm).is_walkable(),
                    "{id} {tick} {p:?}"
                );
                assert!(
                    Map::can_slide(Exterior, (previous.x_mm, previous.z_mm), here),
                    "{id} {previous:?} -> {p:?}"
                );
                assert_eq!(Map::region_at_mm(p.x_mm, p.z_mm), RegionId::from_u8(id));
                assert_eq!(p.y_mm, Map::sample_height_mm(Exterior, p.x_mm, p.z_mm));
                assert!(yaw.abs() <= 3142);
                assert_eq!(npc_pose(id, tick + duration), (p, yaw, walking));
                if !walking {
                    resting += 1;
                }
                previous = p;
            }
            assert_eq!(resting, PAUSE * path.iter().filter(|p| p.2).count() as u64);
            for &(x, z, _) in path {
                assert!(Map::surface_at_mm(Exterior, x, z).is_walkable());
            }
        }
    }
}
