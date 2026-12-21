use super::*;

#[test]
fn distinct_obstacles_and_all_twelve_pads_follow_the_snapshot() {
    let (client, _) = crate::world_state::tests::joined();
    let mut b = crate::world_state::tests::encounter();
    b.phase = proto::BattlePhase::Placement;
    b.board_id = kernel::BoardId(1);
    b.placement_slots = [0, 1, 2, 3, 4, 5].map(|x| Cell::new(x, 12));
    b.red_slots = [7, 8, 9, 10, 11, 12].map(|x| Cell::new(x, 0));
    b.walkable_mask[0] = 0x1f80;
    b.walkable_mask[12] = 0x3f;
    b.pit_mask[12] = 1 << 9;
    b.pillar_mask[12] = 1 << 10;
    let mode = |cell: Cell| {
        let mask = b.walkable_mask[usize::try_from(cell.y).unwrap_or_default()];
        Patch::new(&b, cell.x, cell.y, mask).mode(&client.state(), &b)
    };
    assert_eq!(b.placement_slots.map(mode), [43; 6]);
    assert_eq!(b.red_slots.map(mode), [47; 6]);
    assert_eq!(mode(Cell::new(9, 12)), 46);
    assert_eq!(mode(Cell::new(10, 12)), 45);
    assert_eq!(mode(Cell::new(11, 12)), 0);
}

#[test]
fn all_ring_subdivisions_follow_the_island_plane() {
    let mut b = crate::world_state::tests::encounter();
    b.mob_id = sim_core::HOLLOW_ECHO.id;
    b.board_id = kernel::BoardId(1);
    b.origin = sim_core::HOLLOW_ECHO.pos;
    b.origin.x_mm -= 6000;
    b.origin.z_mm -= 6000;
    for z in 0..13 {
        for x in 0..13 {
            let patch = Patch::new(&b, x, z, 8191);
            assert!((patch.center.y - 1.0).abs() < 0.00001);
            assert!(patch.heights.iter().all(|h| (h - 1.0).abs() < 0.00001));
        }
    }
}
