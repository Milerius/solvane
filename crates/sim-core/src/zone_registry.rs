//! Canonical space metadata and terrain providers, indexed by wire discriminant.

use crate::{
    DAWNBREAK_NODES, HARVEST_NODES, HarvestNodeSpec, continent_map as map, dawnbreak_map as isle,
};
use kernel::{RegionId, SpaceId, SurfaceKind, WorldPos};

/// The presentation defaults and simulation data of one coordinate space.
pub struct ZoneDescriptor {
    /// Stable network identity.
    pub space: SpaceId,
    /// Stable content key.
    pub id: &'static str,
    /// English fallback title.
    pub display_name: &'static str,
    /// Local map asset key.
    pub local_map_id: &'static str,
    /// Grounded initial position.
    pub default_spawn: WorldPos,
    /// Camera framing on arrival, in degrees.
    pub default_camera_yaw_deg: i16,
    /// Sky palette index.
    pub sky_preset: u8,
    /// Exploration music cue.
    pub music_track: &'static str,
    /// Ambient soundscape cue.
    pub ambience_track: &'static str,
    /// Generated battlefield theme by region: meadow, coast, forest, crag.
    pub arena_themes: [u8; 3],
    /// Offer an explicit switch from the local map to the atlas.
    pub shows_world_atlas_toggle: bool,
    /// Timed residents in exported ID order.
    pub routines: &'static [isle::Stand],
    /// Artisan stations in exported ID order.
    pub workshops: &'static [isle::Stand],
    pub(crate) grid: Grid,
    pub(crate) sites: &'static [HarvestNodeSpec],
    pub(crate) encounters: Encounters,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Encounters {
    Patrols,
    Sanctuary,
    None,
}

pub(crate) struct Grid {
    pub width: u16,
    pub depth: u16,
    pub origin: (i32, i32),
    terrain: Terrain,
}

enum Terrain {
    Exported {
        rows: &'static [u16],
        runs: &'static [(u8, u8, u16)],
        heights: &'static [i16],
    },
    Sampled(fn(u16, u16) -> (SurfaceKind, i16)),
}

fn clamp_to_cell(origin: i32, pos: i32, delta: i32) -> i32 {
    let min = pos - (pos - origin).rem_euclid(map::CELL_SIZE_MM);
    (pos + delta).clamp(min, min + map::CELL_SIZE_MM - 1)
}

impl Grid {
    pub(crate) fn clamp_x(&self, x: i32, delta: i32) -> i32 {
        clamp_to_cell(self.origin.0, x, delta)
    }

    pub(crate) fn clamp_z(&self, z: i32, delta: i32) -> i32 {
        clamp_to_cell(self.origin.1, z, delta)
    }

    pub(crate) fn sample(&self, (x, z): (u16, u16)) -> (SurfaceKind, RegionId, Option<i16>) {
        if x >= self.width || z >= self.depth {
            return (SurfaceKind::Blocked, RegionId::Valdoria, None);
        }
        match self.terrain {
            Terrain::Sampled(sample) => {
                let (surface, height) = sample(x, z);
                (
                    surface,
                    RegionId::Valdoria,
                    surface.is_walkable().then_some(height),
                )
            }
            Terrain::Exported {
                rows,
                runs,
                heights,
            } => {
                let row = usize::from(z);
                let runs = &runs[usize::from(rows[row])..usize::from(rows[row + 1])];
                // Every exported row starts with a run at x = 0.
                let end = runs.partition_point(|&(start, ..)| u16::from(start) <= x);
                let (start, code, base) = runs[end - 1];
                let surface = SurfaceKind::from_u8(code >> 2);
                let height = surface
                    .is_walkable()
                    .then(|| heights[usize::from(base) + usize::from(x) - usize::from(start)]);
                (surface, RegionId::from_u8(code & 3), height)
            }
        }
    }
}

/// Reach of a story stand. Every shrine step happens at the Map Table. Its
/// collider is 3.7 m by 2.4 m, so the corners stand 2.85 m from the center.
/// The room accepts [`crate::STORY_GRACE_MM`] more, because an intent arrives
/// a few ticks after the pose that offered it.
pub fn story_reach_mm(space: SpaceId) -> u16 {
    if space == SpaceId::ShrineInterior {
        3000
    } else {
        2500
    }
}

/// Horizontal reach of mainland work surfaces and the hatch.
pub fn within_reach(a: WorldPos, b: WorldPos) -> bool {
    let x = i64::from(a.x_mm.abs_diff(b.x_mm));
    let z = i64::from(a.z_mm.abs_diff(b.z_mm));
    x <= 1500 && z <= 1500 && x * x + z * z <= 2_250_000
}

const fn stand(key: &'static str, pos: WorldPos) -> isle::Stand {
    isle::Stand {
        key,
        pos,
        radius_mm: 1500,
        district: 'M',
    }
}

/// Exterior station IDs 7 through 9 in wire order.
pub const MAINLAND_STATIONS: [isle::Stand; 3] = [
    stand(
        "valdoria_tally_altar",
        WorldPos {
            x_mm: -4250,
            y_mm: 0,
            z_mm: -2750,
        },
    ),
    stand("solmere_quay", map::WAYSTONES[1].1),
    stand("aethelwood_workbench", map::WAYSTONES[2].1),
];

#[test]
fn mainland_station_reach_matches_the_public_registry_at_the_boundary() {
    for row in MAINLAND_STATIONS {
        let made = stand(row.key, row.pos);
        assert_eq!(row, made);
        assert_eq!(row.district, 'M');
        let mut edge = row.pos;
        edge.x_mm += 1500;
        assert!(within_reach(row.pos, edge));
        edge.z_mm += 1;
        assert!(!within_reach(row.pos, edge));
    }
}

/// Immutable registry in wire order.
pub struct ZoneRegistry;

impl ZoneRegistry {
    const ZONES: &'static [ZoneDescriptor] = &[
        ZoneDescriptor {
            space: SpaceId::Exterior,
            id: "exterior",
            display_name: "Valdoria",
            local_map_id: "continent",
            default_spawn: map::SPAWN_POS,
            default_camera_yaw_deg: -45,
            sky_preset: 0,
            music_track: "valdoria",
            ambience_track: "continent",
            arena_themes: [0, 1, 2],
            shows_world_atlas_toggle: true,
            grid: Grid {
                width: map::GRID_WIDTH,
                depth: map::GRID_DEPTH,
                origin: (map::ORIGIN_X_MM, map::ORIGIN_Z_MM),
                terrain: Terrain::Exported {
                    rows: &map::ROWS,
                    runs: &map::RUNS,
                    heights: &map::HEIGHTS,
                },
            },
            routines: &[],
            workshops: &MAINLAND_STATIONS,
            sites: &HARVEST_NODES,
            encounters: Encounters::Patrols,
        },
        ZoneDescriptor {
            space: SpaceId::ShrineInterior,
            id: "shrine_interior",
            display_name: "Guild Shrine",
            local_map_id: "shrine",
            default_spawn: map::SHRINE_SPAWN_POS,
            default_camera_yaw_deg: -45,
            sky_preset: 1,
            music_track: "shrine",
            ambience_track: "shrine_hall",
            arena_themes: [0; 3],
            shows_world_atlas_toggle: false,
            grid: Grid {
                width: map::SHRINE_GRID_WIDTH,
                depth: map::SHRINE_GRID_DEPTH,
                origin: (map::SHRINE_ORIGIN_X_MM, map::SHRINE_ORIGIN_Z_MM),
                terrain: Terrain::Exported {
                    rows: &map::SHRINE_ROWS,
                    runs: &map::SHRINE_RUNS,
                    heights: &map::SHRINE_HEIGHTS,
                },
            },
            routines: &[],
            workshops: &[],
            sites: &[],
            encounters: Encounters::None,
        },
        ZoneDescriptor {
            space: SpaceId::Dawnbreak,
            id: "dawnbreak",
            display_name: "Dawnbreak Isle",
            local_map_id: "dawnbreak",
            default_spawn: isle::SPAWN_POS,
            default_camera_yaw_deg: 37,
            sky_preset: 2,
            music_track: "dawnbreak",
            ambience_track: "sky_sanctuary",
            arena_themes: [3; 3],
            shows_world_atlas_toggle: true,
            grid: Grid {
                width: isle::GRID_WIDTH,
                depth: isle::GRID_DEPTH,
                origin: isle::ORIGIN,
                terrain: Terrain::Sampled(isle::sample),
            },
            routines: &isle::NPCS,
            workshops: &isle::WORKSHOPS,
            sites: &DAWNBREAK_NODES,
            encounters: Encounters::Sanctuary,
        },
    ];
}

/// Resolve a registered space in constant time.
pub const fn zone_descriptor(space: SpaceId) -> &'static ZoneDescriptor {
    if space as usize > 2 {
        &ZoneRegistry::ZONES[1]
    } else {
        &ZoneRegistry::ZONES[space as usize]
    }
}

/// Enumerate spaces in stable wire order.
pub const fn all_zones() -> &'static [ZoneDescriptor] {
    ZoneRegistry::ZONES
}

pub(crate) const fn grid(space: SpaceId) -> &'static Grid {
    &zone_descriptor(space).grid
}

pub(crate) const fn starting_zone(on_isle: bool) -> &'static ZoneDescriptor {
    zone_descriptor(if on_isle {
        SpaceId::Dawnbreak
    } else {
        SpaceId::Exterior
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FreeWorldMap as Map;
    use std::collections::BTreeSet;

    #[test]
    fn every_zone_has_a_unique_key_and_grounded_spawn() {
        let spaces = [
            SpaceId::Exterior,
            SpaceId::ShrineInterior,
            SpaceId::Dawnbreak,
        ];
        assert_eq!(all_zones().len(), spaces.len());
        let mut ids = BTreeSet::new();
        for space in spaces {
            let zone = zone_descriptor(space);
            assert_eq!(zone.space, space);
            assert!(ids.insert(zone.id));
            for key in [
                zone.id,
                zone.display_name,
                zone.local_map_id,
                zone.music_track,
                zone.ambience_track,
            ] {
                assert_ne!(key, "");
            }
            let WorldPos { x_mm, y_mm, z_mm } = zone.default_spawn;
            assert!(Map::surface_at_mm(space, x_mm, z_mm).is_walkable());
            assert_eq!(y_mm, Map::sample_height_mm(space, x_mm, z_mm));
            assert_eq!(
                Map::world_to_cell(space, x_mm, z_mm),
                Map::nearest_walkable_cell(space, x_mm, z_mm)
            );
        }
    }
}
