use super::super::*;
use crate::{
    world_state::ground,
    zone_view::{MAINLAND, SHRINE, descriptor},
};

#[test]
fn the_door_frames_the_table_then_restores_the_outdoor_view() {
    let spawn = descriptor(SHRINE).default_spawn;
    let feet = crate::world_state::position(spawn);
    let mut camera = Camera::new(feet + Vec3::Y * 1.05);
    let outside = camera.pitch;
    camera.frame_spawn(SHRINE, spawn);
    let table = camera.view_proj(16. / 9.).project_point3(Vec3::Y * 1.077);
    assert!(table.x.abs() < 0.05 && (0.4..0.72).contains(&table.y));
    let eye = camera.eye();
    camera.orbit(800., -400.);
    camera.follow(camera.target, 3.);
    assert!(camera.pitch >= 36_f32.to_radians());
    camera.reset();
    camera.follow(camera.target, 3.);
    assert!(camera.eye().abs_diff_eq(eye, 0.001));
    camera.frame_spawn(MAINLAND, sim_core::SHRINE_ENTRANCE_POS);
    assert_eq!(camera.pitch, outside);
    assert_eq!(camera.yaw, crate::zone_view::yaw(MAINLAND));
}

#[test]
fn the_gallery_overlook_frames_the_relief_and_both_stair_feet() {
    let overlook = ground(SHRINE, (250, -8750));
    let mut camera = Camera::new(overlook + Vec3::Y * 1.05);
    camera.frame_spawn(SHRINE, descriptor(SHRINE).default_spawn);
    camera.turn(2.);
    camera.follow(camera.target, 3.);
    let vp = camera.view_proj(16. / 9.);
    let relief = vp.project_point3(Vec3::Y * 1.077);
    assert!(relief.x.abs() < 0.05 && (0.0..0.3).contains(&relief.y));
    for x in [-4750, 4750] {
        let foot = vp.project_point3(ground(SHRINE, (x, -250)));
        assert!(foot.x.abs() < 0.8 && foot.y.abs() < 0.65);
    }
    let hero = vp.project_point3(overlook);
    assert!((-0.65..-0.35).contains(&hero.y));
}

#[test]
fn the_pointer_finds_each_flight_and_the_balcony_at_boot_height() {
    let mut camera = Camera::new(Vec3::ZERO);
    camera.frame_spawn(SHRINE, descriptor(SHRINE).default_spawn);
    for (x, z) in [
        (-9750, 1250),
        (9750, 1250),
        (250, 1750),
        (250, -8750),
        (-4750, -3750),
        (5250, -2250),
        (-4750, -7250),
        (4250, -8750),
    ] {
        let floor = ground(SHRINE, (x, z));
        camera.target = floor + Vec3::Y * 1.05;
        for _ in 0..4 {
            camera.turn(1.);
            camera.follow(camera.target, 3.);
            let clip = camera.view_proj(1.7).project_point3(floor);
            let (origin, dir) = camera.screen_ray(clip.x, clip.y, 1.7);
            let hit = pick_terrain(SHRINE, origin, dir);
            assert!(
                hit.is_some_and(|(a, b)| x.abs_diff(a) <= 3 && z.abs_diff(b) <= 3),
                "aimed at ({x}, {z}), got {hit:?}"
            );
        }
    }
}

#[test]
fn the_hero_stays_in_frame_on_both_flights_in_portrait_and_landscape() {
    for s in [-1, 1] {
        let mut camera = Camera::new(ground(SHRINE, (s * 4750, 250)) + Vec3::Y * 1.05);
        camera.frame_spawn(SHRINE, descriptor(SHRINE).default_spawn);
        camera.zoom(-20.);
        for step in (0..=180).chain((0..180).rev()) {
            let feet = ground(SHRINE, (s * 4750, 250 - step * 50));
            let old = camera.target;
            camera.follow(feet + Vec3::Y * 1.05, 1. / 60.);
            assert!(camera.target.distance(old) < 0.058);
            for aspect in [390. / 844., 16. / 9.] {
                let vp = camera.view_proj(aspect);
                for point in [feet, feet + Vec3::Y * 2.15] {
                    let p = vp.project_point3(point);
                    assert!(p.x.abs() < 0.8 && p.y.abs() < 0.8 && p.z.abs() < 1.);
                }
            }
        }
    }
}
