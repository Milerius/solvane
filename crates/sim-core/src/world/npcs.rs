//! Regional guide patrols sampled directly from the shared 10 Hz world clock.

use super::{FreeWorldMap as Map, motion::facing};
use crate::zone_registry::story_reach_mm;
use kernel::{SpaceId, SpaceId::Exterior, WorldPos};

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

/// Extra room for a walking hero and a walking guide.
pub const STORY_GRACE_MM: u16 = 1000;
// A dialogue opens 3 m from the drawn guide, which trails the snapshot.
const GUIDE_REACH_MM: u16 = 3500;
const GUIDE_STANDS: [(i32, i32); NPC_COUNT] = [(5250, -250), (20250, -5750), (2750, -21250)];

/// Whether a hero can act on the story stand at `(x, z)` of their own space.
/// A stand that belongs to a guide also follows the guide's live patrol.
pub fn story_in_reach(
    space: SpaceId,
    (x, z): (i32, i32),
    hero: WorldPos,
    tick: u64,
    grace_mm: u16,
) -> bool {
    let within = |x: i32, z: i32, reach: u16| {
        let dx = i64::from(hero.x_mm) - i64::from(x);
        let dz = i64::from(hero.z_mm) - i64::from(z);
        // Two extreme wire coordinates square to more than an i64 holds.
        dx.saturating_mul(dx).saturating_add(dz.saturating_mul(dz))
            <= (i64::from(reach) + i64::from(grace_mm)).pow(2)
    };
    if within(x, z, story_reach_mm(space)) {
        return true;
    }
    space == Exterior
        && (0..).zip(GUIDE_STANDS).any(|(id, stand)| {
            let guide = npc_pose(id, tick).0;
            stand == (x, z) && within(guide.x_mm, guide.z_mm, GUIDE_REACH_MM)
        })
}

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
    fn story_reach_covers_the_table_corners_and_follows_a_walking_guide() {
        let at = |x_mm, z_mm| WorldPos {
            x_mm,
            y_mm: 0,
            z_mm,
        };
        let table = SpaceId::ShrineInterior;
        for hero in [at(2250, 1750), at(-2250, -1750), at(3000, 0), at(0, -3000)] {
            assert!(story_in_reach(table, (0, 0), hero, 0, 0), "{hero:?}");
        }
        assert!(!story_in_reach(table, (0, 0), at(3001, 0), 0, 0));
        assert!(story_in_reach(
            table,
            (0, 0),
            at(4000, 0),
            0,
            STORY_GRACE_MM
        ));
        assert!(!story_in_reach(
            table,
            (0, 0),
            at(4001, 0),
            0,
            STORY_GRACE_MM
        ));
        assert!(story_in_reach(Exterior, (0, 0), at(0, 2500), 0, 0));
        assert!(!story_in_reach(Exterior, (0, 0), at(0, 2501), 0, 0));
        for (id, stand) in (0..).zip(GUIDE_STANDS) {
            let route = PATROLS[usize::from(id)];
            assert!(route.iter().any(|p| (p.0, p.1) == stand), "guide {id}");
            for tick in 0..period(route) {
                let mut hero = npc_pose(id, tick).0;
                hero.x_mm += 3500;
                assert!(story_in_reach(Exterior, stand, hero, tick, 0));
                let other = (stand.0, stand.1 + 60_000);
                assert!(!story_in_reach(Exterior, other, hero, tick, 0));
            }
        }
        // Corner coordinates of the wire format must not overflow.
        assert!(!story_in_reach(
            Exterior,
            (i32::MIN, i32::MIN),
            at(i32::MAX, i32::MAX),
            u64::MAX,
            u16::MAX
        ));
    }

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
