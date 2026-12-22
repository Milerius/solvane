use super::*;
use crate::{
    FreePlayer, WorldPeerState, add_free_player, continent_map::*, player_state, restore_position,
    set_player_run_mode, set_player_steering, snapshot_free_world, spawn_valdoria_world,
    step_free_world, toggle_shrine_door, toggle_skiff_boarding, world::player_mut,
};
use kernel::ClassId;

const ID: CharId = CharId(1);

fn rider(mount: Option<Mount>) -> World {
    let mut world = spawn_valdoria_world();
    add_free_player(&mut world, ID, "Mira".into(), ClassId::AEGISWARDEN);
    equip_mount(&mut world, ID, mount);
    world
}

fn hero(world: &mut World) -> Result<WorldPeerState, &'static str> {
    player_state(world, ID).ok_or("hero")
}

// Planar distance of one 100 ms step due south from the spawn.
fn stride(world: &mut World) -> Result<u32, &'static str> {
    let from = hero(world)?.pos;
    set_player_steering(world, ID, 0, 1);
    step_free_world(world, 100);
    let to = hero(world)?.pos;
    Ok((to.x_mm - from.x_mm)
        .pow(2)
        .cast_unsigned()
        .wrapping_add((to.z_mm - from.z_mm).pow(2).cast_unsigned())
        .isqrt())
}

#[test]
fn each_mount_scales_the_authoritative_and_predicted_step_alike() -> Result<(), &'static str> {
    for (mount, run, walk) in [
        (Mount::SunStrider, 616, 364),
        (Mount::ReefSkimmer, 638, 377),
        (Mount::SkyDrake, 682, 403),
    ] {
        for (sprint, expected) in [(true, run), (false, walk)] {
            let mut world = rider(Some(mount));
            set_player_run_mode(&mut world, ID, sprint);
            assert!(toggle_mount(&mut world, ID)?.mounted);
            let start = hero(&mut world)?;
            let mut local =
                FreePlayer::predicted("Mira".into(), start.appearance, start.equipment)?;
            local.space = start.space;
            local.pos = start.pos;
            local.set_run_mode(sprint);
            local.set_ride(start.ride);
            local.steer(0, 1);
            local.step_on_foot(100);
            assert_eq!(stride(&mut world)?, expected);
            assert_eq!(local.pos, hero(&mut world)?.pos);
        }
    }
    Ok(())
}

#[test]
fn unmounted_input_never_exceeds_the_running_speed() -> Result<(), &'static str> {
    // Steering carries a direction, not a speed. Every forged magnitude is
    // normalized, and an empty or idle saddle grants nothing.
    for mount in [None, Some(Mount::SkyDrake)] {
        for (x, z) in [(i8::MIN, i8::MIN), (127, 127), (0, 127), (-1, 0), (0, 1)] {
            let mut world = rider(mount);
            let from = hero(&mut world)?.pos;
            set_player_steering(&mut world, ID, x, z);
            step_free_world(&mut world, 100);
            let to = hero(&mut world)?.pos;
            let reach = ((to.x_mm - from.x_mm).pow(2) + (to.z_mm - from.z_mm).pow(2)).isqrt();
            assert!(reach <= 441, "{reach}");
        }
    }
    let mut world = rider(None);
    assert_eq!(toggle_mount(&mut world, ID), Err("mount_unequipped"));
    assert_eq!(stride(&mut world)?, 440);
    Ok(())
}

#[test]
fn toggle_keeps_the_route_and_swapping_or_clearing_slot_eleven_is_mirrored()
-> Result<(), &'static str> {
    let mut world = rider(Some(Mount::SunStrider));
    crate::set_player_destination(&mut world, ID, SPAWN_POS.x_mm, SPAWN_POS.z_mm + 3000);
    assert!(toggle_mount(&mut world, ID)?.mounted);
    step_free_world(&mut world, 100);
    assert!(hero(&mut world)?.moving);
    equip_mount(&mut world, ID, Some(Mount::SkyDrake));
    assert_eq!(hero(&mut world)?.ride.active(), Some(Mount::SkyDrake));
    equip_mount(&mut world, ID, None);
    assert_eq!(hero(&mut world)?.ride, Ride::default());
    equip_mount(&mut world, ID, Some(Mount::ReefSkimmer));
    assert!(!hero(&mut world)?.ride.mounted);
    assert!(toggle_mount(&mut world, ID)?.mounted);
    assert!(!toggle_mount(&mut world, ID)?.mounted);
    assert_eq!(stride(&mut world)?, 440);
    Ok(())
}

#[test]
fn thresholds_and_the_skiff_dismount_and_refuse_a_new_ride() -> Result<(), &'static str> {
    let mut world = rider(Some(Mount::SunStrider));
    toggle_mount(&mut world, ID)?;
    player_mut(&mut world, ID).ok_or("hero")?.pose.pos = SHRINE_ENTRANCE_POS;
    toggle_shrine_door(&mut world, ID)?;
    assert!(!hero(&mut world)?.ride.mounted);
    assert_eq!(toggle_mount(&mut world, ID), Err("mount_forbidden"));
    toggle_shrine_door(&mut world, ID).err();
    restore_position(&mut world, ID, SpaceId::Exterior, SKIFF_SOLMERE_DOCK, 0, 1).ok_or("dock")?;
    toggle_mount(&mut world, ID)?;
    toggle_skiff_boarding(&mut world, ID)?;
    assert!(!hero(&mut world)?.ride.mounted);
    assert_eq!(toggle_mount(&mut world, ID), Err("mount_forbidden"));
    toggle_skiff_boarding(&mut world, ID)?;
    toggle_mount(&mut world, ID)?;
    let isle = crate::zone_registry::starting_zone(true);
    player_mut(&mut world, ID)
        .ok_or("hero")?
        .arrive(isle.space, isle.default_spawn);
    assert!(!hero(&mut world)?.ride.mounted);
    Ok(())
}

#[test]
fn an_encounter_dismounts_at_admission_and_blocks_the_saddle() -> Result<(), &'static str> {
    let mut world = rider(Some(Mount::SkyDrake));
    toggle_mount(&mut world, ID)?;
    let mob = world.resource::<CombatRoom>().mobs()[0];
    player_mut(&mut world, ID).ok_or("hero")?.pose.pos = mob.pos;
    crate::challenge_mob(&mut world, ID, mob.id, 1)?;
    assert!(!hero(&mut world)?.ride.mounted);
    assert_eq!(toggle_mount(&mut world, ID), Err("combat_busy"));
    // A saved ride cannot reopen the saddle during the fight.
    restore_ride(&mut world, ID, Some(Mount::SkyDrake), true);
    assert_eq!(
        hero(&mut world)?.ride,
        Ride {
            mount: Some(Mount::SkyDrake),
            mounted: false
        }
    );
    Ok(())
}

#[test]
fn a_tick_clears_a_ride_that_reached_a_lease_without_admission() -> Result<(), &'static str> {
    let mut world = rider(Some(Mount::SunStrider));
    toggle_mount(&mut world, ID)?;
    let entity = human_entity(&mut world, ID).ok_or("hero")?;
    world
        .get_mut::<crate::CombatLease>(entity)
        .ok_or("lease")?
        .battle_id = Some(kernel::MatchId(9));
    step_free_world(&mut world, 100);
    assert!(!snapshot_free_world(&mut world)[0].ride.mounted);
    Ok(())
}

#[test]
fn a_saved_ride_resumes_only_on_open_mainland_ground() -> Result<(), &'static str> {
    let mut world = rider(None);
    restore_ride(&mut world, ID, Some(Mount::SunStrider), true);
    assert_eq!(stride(&mut world)?, 616);
    restore_ride(&mut world, ID, None, true);
    assert_eq!(hero(&mut world)?.ride, Ride::default());
    let isle = crate::zone_registry::starting_zone(true);
    restore_position(&mut world, ID, isle.space, isle.default_spawn, 0, 1).ok_or("isle")?;
    restore_ride(&mut world, ID, Some(Mount::SunStrider), true);
    assert!(!hero(&mut world)?.ride.mounted);
    Ok(())
}
