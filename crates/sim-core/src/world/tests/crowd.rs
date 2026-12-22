//! The swarm must never claim to walk without covering ground.
use super::*;

#[test]
fn sixty_bots_displace_on_every_moving_tick_and_never_loop_on_a_failed_route() {
    let mut world = spawn_valdoria_world();
    world.set_bot_count(MAX_BOTS);
    let mut before = snapshot_free_world(&mut world);
    let mut parked = [0_u32; MAX_BOTS];
    let mut walked = [0_u32; MAX_BOTS];
    for tick in 1..=1200 {
        step_free_world(&mut world, 100);
        let now = snapshot_free_world(&mut world);
        for (i, (a, b)) in before.iter().zip(&now).enumerate() {
            let step =
                a.pos.x_mm.abs_diff(b.pos.x_mm).pow(2) + a.pos.z_mm.abs_diff(b.pos.z_mm).pow(2);
            assert!(!b.moving || step > 0, "bot {i} walks on the spot at {tick}");
            // Each leg of a turn rounds its own length to a millimeter.
            assert!(step <= 443 * 443, "bot {i} jumped {step} mm2 at {tick}");
            parked[i] = if step == 0 { parked[i] + 1 } else { 0 };
            // The longest rest is six seconds plus the first departure delay.
            assert!(parked[i] <= 85, "bot {i} has no route at {tick}");
            walked[i] += u32::from(b.moving);
        }
        before = now;
    }
    assert!(walked.iter().all(|&ticks| ticks > 200), "{walked:?}");
}

#[test]
fn a_bot_without_any_route_rests_instead_of_marching() {
    let mut world = spawn_valdoria_world();
    world.set_bot_count(1);
    let (x_mm, z_mm) = (0_u16..16_384)
        .map(|i| (i % 128, i / 128))
        .map(|(x, z)| FreeWorldMap::cell_center_mm(SpaceId::Exterior, x, z))
        .find(|&(x, z)| !FreeWorldMap::surface_at_mm(SpaceId::Exterior, x, z).is_walkable())
        .unwrap();
    let mut pose = world
        .query_filtered::<&mut WorldTransform, With<bots::BotBrain>>()
        .single_mut(&mut world)
        .unwrap();
    (pose.pos.x_mm, pose.pos.z_mm) = (x_mm, z_mm);
    for _ in 0..200 {
        step_free_world(&mut world, 100);
        let bot = &snapshot_free_world(&mut world)[0];
        assert!(!bot.moving);
        assert_eq!((bot.pos.x_mm, bot.pos.z_mm), (x_mm, z_mm));
    }
}
