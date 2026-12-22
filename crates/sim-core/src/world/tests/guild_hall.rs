//! Exercise the real room planner, steering, interpolation and client prediction.
use super::*;
use crate::zone_registry::within_reach;

const SPACE: SpaceId = ShrineInterior;

fn cell(x: i32, z: i32) -> (u16, u16) {
    Map::world_to_cell(SPACE, x, z).expect("in the guild hall")
}

#[test]
fn both_flights_and_every_room_are_reachable_from_the_south_door() {
    let spawn = SHRINE_SPAWN_POS;
    let start = cell(spawn.x_mm, spawn.z_mm);
    assert!(spawn.z_mm > 8000);
    assert!(within_reach(spawn, SHRINE_EXIT_POS));
    let mut scratch = PathScratch::default();
    let mut path = vec![];
    for (x, z, y) in [
        (250, 1750, 0),   // Wave 33 Walk There
        (250, 1250, 0),   // South edge of the relief
        (-250, -1250, 0), // North edge
        (250, -4250, 0),  // Hearth
        (-9750, 1250, 0), // Library
        (9750, 1250, 0),  // Armory
        (-4750, -8750, 3360),
        (4750, -8750, 3360),
        (250, -8750, 3360), // Guildmaster's overlook
    ] {
        let goal = cell(x, z);
        scratch.find(SPACE, start, goal, &mut path);
        assert_eq!(path.last(), Some(&goal), "unreachable {x}, {z}");
        let mut previous = 0;
        for &(cx, cz) in &path {
            let (px, pz) = Map::cell_center_mm(SPACE, cx, cz);
            let h = Map::sample_height_mm(SPACE, px, pz);
            assert!((0..=240).contains(&(h - previous)));
            if (1..3360).contains(&h) {
                assert!((4000..6000).contains(&px.abs()));
                if x.abs() == 4750 {
                    assert_eq!(px.signum(), x.signum());
                }
            }
            previous = h;
        }
        assert_eq!(previous, y);
    }
}

#[test]
fn table_click_stops_within_quest_reach_and_leaves_a_walkable_circuit() {
    assert_eq!((SHRINE_MAP_POS.x_mm, SHRINE_MAP_POS.z_mm), (0, 0));
    assert!(!Map::surface_at_mm(SPACE, 0, 0).is_walkable());
    let mut world = populated();
    player_mut(&mut world, ID).unwrap().pose.pos = SHRINE_ENTRANCE_POS;
    assert_eq!(toggle_shrine_door(&mut world, ID), Ok(SPACE));
    let path = set_player_destination(&mut world, ID, 0, 0);
    assert!(
        path.last()
            .is_some_and(|&(x, z)| x * x + z * z <= 1500 * 1500)
    );
    step_free_world(&mut world, 6000);
    let at = player_state(&mut world, ID).unwrap().pos;
    assert_eq!(path.last(), Some(&(at.x_mm, at.z_mm)));
    assert!(within_reach(at, SHRINE_MAP_POS));
    for x_mm in [-750, -250, 250, 750] {
        for z_mm in [-1250, 1250] {
            assert!(Map::surface_at_mm(SPACE, x_mm, z_mm).is_walkable());
            assert!(within_reach(
                WorldPos {
                    x_mm,
                    y_mm: 0,
                    z_mm
                },
                SHRINE_MAP_POS
            ));
        }
    }
    for (a, b) in [(0, 1750), (1750, 0), (0, -1750), (-1750, 0)] {
        assert!(Map::surface_at_mm(SPACE, a, b).is_walkable());
    }
}

#[test]
fn stairs_interpolate_continuously_across_cell_seams_and_both_landings() {
    for x in [-5999, -5000, -4001, 4000, 5000, 5999] {
        for mm in (-500..=7500).step_by(5) {
            let z = -250 - mm;
            assert!(Map::surface_at_mm(SPACE, x, z).is_walkable());
            let h = Map::sample_height_mm(SPACE, x, z);
            assert_eq!(h, (mm.clamp(0, 7000) * 12 + 12) / 25, "{x}, {z}");
        }
    }
}

#[test]
fn walls_rails_and_furnishings_are_solid_from_both_sides() {
    for sign in [-1, 1] {
        for (x, z) in [
            (3500, -3250),
            (6250, -3250),
            (6500, 5750),
            (12750, 0),
            (3750, 5500),
            (0, -6250),
            (2250, -7250),
            (0, -10500),
        ] {
            assert!(
                !Map::surface_at_mm(SPACE, x * sign, z).is_walkable(),
                "{x}, {z}"
            );
        }
        assert!(Map::surface_at_mm(SPACE, sign * 6500, 1500).is_walkable());
    }
    for (x, z) in [(-9250, -2500), (-10000, 5000), (8250, -3750), (9750, 5000)] {
        assert!(!Map::surface_at_mm(SPACE, x, z).is_walkable());
    }
}

fn enter_hall() -> Result<(World, FreePlayer), &'static str> {
    let mut world = populated();
    player_mut(&mut world, ID).ok_or("hero")?.pose.pos = SHRINE_ENTRANCE_POS;
    assert_eq!(toggle_shrine_door(&mut world, ID)?, SPACE);
    let hero = player_state(&mut world, ID).ok_or("hero")?;
    assert_eq!(hero.pos, SHRINE_SPAWN_POS);
    let mut local = FreePlayer::predicted("Mira".into(), hero.appearance, hero.equipment)?;
    local.space = SPACE;
    local.pos = hero.pos;
    Ok((world, local))
}

fn walk(world: &mut World, local: &mut FreePlayer, (x, z): (i32, i32)) -> Result<(), &'static str> {
    let predicted = local.destination(x, z)?;
    assert_eq!(predicted, try_set_player_destination(world, ID, x, z)?);
    assert_eq!(predicted.last(), Some(&(x, z)));
    for dt in [16, 17, 17, 33, 67, 50].into_iter().cycle().take(600) {
        let previous = local.pos;
        local.step_on_foot(dt);
        step_free_world(world, dt);
        let server = player_state(world, ID).ok_or("hero")?;
        assert_eq!(local.pos, server.pos);
        assert_eq!(local.surface, server.surface);
        let at = server.pos;
        assert!(server.surface.is_walkable());
        assert_eq!(server.surface, Map::surface_at_mm(SPACE, at.x_mm, at.z_mm));
        assert_eq!(at.y_mm, Map::sample_height_mm(SPACE, at.x_mm, at.z_mm));
        // Integer movement can round at a waypoint. Vertical travel cannot
        // exceed the 12:25 slope even when a frame crosses a cell seam.
        let dz = previous.z_mm.abs_diff(at.z_mm);
        assert!(dz <= u32::from(dt) * u32::from(RUN_MM_S) / 1000 + 2);
        assert!(previous.y_mm.abs_diff(at.y_mm) <= dz * 12 / 25 + 1);
        if !server.moving {
            assert_eq!((at.x_mm, at.z_mm), (x, z));
            return Ok(());
        }
    }
    Err("guild route did not finish")
}

#[test]
fn each_walkable_cell_supports_a_predicted_round_trip_from_the_door() -> Result<(), &'static str> {
    let (mut world, mut local) = enter_hall()?;
    let start = (local.pos.x_mm, local.pos.z_mm);
    for z in 0..SHRINE_GRID_DEPTH {
        for x in 0..SHRINE_GRID_WIDTH {
            let goal = Map::cell_center_mm(SPACE, x, z);
            if goal != start && walkable(SPACE, x, z) {
                walk(&mut world, &mut local, goal)?;
                walk(&mut world, &mut local, start)?;
            }
        }
    }
    Ok(())
}

#[test]
fn room_and_prediction_match_on_stairs_across_gallery_and_back() -> Result<(), &'static str> {
    let (mut world, mut local) = enter_hall()?;
    for goal in [(-4750, -8750), (4750, -8750), (4750, 1250), (250, 8750)] {
        walk(&mut world, &mut local, goal)?;
    }
    assert_eq!(toggle_shrine_door(&mut world, ID), Ok(Exterior));
    assert_eq!(
        player_state(&mut world, ID).ok_or("hero")?.pos,
        SHRINE_ENTRANCE_POS
    );
    Ok(())
}

#[test]
fn the_entire_table_perimeter_answers_at_zero_network_grace() {
    let spawn = SHRINE_SPAWN_POS;
    let from = cell(spawn.x_mm, spawn.z_mm);
    let mut count = 0;
    for x_mm in (-1750_i32..=1750).step_by(500) {
        for z_mm in (-1250_i32..=1250).step_by(500) {
            let at = WorldPos {
                x_mm,
                z_mm,
                y_mm: 0,
            };
            if x_mm.abs() < 1500 && z_mm.abs() < 1000 {
                assert!(!Map::surface_at_mm(SPACE, x_mm, z_mm).is_walkable());
            } else {
                let to = cell(x_mm, z_mm);
                assert_eq!(Map::find_path(SPACE, from, to).last(), Some(&to));
                assert!(story_in_reach(SPACE, (0, 0), at, 0, 0));
                count += 1;
            }
        }
    }
    assert_eq!(count, 24);
    let front = WorldPos {
        x_mm: 250,
        y_mm: 0,
        z_mm: 1750,
    };
    assert!(story_in_reach(SPACE, (0, 0), front, 0, 0));
    assert_eq!(crate::zone_registry::story_reach_mm(SPACE), 3000);
}

#[test]
fn steering_cannot_escape_through_the_gallery_rail_or_jump_between_levels()
-> Result<(), &'static str> {
    let mut world = populated();
    let mut hero = player_mut(&mut world, ID).ok_or("hero")?;
    for (x_mm, z_mm, dx, dz, limit) in [
        (250, -8250, 0, 1, (250, -8001)),
        (4750, -3750, -1, 0, (4000, -3750)),
        (4750, -3750, 1, 0, (5999, -3750)),
        (-4750, -3750, 1, 0, (-4001, -3750)),
        (-4750, -3750, -1, 0, (-6000, -3750)),
    ] {
        let y_mm = Map::sample_height_mm(SPACE, x_mm, z_mm);
        hero.arrive(SPACE, WorldPos { x_mm, y_mm, z_mm });
        hero.gait.steer(dx, dz);
        hero.step_on_foot(2000);
        let at = hero.pose.pos;
        assert_eq!((at.x_mm, at.z_mm), limit);
        assert_eq!(at.y_mm, y_mm);
    }
    Ok(())
}
