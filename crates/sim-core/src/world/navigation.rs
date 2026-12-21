//! Navigation against cell-centered samples in the exported XZ plane.

use std::{cmp::Reverse, collections::BinaryHeap};

use crate::{
    continent_map as map,
    zone_registry::{Grid, grid},
};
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

impl Grid {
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
}

/// Stateless navigation across all world spaces.
pub struct FreeWorldMap;

impl FreeWorldMap {
    /// Converts a position to a cell, excluding the far edge of the grid.
    pub fn world_to_cell(space: SpaceId, x_mm: i32, z_mm: i32) -> Option<Cell> {
        let g = grid(space);
        let axis = |v: i32, origin| {
            u16::try_from(v.checked_sub(origin)?.div_euclid(map::CELL_SIZE_MM)).ok()
        };
        let x = axis(x_mm, g.origin.0)?;
        let z = axis(z_mm, g.origin.1)?;
        (x < g.width && z < g.depth).then_some((x, z))
    }

    /// Returns the XZ coordinates of a cell's height sample.
    pub fn cell_center_mm(space: SpaceId, cx: u16, cz: u16) -> (i32, i32) {
        let (x, z) = grid(space).origin;
        (
            x + i32::from(cx) * map::CELL_SIZE_MM + HALF,
            z + i32::from(cz) * map::CELL_SIZE_MM + HALF,
        )
    }

    /// Returns the surface underfoot. The map boundary is solid.
    pub fn surface_at_mm(space: SpaceId, x_mm: i32, z_mm: i32) -> SurfaceKind {
        Self::world_to_cell(space, x_mm, z_mm)
            .map_or(SurfaceKind::Blocked, |c| grid(space).sample(c).0)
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
        let Some((cx, cz)) = Self::world_to_cell(space, x_mm, z_mm) else {
            return 0;
        };
        let (x, z) = Self::cell_center_mm(space, cx, cz);
        let mut sum = 0;
        let mut weight = 0;
        for (ix, wx) in axis_weights(cx, x_mm - x) {
            for (iz, wz) in axis_weights(cz, z_mm - z) {
                if let Some(h) = grid(space).sample((ix, iz)).2 {
                    sum += wx * wz * i32::from(h);
                    weight += wx * wz;
                }
            }
        }
        (sum + sum.signum() * (weight / 2))
            .checked_div(weight)
            .unwrap_or(0)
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
        let g = grid(space);
        if from == goal || g.sample(from).2.is_none() || g.sample(goal).2.is_none() {
            return vec![];
        }
        let estimate = |(x, z): Cell| {
            let (dx, dz) = (x.abs_diff(goal.0), z.abs_diff(goal.1));
            u32::from(dx.max(dz)) * 10 + u32::from(dx.min(dz)) * 4
        };
        let mut routes = vec![(u32::MAX, from); usize::from(g.width) * usize::from(g.depth)];
        routes[g.index(from)].0 = 0;
        let mut frontier = BinaryHeap::from([Reverse((estimate(from), estimate(from), from))]);
        while let Some(Reverse((total, remaining, cell @ (x, z)))) = frontier.pop() {
            let cost = routes[g.index(cell)].0;
            if cost + remaining != total {
                continue;
            }
            if cell == goal {
                let mut path = vec![];
                let mut cursor = goal;
                while cursor != from {
                    path.push(cursor);
                    cursor = routes[g.index(cursor)].1;
                }
                path.reverse();
                return path;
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
                let route = &mut routes[g.index(next)];
                let candidate = cost + if dx == 0 || dz == 0 { 10 } else { 14 };
                if candidate < route.0 && g.can_step(cell, next, height) {
                    *route = (candidate, cell);
                    let h = estimate(next);
                    frontier.push(Reverse((candidate + h, h, next)));
                }
            }
        }
        vec![]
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
