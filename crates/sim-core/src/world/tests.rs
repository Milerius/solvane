use super::*;
mod crowd;
mod guild_hall;
mod lifecycle;
use crate::{POND_CENTER, SHRINE_DOOR_POS, WAYSTONE_ARCH_POS, continent_map::*};
use FreeWorldMap as Map;
use SpaceId::{Exterior, ShrineInterior};

const ID: CharId = CharId(1);

fn populated() -> World {
    let mut world = spawn_valdoria_world();
    add_free_player(&mut world, ID, "Mira".into(), ClassId::AEGISWARDEN);
    world
}

#[test]
fn spawn_is_grounded_and_ids_are_unique() {
    let mut world = populated();
    let player = add_free_player(&mut world, ID, "Other".into(), ClassId::RIFTWEAVER);
    assert_eq!(player.name, "Mira");
    assert_eq!(player.pos, SPAWN_POS);
    assert!(player.surface.is_walkable());
    assert_eq!(
        player.pos.y_mm,
        Map::sample_height_mm(Exterior, player.pos.x_mm, player.pos.z_mm)
    );
    assert_eq!(snapshot_free_world(&mut world), [player]);
    remove_free_player(&mut world, ID);
    assert_eq!(snapshot_free_world(&mut world), []);
}

#[test]
fn edges_are_half_open_and_invalid_inputs_are_solid() {
    assert_eq!(Map::world_to_cell(Exterior, -14000, -31000), Some((0, 0)));
    assert_eq!(Map::world_to_cell(Exterior, 33999, 10999), Some((95, 83)));
    for (x, z) in [
        (-14001, 0),
        (34000, 0),
        (0, -31001),
        (0, 11000),
        (i32::MAX, i32::MIN),
    ] {
        assert_eq!(Map::world_to_cell(Exterior, x, z), None);
        assert_eq!(Map::surface_at_mm(Exterior, x, z), SurfaceKind::Blocked);
        assert_eq!(Map::nearest_walkable_cell(Exterior, x, z), None);
        assert_eq!(Map::sample_height_mm(Exterior, x, z), 0);
    }
    assert_eq!(Map::find_path(Exterior, (20, 63), (u16::MAX, 0)), []);
    assert_eq!(Map::find_path(Exterior, (20, 63), (28, 68)), []);
    assert_eq!(
        Map::surface_at_mm(Exterior, 250, 1501),
        SurfaceKind::Blocked
    );
    assert_eq!(
        Map::nearest_walkable_cell(Exterior, 250, 1501),
        Some((28, 64))
    );
    assert_eq!(
        Map::surface_at_mm(Exterior, POND_CENTER.x_mm, POND_CENTER.z_mm),
        SurfaceKind::Water
    );
}

fn walkable(space: SpaceId, x: u16, z: u16) -> bool {
    let (x, z) = Map::cell_center_mm(space, x, z);
    Map::surface_at_mm(space, x, z).is_walkable()
}

#[test]
fn all_walkable_centers_are_connected_without_cutting_corners() {
    check_grid(Exterior, SPAWN_POS, GRID_WIDTH, GRID_DEPTH, &HEIGHTS);
    check_grid(
        ShrineInterior,
        SHRINE_SPAWN_POS,
        SHRINE_GRID_WIDTH,
        SHRINE_GRID_DEPTH,
        &SHRINE_HEIGHTS,
    );
    assert_eq!(
        Map::find_path(Exterior, (21, 65), (22, 64)),
        [(21, 64), (22, 64)]
    );
}

fn check_grid(space: SpaceId, spawn: WorldPos, width: u16, depth: u16, heights: &[i16]) {
    let Some(from) = Map::world_to_cell(space, spawn.x_mm, spawn.z_mm) else {
        panic!("spawn outside grid")
    };
    let mut count = 0;
    for z in 0..depth {
        for x in 0..width {
            let (px, pz) = Map::cell_center_mm(space, x, z);
            assert_eq!(Map::world_to_cell(space, px, pz), Some((x, z)));
            if !walkable(space, x, z) {
                continue;
            }
            assert_eq!(
                Map::sample_height_mm(space, px, pz),
                i32::from(heights[count])
            );
            count += 1;
            let mut prev = from;
            let mut height = spawn.y_mm;
            for (cx, cz) in Map::find_path(space, from, (x, z)) {
                assert!(prev.0.abs_diff(cx) <= 1 && prev.1.abs_diff(cz) <= 1);
                assert_ne!(prev, (cx, cz));
                assert!(
                    walkable(space, cx, cz)
                        && walkable(space, prev.0, cz)
                        && walkable(space, cx, prev.1)
                );
                let (mx, mz) = Map::cell_center_mm(space, cx, cz);
                let next = Map::sample_height_mm(space, mx, mz);
                assert!(height.abs_diff(next) <= 260);
                height = next;
                prev = (cx, cz);
            }
            assert_eq!(prev, (x, z));
        }
    }
    assert_eq!(count, heights.len());
}

#[test]
fn click_routes_reach_bridge_arch_shrine_and_oak_meadow() {
    for (x, z) in [
        (250, 750),
        (WAYSTONE_ARCH_POS.x_mm, WAYSTONE_ARCH_POS.z_mm),
        (SHRINE_DOOR_POS.x_mm, SHRINE_DOOR_POS.z_mm),
        (-6750, 1750),
    ] {
        let mut world = populated();
        let path = set_player_destination(&mut world, ID, x, z);
        let Some((cx, cz)) = Map::world_to_cell(Exterior, x, z) else {
            panic!("landmark outside grid")
        };
        let center = Map::cell_center_mm(Exterior, cx, cz);
        assert_eq!(path.last(), Some(&center));
        for _ in 0..60 {
            step_free_world(&mut world, 100);
            let peer = &snapshot_free_world(&mut world)[0];
            assert!(peer.surface.is_walkable());
            assert_eq!(
                peer.pos.y_mm,
                Map::sample_height_mm(Exterior, peer.pos.x_mm, peer.pos.z_mm)
            );
            if !peer.moving {
                break;
            }
        }
        let peer = &snapshot_free_world(&mut world)[0];
        assert!(!peer.moving);
        assert_eq!((peer.pos.x_mm, peer.pos.z_mm), center);
    }
}

#[test]
fn bridge_is_continuous_at_ramps_and_rails() {
    for z in [-500, 0, 750, 1499] {
        assert_eq!(Map::sample_height_mm(Exterior, -2000, z), 97);
        assert_eq!(Map::sample_height_mm(Exterior, 0, z), 366);
        let mut height = Map::sample_height_mm(Exterior, -2500, z);
        for x in -2499..=2500 {
            let next = Map::sample_height_mm(Exterior, x, z);
            assert!(height.abs_diff(next) <= 1, "height jumped at ({x},{z})");
            height = next;
        }
    }
}

#[test]
fn steering_slides_along_rail_and_cannot_tunnel_under_large_steps() {
    let mut world = populated();
    set_player_destination(&mut world, ID, -1750, 1250);
    step_free_world(&mut world, 1000);
    set_player_steering(&mut world, ID, 1, 1);
    for _ in 0..10 {
        step_free_world(&mut world, 100);
    }
    let peer = &snapshot_free_world(&mut world)[0];
    assert_eq!(peer.surface, SurfaceKind::Bridge);
    assert_eq!(peer.pos.z_mm, 1499);
    assert!(peer.pos.x_mm > 500);
    assert_eq!(peer.yaw_mrad, 1571);
    set_player_steering(&mut world, ID, 0, -1);
    step_free_world(&mut world, u16::MAX);
    assert_eq!(snapshot_free_world(&mut world)[0].pos.z_mm, -500);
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

#[test]
fn replay_is_identical_across_ecs_insertion_orders() {
    let mut a = populated();
    let mut b = spawn_valdoria_world();
    for world in [&mut a, &mut b] {
        add_free_player(world, CharId(2), "Lune".into(), ClassId::RIFTWEAVER);
        add_free_player(world, ID, "Mira".into(), ClassId::AEGISWARDEN);
        set_player_destination(world, ID, 5250, -250);
        set_player_steering(world, CharId(2), -40, 75);
    }
    for tick in 1..=70 {
        for world in [&mut a, &mut b] {
            if tick == 25 {
                set_player_steering(world, ID, -1, 0);
                set_player_destination(world, CharId(2), -1750, -4680);
                set_player_class(world, ID, ClassId::RIFTWEAVER);
            }
            step_free_world(world, 100);
            assert_eq!(world.resource::<FreeWorldClock>().tick, tick);
        }
        assert_eq!(snapshot_free_world(&mut a), snapshot_free_world(&mut b));
    }
}

#[test]
fn steering_speed_is_independent_of_stick_magnitude() {
    let mut keyboard = populated();
    let mut stick = populated();
    set_player_steering(&mut keyboard, ID, 1, 1);
    set_player_steering(&mut stick, ID, 127, 127);
    step_free_world(&mut keyboard, 100);
    step_free_world(&mut stick, 100);
    let peers = snapshot_free_world(&mut keyboard);
    assert_eq!(peers, snapshot_free_world(&mut stick));
    let pos = peers[0].pos;
    let distance =
        ((pos.x_mm - SPAWN_POS.x_mm).pow(2) + (pos.z_mm - SPAWN_POS.z_mm).pow(2)).isqrt();
    assert!(distance.abs_diff(440) <= 1);
}

#[test]
fn bucket_boundaries_are_inclusive_with_negative_coordinates_and_space_isolation() {
    let mut world = populated();
    let mut viewer = snapshot_free_world(&mut world).remove(0);
    viewer.pos.x_mm = -1;
    viewer.pos.z_mm = -1;
    let at = |id, x_mm, z_mm, space| WorldPeerState {
        char_id: CharId(id),
        pos: WorldPos {
            x_mm,
            z_mm,
            y_mm: 0,
        },
        space,
        ..viewer.clone()
    };
    // Bucket (-1,-1) sees (-7,-7) through (5,5), including both corners.
    let peers = [
        viewer.clone(),
        at(2, -28_000, -28_000, Exterior),
        at(3, 23_999, 23_999, Exterior),
        at(4, -28_001, 0, Exterior),
        at(5, 0, 24_000, Exterior),
        at(6, -1, -1, ShrineInterior),
        at(8, -1, -1, SpaceId::Dawnbreak),
        at(9, -1, -2, SpaceId::Dawnbreak),
    ];
    let index = SpatialIndex::new(&peers);
    let ids = |id| {
        index
            .snapshot_for_viewer(CharId(id))
            .into_iter()
            .map(|p| p.char_id.0)
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(1), [1, 3, 2]);
    assert_eq!(ids(6), [6]);
    assert_eq!(ids(7), []);
    assert_eq!(ids(8), [8, 9]);
    assert_eq!(ids(9), [9, 8]);
}

#[test]
fn crowded_bucket_keeps_the_viewer_and_nearest_peers_in_stable_order() {
    let mut world = populated();
    for n in 2..=70 {
        add_free_player(&mut world, CharId(n), n.to_string(), ClassId::AEGISWARDEN);
    }
    let id = CharId(70);
    let tied = snapshot_for_viewer(&mut world, id);
    assert_eq!(tied.len(), 32);
    assert_eq!(tied[0].char_id, id);
    assert_eq!(tied[31].char_id, CharId(31));
    for (identity, mut player) in world
        .query::<(&ActorIdentity, &mut WorldTransform)>()
        .iter_mut(&mut world)
    {
        player.pos.x_mm -= i32::try_from(identity.char_id.0).unwrap_or_default() * 10;
    }
    let mut peers = snapshot_free_world(&mut world);
    let near = snapshot_for_viewer(&mut world, id);
    assert_eq!(near.len(), 32);
    assert_eq!(near[31].char_id, CharId(39));
    assert!(
        near.windows(2)
            .all(|pair| pair[0].char_id > pair[1].char_id)
    );
    peers.reverse();
    assert_eq!(near, SpatialIndex::new(&peers).snapshot_for_viewer(id));
}

#[test]
fn northern_bridge_attunes_aethelwood_and_fast_travel_clears_steering() {
    let mut world = populated();
    let (target, arch) = WAYSTONES[2];
    assert_eq!(
        warp_waystone(&mut world, ID, target),
        Err("waystone_locked")
    );
    let path = set_player_destination(&mut world, ID, arch.x_mm, arch.z_mm);
    assert!(
        path.iter().any(
            |&(x, z)| z == -10_250 && Map::surface_at_mm(Exterior, x, z) == SurfaceKind::Bridge
        )
    );
    step_free_world(&mut world, 20_000);
    let peer = &snapshot_free_world(&mut world)[0];
    assert_eq!(peer.region, target);
    assert_eq!(peer.attuned_mask, RegionId::Valdoria.bit() | target.bit());
    set_player_steering(&mut world, ID, 1, 1);
    assert_eq!(warp_waystone(&mut world, ID, RegionId::Valdoria), Ok(()));
    assert_eq!(warp_waystone(&mut world, ID, target), Ok(()));
    let before = snapshot_free_world(&mut world);
    assert!(before[0].surface.is_walkable());
    assert_eq!(before[0].region, target);
    step_free_world(&mut world, 1000);
    assert_eq!(before, snapshot_free_world(&mut world));
}

#[test]
fn skiff_retraces_the_water_route_and_handles_whole_cycles() {
    use kernel::SkiffPhase;
    let mut world = populated();
    let mut outbound = Vec::new();
    step_free_world(&mut world, 4000);
    for _ in 0..120 {
        let skiff = *world.resource::<SkiffState>();
        assert_eq!(skiff.phase, SkiffPhase::SailingToAethelwood);
        assert_eq!(
            Map::surface_at_mm(Exterior, skiff.pos.x_mm, skiff.pos.z_mm),
            SurfaceKind::Water
        );
        outbound.push(skiff.pos);
        step_free_world(&mut world, 100);
    }
    assert_eq!(world.resource::<SkiffState>().pos, SKIFF_AETHELWOOD_WATER);
    for point in SKIFF_WAYPOINTS {
        assert!(
            outbound
                .iter()
                .any(|p| p.x_mm.abs_diff(point.x_mm) < 110 && p.z_mm.abs_diff(point.z_mm) < 110)
        );
    }
    step_free_world(&mut world, 4000);
    for pos in outbound.into_iter().rev() {
        assert_eq!(
            world.resource::<SkiffState>().phase,
            SkiffPhase::SailingToSolmere
        );
        step_free_world(&mut world, 100);
        assert_eq!(world.resource::<SkiffState>().pos, pos);
    }
    assert_eq!(*world.resource::<SkiffState>(), SkiffState::default());
    step_free_world(&mut world, 64_000);
    assert_eq!(*world.resource::<SkiffState>(), SkiffState::default());
}

#[test]
fn shrine_routes_stay_inside_and_exit_requires_approaching_the_door() {
    let mut world = populated();
    let entry = SHRINE_ENTRANCE_POS;
    set_player_destination(&mut world, ID, entry.x_mm, entry.z_mm);
    step_free_world(&mut world, 5_000);
    assert_eq!(toggle_shrine_door(&mut world, ID), Ok(ShrineInterior));
    let route = set_player_destination(&mut world, ID, -9750, 1250);
    assert_eq!(route.last(), Some(&(-9750, 1250)));
    step_free_world(&mut world, 4_000);
    assert_eq!(toggle_shrine_door(&mut world, ID), Err("travel_too_far"));
    let hall = snapshot_free_world(&mut world);
    assert_eq!(hall[0].space, ShrineInterior);
    assert_eq!((hall[0].pos.x_mm, hall[0].pos.z_mm), (-9750, 1250));
    set_player_destination(&mut world, ID, SHRINE_EXIT_POS.x_mm, SHRINE_EXIT_POS.z_mm);
    step_free_world(&mut world, 4_000);
    assert_eq!(toggle_shrine_door(&mut world, ID), Ok(Exterior));
    assert_eq!(snapshot_free_world(&mut world)[0].pos, entry);
}

#[test]
fn return_crossing_cancels_the_route_and_lands_at_solmere() {
    let mut world = populated();
    let pier = SKIFF_AETHELWOOD_DOCK;
    set_player_destination(&mut world, ID, pier.x_mm, pier.z_mm);
    step_free_world(&mut world, 16_000);
    assert_eq!(snapshot_free_world(&mut world)[0].pos, pier);
    set_player_destination(&mut world, ID, SPAWN_POS.x_mm, SPAWN_POS.z_mm);
    assert_eq!(toggle_skiff_boarding(&mut world, ID), Ok(true));
    assert_eq!(
        try_set_player_destination(&mut world, ID, 0, 0),
        Err("skiff_aboard")
    );
    step_free_world(&mut world, 16_000);
    assert_eq!(toggle_skiff_boarding(&mut world, ID), Ok(false));
    step_free_world(&mut world, 500);
    let landed = snapshot_free_world(&mut world);
    assert_eq!(landed[0].pos, SKIFF_SOLMERE_DOCK);
    assert_eq!(landed[0].region, RegionId::Solmere);
    assert!(!landed[0].moving);
}

#[test]
fn appearance_changes_validate_before_mutation_and_preserve_motion() -> Result<(), &'static str> {
    let mut world = populated();
    assert!(world.contains_resource::<HarvestLedger>());
    assert!(world.contains_resource::<EmoteLedger>());
    set_player_steering(&mut world, ID, 1, 0);
    step_free_world(&mut world, 100);
    let initial = snapshot_free_world(&mut world).remove(0);
    for class in ClassId::PLAYABLE {
        let bytes = kernel::dye_catalog::default_appearance(class).to_bytes();
        let equipment = [3, 0, 1, 2];
        set_player_appearance(&mut world, ID, bytes, equipment, None)?;
        let current = snapshot_free_world(&mut world);
        assert_eq!(current[0].appearance, bytes);
        assert_eq!(current[0].equipment, equipment);
        assert_eq!(
            set_player_appearance(&mut world, ID, [0; 12], [0, 4, 0, 0], Some("Other".into())),
            Err("invalid_appearance")
        );
        assert_eq!(current[0].class, class);
        assert_eq!(current[0].name, "Mira");
        assert_eq!(current[0].pos, initial.pos);
        assert!(current[0].moving);
        for bad in [" ", "bad\nname", "123456789012345678901"] {
            assert_eq!(
                set_player_appearance(&mut world, ID, [0; 12], equipment, Some(bad.into())),
                Err("invalid_name")
            );
        }
        let mut bad = bytes;
        bad[8] = 64;
        assert_eq!(
            set_player_appearance(&mut world, ID, bad, equipment, Some("Other".into())),
            Err("invalid_appearance")
        );
        assert_eq!(snapshot_free_world(&mut world), current);
    }
    for id in [5, 7, u8::MAX] {
        let mut bad = [0; 12];
        bad[0] = id;
        assert_eq!(
            add_free_player_with_appearance(&mut world, CharId(2), "Other".into(), bad, None),
            Err("invalid_class")
        );
    }
    assert_eq!(snapshot_free_world(&mut world).len(), 1);
    Ok(())
}

#[test]
fn joins_default_only_missing_or_invalid_equipment() -> Result<(), &'static str> {
    let class = ClassId::HEARTHDRUID;
    let look = kernel::dye_catalog::default_appearance(class).to_bytes();
    let default = kernel::dye_catalog::default_equipment(class).to_bytes();
    for (equipment, expected) in [
        (None, default),
        (Some([0, 0, 9, 0]), default),
        (Some([0; 4]), [0; 4]),
        (Some([1, 0, 3, 2]), [1, 0, 3, 2]),
    ] {
        let mut world = spawn_valdoria_world();
        let p = add_free_player_with_appearance(&mut world, ID, "Mira".into(), look, equipment)?;
        assert_eq!(p.equipment, expected);
        assert_eq!(snapshot_free_world(&mut world)[0].equipment, expected);
    }
    Ok(())
}
