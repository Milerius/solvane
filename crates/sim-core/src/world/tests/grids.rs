//! Every walkable cell of every baked grid can be reached and stood on.
use super::*;

#[test]
fn all_walkable_centers_are_connected_without_cutting_corners() {
    check_grid(Exterior, SPAWN_POS, (GRID_WIDTH, GRID_DEPTH));
    check_grid(
        ShrineInterior,
        SHRINE_SPAWN_POS,
        (SHRINE_GRID_WIDTH, SHRINE_GRID_DEPTH),
    );
    // Around a corner the route takes the one open side instead of the diagonal.
    let (x, z) = cells()
        .find(|&(x, z)| {
            z > 0
                && x + 1 < GRID_WIDTH
                && [(x, z), (x + 1, z - 1), (x, z - 1)].map(deck) == [true; 3]
                && !walkable(Exterior, x + 1, z)
        })
        .unwrap();
    assert_eq!(
        Map::find_path(Exterior, (x, z), (x + 1, z - 1)),
        [(x, z - 1), (x + 1, z - 1)]
    );
}

fn check_grid(space: SpaceId, spawn: WorldPos, (width, depth): (u16, u16)) {
    let grid = crate::zone_registry::grid(space);
    assert_eq!((grid.width, grid.depth), (width, depth));
    let Some(from) = Map::world_to_cell(space, spawn.x_mm, spawn.z_mm) else {
        panic!("spawn outside grid")
    };
    // Flood the grid once. A route per cell would be quadratic on a large map.
    let index = |(x, z): (u16, u16)| usize::from(z) * usize::from(width) + usize::from(x);
    let mut seen = vec![false; usize::from(width) * usize::from(depth)];
    let mut pending = vec![from];
    seen[index(from)] = true;
    while let Some((x, z)) = pending.pop() {
        let at = Map::cell_center_mm(space, x, z);
        for (dx, dz) in [(500, 0), (-500, 0), (0, 500), (0, -500)] {
            let next = (at.0 + dx, at.1 + dz);
            if let Some(cell) = Map::world_to_cell(space, next.0, next.1)
                && !seen[index(cell)]
                && Map::can_slide(space, at, next)
            {
                seen[index(cell)] = true;
                pending.push(cell);
            }
        }
    }
    let cells = (0..depth).flat_map(|z| (0..width).map(move |x| (x, z)));
    let mut count = 0;
    for (x, z) in cells.filter(|&(x, z)| walkable(space, x, z)) {
        let (px, pz) = Map::cell_center_mm(space, x, z);
        assert_eq!(Map::world_to_cell(space, px, pz), Some((x, z)));
        assert_eq!(
            Map::sample_height_mm(space, px, pz),
            i32::from(grid.cell((x, z)).1)
        );
        assert!(seen[index((x, z))], "{x},{z} is cut off");
        count += 1;
        // Spread the exact routes over the map, about a thousand of them.
        if count % (seen.len() / 5000).max(1) == 0 {
            check_route(space, spawn.y_mm, from, (x, z));
        }
    }
    assert!(count > 900);
}
