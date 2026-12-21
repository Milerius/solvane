//! Half-meter terrain and interactions generated from the same v2 export.

use kernel::{SurfaceKind, WorldPos};
use std::sync::OnceLock;

/// A grounded approach point. IDs are indices into the corresponding export table.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Stand {
    /// Stable Blender key.
    pub key: &'static str,
    /// Walkable interaction position.
    pub pos: WorldPos,
    /// Interaction distance in millimeters.
    pub radius_mm: u16,
    /// District letter.
    pub district: char,
}

impl Stand {
    /// Spherical reach for authoritative interactions.
    pub fn contains(self, point: WorldPos) -> bool {
        let delta = [
            self.pos.x_mm.abs_diff(point.x_mm),
            self.pos.y_mm.abs_diff(point.y_mm),
            self.pos.z_mm.abs_diff(point.z_mm),
        ];
        let reach = u32::from(self.radius_mm);
        delta.iter().all(|&d| d <= reach)
            && delta.iter().map(|d| d * d).sum::<u32>() <= reach * reach
    }
}

include!(concat!(env!("OUT_DIR"), "/isle.rs"));

/// Display roles keyed by the original export names.
pub fn npc_name(key: &'static str) -> &'static str {
    match key {
        "elder_bellkeeper" => "Elder Bellkeeper",
        "miller" => "Miller",
        "herbalist" => "Herbalist",
        "forester" => "Woodsman",
        "smith" => "Quarry Forewoman",
        "tailor" => "Forge Artisan",
        "drill_guide" => "Ring Instructor",
        "crypt_keeper" => "Cloister Archivist",
        "innkeeper" => "Innkeeper",
        "merchant" => "Harbor Master",
        _ => key,
    }
}

type Sample = (SurfaceKind, i16);
const WIDTH: usize = GRID_WIDTH as usize;
const COUNT: usize = WIDTH * GRID_DEPTH as usize;

/// Shared collision wire payload. The browser only links its length and checksum.
pub const COLLISION: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/isle.bin"));

#[cfg(target_arch = "wasm32")]
static PAYLOAD: OnceLock<Vec<u8>> = OnceLock::new();

#[cfg(target_arch = "wasm32")]
const fn checksum(bytes: &[u8]) -> u32 {
    let mut h = 2_166_136_261_u32;
    let mut i = 0;
    while i < bytes.len() {
        h = (h ^ bytes[i] as u32).wrapping_mul(16_777_619);
        i += 1;
    }
    h
}

/// Reject a map baked for a different simulation before prediction begins.
#[cfg(target_arch = "wasm32")]
pub fn install_collision(data: Vec<u8>) -> bool {
    const EXPECTED: u32 = checksum(COLLISION);
    data.len() == COLLISION.len() && checksum(&data) == EXPECTED && PAYLOAD.set(data).is_ok()
}

fn decode() -> Box<[Sample]> {
    #[cfg(not(target_arch = "wasm32"))]
    let stream = COLLISION;
    #[cfg(target_arch = "wasm32")]
    let stream = PAYLOAD.get().map_or(&[][..], Vec::as_slice);
    let mut bytes = stream.iter().copied();
    let mut grid = Vec::with_capacity(COUNT);
    while grid.len() < COUNT {
        let code = bytes.next().unwrap_or_default();
        let count = usize::from(code >> 3) + 1;
        grid.resize(grid.len() + count, (SurfaceKind::from_u8(code & 7), 0_i16));
    }
    // Little-endian residuals after the surface runs. Prefixes 00, 01 and
    // 10 encode zero, signed one and signed byte. 11 adds a run/absolute tag.
    let (mut buffer, mut pending) = (0_u32, 0);
    let mut read = |bits: u32| {
        while pending < bits {
            buffer |= u32::from(bytes.next().unwrap_or_default()) << pending;
            pending += 8;
        }
        let value = buffer & ((1 << bits) - 1);
        pending -= bits;
        buffer >>= bits;
        value.cast_signed()
    };
    let mut run = 0;
    for i in 0..COUNT {
        let delta = if run > 0 {
            run -= 1;
            0
        } else {
            match read(2) {
                0 => 0,
                1 => 1 - 2 * read(1),
                2 => (read(8) ^ 128) - 128,
                _ if read(1) == 0 => {
                    run = read(8);
                    0
                }
                _ => {
                    grid[i].1 = i16::try_from(read(14) - 512).unwrap_or_default();
                    continue;
                }
            }
        };
        let mut h = delta;
        if i >= WIDTH {
            h += i32::from(grid[i - WIDTH].1);
        }
        if !i.is_multiple_of(WIDTH) {
            h += i32::from(grid[i - 1].1);
            if i >= WIDTH {
                h -= i32::from(grid[i - WIDTH - 1].1);
            }
        }
        grid[i].1 = i16::try_from(h).unwrap_or_default();
    }
    grid.into_boxed_slice()
}

/// Exact raw samples including water, cliffs and occluded ground.
pub fn sample(c: u16, r: u16) -> Sample {
    static GRID: OnceLock<Box<[Sample]>> = OnceLock::new();
    if c >= GRID_WIDTH || r >= GRID_DEPTH {
        return (SurfaceKind::Blocked, 0);
    }
    GRID.get_or_init(decode)[usize::from(r) * WIDTH + usize::from(c)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FreeWorldMap as Map, zone_registry::starting_zone};

    #[test]
    fn one_connected_landmass() {
        let space = starting_zone(true).space;
        assert_eq!(
            (GRID_WIDTH, GRID_DEPTH, ORIGIN),
            (320, 268, (-80_000, -67_000))
        );
        assert_eq!(
            (SPAWN_POS.x_mm, SPAWN_POS.y_mm, SPAWN_POS.z_mm),
            (-63_750, 8000, 48_250)
        );
        assert_eq!(
            Map::world_to_cell(space, SPAWN_POS.x_mm, SPAWN_POS.z_mm),
            Some((32, 230))
        );
        assert_eq!(sample(32, 230), (SurfaceKind::Stone, 8000));
        assert_eq!(Map::world_to_cell(space, -80_001, 0), None);
        assert_eq!(Map::world_to_cell(space, 80_000, 66_750), None);
        assert_eq!(sample(320, 267), (SurfaceKind::Blocked, 0));
        let mut seen = vec![false; COUNT];
        let mut pending = vec![(32_u16, 230_u16)];
        while let Some((x, z)) = pending.pop() {
            if !sample(x, z).0.is_walkable() {
                continue;
            }
            let visited = &mut seen[usize::from(z) * WIDTH + usize::from(x)];
            if !*visited {
                *visited = true;
                pending.extend([
                    (x.wrapping_sub(1), z),
                    (x + 1, z),
                    (x, z.wrapping_sub(1)),
                    (x, z + 1),
                ]);
            }
        }
        assert_eq!(seen.iter().filter(|&&b| b).count(), 27_880);
        for r in 0..GRID_DEPTH {
            for c in 0..GRID_WIDTH {
                assert_eq!(
                    sample(c, r).0.is_walkable(),
                    seen[usize::from(r) * WIDTH + usize::from(c)]
                );
            }
        }
    }

    #[test]
    fn all_stands_reachable_without_corner_cutting() -> Result<(), &'static str> {
        let space = starting_zone(true).space;
        assert_eq!(
            (
                HARVEST_SITES.len(),
                NPCS.len(),
                WORKSHOPS.len(),
                MONSTER_PATROL_ANCHORS.len()
            ),
            (32, 10, 7, 9)
        );
        for stand in HARVEST_SITES
            .iter()
            .chain(&NPCS)
            .chain(&WORKSHOPS)
            .chain(&MONSTER_PATROL_ANCHORS)
            .chain(&FIXTURES)
        {
            let WorldPos { x_mm, y_mm, z_mm } = stand.pos;
            let goal = Map::world_to_cell(space, x_mm, z_mm).ok_or("stand")?;
            assert_eq!(Map::sample_height_mm(space, x_mm, z_mm), y_mm);
            let mut last = (32_u16, 230_u16);
            for step in Map::find_path(space, last, goal) {
                assert!(last.0.abs_diff(step.0) <= 1 && last.1.abs_diff(step.1) <= 1);
                for cell in [step, (last.0, step.1), (step.0, last.1)] {
                    let (surface, h) = sample(cell.0, cell.1);
                    assert!(surface.is_walkable() && sample(last.0, last.1).1.abs_diff(h) <= 260);
                }
                last = step;
            }
            assert_eq!(last, goal, "{}", stand.key);
        }
        assert_eq!(FIXTURES[1].pos, CRYPT_GATE);
        assert_eq!(FIXTURES[2].pos, JETTY);
        Ok(())
    }
}
