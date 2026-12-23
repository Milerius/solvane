//! Navigation against cell-centered samples in the exported XZ plane.

use std::{cmp::Reverse, collections::BinaryHeap};

use crate::{continent_map as map, terrain_codec::TerrainGrid, zone_registry::grid};
use kernel::{RegionId, SpaceId, SurfaceKind};

type Cell = (u16, u16);
const HALF: i32 = map::CELL_SIZE_MM / 2;
const MAX_STEP_MM: u16 = 260;
const NEIGHBORS: [(i16, i16); 8] = [
    (1, 0),
    (0, 1),
    (-1, 0),
    (0, -1),
    (1, 1),
    (-1, 1),
    (-1, -1),
    (1, -1),
];

impl TerrainGrid {
    fn index(&self, (x, z): Cell) -> usize {
        usize::from(z) * usize::from(self.width) + usize::from(x)
    }

    fn can_step(&self, (x, z): Cell, (nx, nz): Cell, height: i16) -> bool {
        let accessible = |cell| {
            self.sample(cell)
                .2
                .is_some_and(|h| height.abs_diff(h) <= MAX_STEP_MM)
        };
        accessible((nx, nz)) && (x == nx || z == nz || (accessible((x, nz)) && accessible((nx, z))))
    }

    fn cell_at(&self, x_mm: i32, z_mm: i32) -> Option<Cell> {
        let axis = |v: i32, origin| {
            u16::try_from(v.checked_sub(origin)?.div_euclid(map::CELL_SIZE_MM)).ok()
        };
        let x = axis(x_mm, self.origin.0)?;
        let z = axis(z_mm, self.origin.1)?;
        (x < self.width && z < self.depth).then_some((x, z))
    }

    fn center_mm(&self, (cx, cz): Cell) -> (i32, i32) {
        (
            self.origin.0 + i32::from(cx) * map::CELL_SIZE_MM + HALF,
            self.origin.1 + i32::from(cz) * map::CELL_SIZE_MM + HALF,
        )
    }

    pub(crate) fn height_mm(&self, x_mm: i32, z_mm: i32) -> i32 {
        let Some(cell @ (cx, cz)) = self.cell_at(x_mm, z_mm) else {
            return 0;
        };
        let (x, z) = self.center_mm(cell);
        // Full weight times the tallest cell does not fit an i32.
        let mut sum = 0;
        let mut weight = 0;
        for (ix, wx) in axis_weights(cx, x_mm - x) {
            for (iz, wz) in axis_weights(cz, z_mm - z) {
                if let Some(h) = self.sample((ix, iz)).2 {
                    let share = i64::from(wx * wz);
                    sum += share * i64::from(h);
                    weight += share;
                }
            }
        }
        (sum + sum.signum() * (weight / 2))
            .checked_div(weight)
            .and_then(|h| i32::try_from(h).ok())
            .unwrap_or(0)
    }
}

/// Stateless navigation across all world spaces.
pub struct FreeWorldMap;

impl FreeWorldMap {
    /// Converts a position to a cell, excluding the far edge of the grid.
    pub fn world_to_cell(space: SpaceId, x_mm: i32, z_mm: i32) -> Option<Cell> {
        grid(space).cell_at(x_mm, z_mm)
    }

    /// Returns the XZ coordinates of a cell's height sample.
    pub fn cell_center_mm(space: SpaceId, cx: u16, cz: u16) -> (i32, i32) {
        grid(space).center_mm((cx, cz))
    }

    /// Heights of the lowest and highest walkable cell.
    pub fn height_band_mm(space: SpaceId) -> (i16, i16) {
        grid(space).band
    }

    /// Returns the surface underfoot. The map boundary is solid.
    pub fn surface_at_mm(space: SpaceId, x_mm: i32, z_mm: i32) -> SurfaceKind {
        Self::world_to_cell(space, x_mm, z_mm)
            .map_or(SurfaceKind::Blocked, |c| grid(space).sample(c).0)
    }

    /// Surface level of open water, or nothing on land and under a bridge.
    pub fn water_level_mm(space: SpaceId, x_mm: i32, z_mm: i32) -> Option<i32> {
        let cell = Self::world_to_cell(space, x_mm, z_mm)?;
        let (surface, ..) = grid(space).sample(cell);
        (surface == SurfaceKind::Water).then(|| i32::from(grid(space).cell(cell).1))
    }

    /// Gets the biome at an exterior position, including open water.
    pub fn region_at_mm(x_mm: i32, z_mm: i32) -> RegionId {
        Self::region_in(SpaceId::Exterior, x_mm, z_mm)
    }

    pub(super) fn region_in(space: SpaceId, x_mm: i32, z_mm: i32) -> RegionId {
        Self::world_to_cell(space, x_mm, z_mm)
            .map_or(RegionId::Valdoria, |c| grid(space).sample(c).1)
    }

    /// Bilinearly blend walkable centers, renormalizing near water and walls.
    pub fn sample_height_mm(space: SpaceId, x_mm: i32, z_mm: i32) -> i32 {
        grid(space).height_mm(x_mm, z_mm)
    }

    /// Snaps in-grid clicks to the nearest walkable center. Ties use row-major order.
    pub fn nearest_walkable_cell(space: SpaceId, x_mm: i32, z_mm: i32) -> Option<Cell> {
        let cell = Self::world_to_cell(space, x_mm, z_mm)?;
        let g = grid(space);
        if g.sample(cell).2.is_some() {
            return Some(cell);
        }
        (0..g.depth)
            .flat_map(|z| (0..g.width).map(move |x| (x, z)))
            .filter(|&c| g.sample(c).2.is_some())
            .min_by_key(|&(x, z)| {
                let (cx, cz) = Self::cell_center_mm(space, x, z);
                i64::from(cx - x_mm).pow(2) + i64::from(cz - z_mm).pow(2)
            })
    }

    pub(super) fn can_slide(space: SpaceId, start: (i32, i32), end: (i32, i32)) -> bool {
        let cell = |(x, z)| Self::world_to_cell(space, x, z);
        let (Some(from), Some(to)) = (cell(start), cell(end)) else {
            return false;
        };
        let g = grid(space);
        from == to || g.sample(from).2.is_some_and(|h| g.can_step(from, to, h))
    }

    /// Eight-way A* with octile distance in tenths of a cell. Ties prefer the nearer goal.
    pub fn find_path(space: SpaceId, from: Cell, goal: Cell) -> Vec<Cell> {
        let mut path = Vec::new();
        PathScratch::default().find(space, from, goal, &mut path);
        path
    }
}

// One per navigation system, never one grid per traveler. Restore only cells
// reached by the previous search, including entries still on its frontier.
#[derive(Debug, Default)]
pub(super) struct PathScratch {
    routes: Vec<(u32, Cell)>,
    touched: Vec<usize>,
    frontier: BinaryHeap<Reverse<(u32, u32, Cell)>>,
}

impl PathScratch {
    pub fn find(&mut self, space: SpaceId, from: Cell, goal: Cell, path: &mut Vec<Cell>) {
        path.clear();
        let g = grid(space);
        if from == goal || g.sample(from).2.is_none() || g.sample(goal).2.is_none() {
            return;
        }
        let estimate = |(x, z): Cell| {
            let (dx, dz) = (x.abs_diff(goal.0), z.abs_diff(goal.1));
            u32::from(dx.max(dz)) * 10 + u32::from(dx.min(dz)) * 4
        };
        let Self {
            routes,
            touched,
            frontier,
        } = self;
        for i in touched.drain(..) {
            routes[i].0 = u32::MAX;
        }
        let count = usize::from(g.width) * usize::from(g.depth);
        if count > routes.len() {
            routes.resize(count, (u32::MAX, from));
        }
        routes[g.index(from)].0 = 0;
        touched.push(g.index(from));
        frontier.clear();
        let initial = estimate(from);
        frontier.push(Reverse((initial, initial, from)));
        while let Some(Reverse((total, remaining, cell @ (x, z)))) = frontier.pop() {
            let cost = routes[g.index(cell)].0;
            if cost + remaining != total {
                continue;
            }
            if cell == goal {
                let mut cursor = goal;
                while cursor != from {
                    path.push(cursor);
                    cursor = routes[g.index(cursor)].1;
                }
                path.reverse();
                return;
            }
            let Some(height) = g.sample(cell).2 else {
                continue;
            };
            for (dx, dz) in NEIGHBORS {
                let (Some(nx), Some(nz)) = (x.checked_add_signed(dx), z.checked_add_signed(dz))
                else {
                    continue;
                };
                let next = (nx, nz);
                if nx >= g.width || nz >= g.depth {
                    continue;
                }
                let index = g.index(next);
                let route = &mut routes[index];
                let candidate = cost + if dx == 0 || dz == 0 { 10 } else { 14 };
                if candidate < route.0 && g.can_step(cell, next, height) {
                    if route.0 == u32::MAX {
                        touched.push(index);
                    }
                    *route = (candidate, cell);
                    let h = estimate(next);
                    frontier.push(Reverse((candidate + h, h, next)));
                }
            }
        }
    }
}

fn axis_weights(cell: u16, offset: i32) -> [(u16, i32); 2] {
    let other = if offset < 0 {
        cell.saturating_sub(1)
    } else {
        cell + 1
    };
    [
        (cell, map::CELL_SIZE_MM - offset.abs()),
        (other, offset.abs()),
    ]
}

#[test]
fn last_exported_index_is_wider_than_an_axis() {
    let g = grid(crate::zone_registry::starting_zone(true).space);
    assert_eq!(g.index((319, 267)), 85_759);
    assert!(g.sample((320, 267)).2.is_none());
}

#[test]
fn reused_routes_match_fresh_search_across_zone_changes_and_invalid_goals()
-> Result<(), &'static str> {
    let mut scratch = PathScratch::default();
    let mut path = Vec::new();
    let mut capacity = 0;
    for cycle in 0..3 {
        for zone in crate::all_zones() {
            let space = zone.space;
            let p = zone.default_spawn;
            let from =
                FreeWorldMap::world_to_cell(space, p.x_mm, p.z_mm).ok_or("missing spawn cell")?;
            let mut ok = false;
            for step in [4_000, -3_000, 6_000, 0] {
                let Some(to) = FreeWorldMap::nearest_walkable_cell(space, p.x_mm + step, p.z_mm)
                else {
                    continue;
                };
                scratch.find(space, from, to, &mut path);
                assert_eq!(path, FreeWorldMap::find_path(space, from, to));
                ok |= !path.is_empty();
                scratch.find(space, from, (u16::MAX, u16::MAX), &mut path);
                assert_eq!(path.len(), 0);
            }
            assert!(ok, "no nonempty path for {space:?}");
        }
        if cycle == 0 {
            capacity = scratch.routes.capacity();
        }
        assert_eq!(scratch.routes.capacity(), capacity);
    }
    Ok(())
}
