//! Decks and their rails, on whichever span the export has.
use super::*;

/// The first span of ten deck cells with a rail along its south side.
fn railed_span() -> (i32, i32) {
    let (x, z) = cells()
        .find(|&(x, z)| {
            z + 1 < GRID_DEPTH
                && x + 10 < GRID_WIDTH
                && (x..x + 10).all(|x| deck((x, z)) && !walkable(Exterior, x, z + 1))
        })
        .unwrap();
    Map::cell_center_mm(Exterior, x, z)
}

#[test]
fn bridge_is_continuous_at_ramps_and_rails() {
    let (x, z) = railed_span();
    let half = CELL_SIZE_MM / 2;
    for z in [z - half, z, z + half - 1] {
        let mut height = Map::sample_height_mm(Exterior, x, z);
        for x in x + 1..=x + 9 * CELL_SIZE_MM {
            let next = Map::sample_height_mm(Exterior, x, z);
            assert!(height.abs_diff(next) <= 1, "height jumped at ({x},{z})");
            height = next;
        }
    }
}

#[test]
fn steering_slides_along_rail_and_cannot_tunnel_under_large_steps() {
    let mut world = populated();
    let (x_mm, z_mm) = railed_span();
    let rail = z_mm + CELL_SIZE_MM / 2 - 1;
    player_mut(&mut world, ID).unwrap().pose.pos = WorldPos {
        x_mm,
        y_mm: Map::sample_height_mm(Exterior, x_mm, z_mm),
        z_mm,
    };
    set_player_steering(&mut world, ID, 1, 1);
    for _ in 0..10 {
        step_free_world(&mut world, 100);
    }
    let peer = &snapshot_free_world(&mut world)[0];
    assert_eq!(peer.surface, SurfaceKind::Bridge);
    assert_eq!(peer.pos.z_mm, rail);
    assert!(peer.pos.x_mm > x_mm + 1500);
    assert_eq!(peer.yaw_mrad, 1571);
    set_player_steering(&mut world, ID, 0, -1);
    step_free_world(&mut world, u16::MAX);
    let stop = snapshot_free_world(&mut world).remove(0).pos;
    assert!(stop.z_mm < rail);
    assert!(!Map::can_slide(
        Exterior,
        (stop.x_mm, stop.z_mm),
        (stop.x_mm, stop.z_mm - 1)
    ));
    for (dx, dz) in [
        (1, 0),
        (1, 1),
        (0, 1),
        (-1, 1),
        (-1, 0),
        (-1, -1),
        (0, -1),
        (i8::MAX, i8::MIN),
    ] {
        set_player_steering(&mut world, ID, dx, dz);
        for _ in 0..60 {
            step_free_world(&mut world, 100);
            let peer = &snapshot_free_world(&mut world)[0];
            assert!(Map::surface_at_mm(Exterior, peer.pos.x_mm, peer.pos.z_mm).is_walkable());
        }
    }
}
