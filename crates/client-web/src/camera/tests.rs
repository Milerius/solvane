mod guild_hall;
use super::*;

fn in_frustum(vp: Mat4, center: Vec3, radius: f32) -> bool {
    Frustum::new(vp).sphere(center, radius)
}

#[test]
fn studio_edits_keep_the_orbit_and_zoom_until_the_next_visit() -> Result<(), &'static str> {
    let mut world = crate::world_state::ClientWorld::backdrop()?;
    let mut s = world.state_mut();
    let look = s.hero.local.appearance;
    let gear = s.hero.local.equipment;
    s.set_studio(true, &look, &gear, 0., 0, 1.6)?;
    s.backdrop_frame(0.05);
    assert!(s.camera.distance > 4. && s.camera.distance < 24.5);
    for _ in 0..20 {
        s.backdrop_frame(0.1);
    }
    assert!(s.camera.yaw.abs() < 0.001);
    s.camera.orbit(-1.25 * TAU / 0.007, 0.);
    s.camera.studio_zoom(-100.);
    let other = kernel::dye_catalog::default_appearance(kernel::ClassId::GALEBLADE);
    s.set_studio(true, &other.to_bytes(), &[1; 4], 0.25, 1, 1.6)?;
    for _ in 0..20 {
        s.backdrop_frame(0.1);
    }
    let cam = &mut s.camera;
    assert!((cam.distance - 2.4).abs() < 0.001);
    assert!((cam.yaw - 1.25 * TAU).abs() < 0.001);
    let face = s.hero.local.pos + Vec3::Y * 1.5;
    let projected = cam.view_proj(1.6).project_point3(face);
    assert!((projected.x - 0.25).abs() < 0.001 && projected.y.abs() < 0.4);
    cam.studio_zoom(100.);
    cam.studio_follow(s.hero.local.pos, 3., false);
    assert!((cam.distance - 5.2).abs() < 0.001);
    assert!(
        cam.view_proj(1.6)
            .project_point3(s.hero.local.pos)
            .abs()
            .max_element()
            < 1.
    );
    s.set_studio(false, &[], &[], 0., 0, 1.6)?;
    assert_eq!(s.camera.offset, Vec2::ZERO);
    s.set_studio(true, &look, &gear, 0., 0, 1.6)?;
    s.camera.studio_follow(s.hero.local.pos, 3., false);
    assert!(s.camera.yaw.sin().abs() < 0.001 && s.camera.yaw.cos() > 0.);
    assert!((s.camera.distance - 4.).abs() < 0.001);
    Ok(())
}

#[test]
fn backdrop_keeps_the_plaza_and_falls_in_view_through_a_full_turn() -> Result<(), &'static str> {
    let mut world = crate::world_state::ClientWorld::backdrop()?;
    let cam = &mut world.state_mut().camera;
    let focus = cam.target;
    let [plaza, falls] =
        [sim_core::SPAWN_POS, sim_core::WATERFALL_POS].map(crate::world_state::position);
    // A plaza out of sight on a large map still sets the direction.
    let landmarks = [falls + (plaza - falls).clamp_length_max(BACKDROP_M), falls];
    let [plaza, falls] = landmarks.map(|p| cam.view_proj(1.6).project_point3(p));
    assert!(plaza.x < -0.2 && falls.x > 0.2);
    let start = cam.eye();
    cam.backdrop_orbit(0.1);
    let step = cam.eye().distance(start);
    assert!(step > 0.);
    for _ in 0..2100 {
        let eye = cam.eye();
        cam.backdrop_orbit(0.1);
        assert_eq!(cam.target, focus);
        assert!(cam.eye().y > focus.y + 10.);
        assert!((cam.eye().distance(eye) - step).abs() < 0.0001);
        let vp = cam.view_proj(0.46);
        for point in landmarks {
            assert!(vp.project_point3(point).abs().max_element() < 1.);
        }
    }
    let eye = cam.eye();
    cam.backdrop_orbit(60.);
    assert!(cam.eye().distance(eye) <= step + 0.0001);
    Ok(())
}

#[test]
fn a_far_focus_opens_with_a_cut_and_a_near_one_eases() {
    for (away, cut) in [(110., true), (20., false)] {
        for studio in [true, false] {
            let mut camera = Camera::new(Vec3::ZERO);
            if studio {
                camera.studio_fit(0., 1.6, false);
                camera.studio_follow(Vec3::X * away, 0.016, false);
            } else {
                camera.follow(Vec3::X * away, 0.016);
            }
            assert_eq!(camera.target.x > 0.9 * away, cut, "{away} {studio}");
            assert!(camera.target.x > 0.1);
        }
    }
}

#[test]
fn frustum_keeps_focus_and_rejects_objects_behind_and_off_screen() {
    let cam = Camera::new(Vec3::new(18., 1., -4.));
    let vp = cam.view_proj(16. / 9.);
    let forward = (cam.target - cam.eye()).normalize();
    let right = forward.cross(Vec3::Y).normalize();
    assert!(in_frustum(vp, cam.target, 0.));
    assert!(!in_frustum(vp, cam.eye() - 30. * forward, 1.));
    for side in [-30., 30.] {
        assert!(!in_frustum(vp, cam.target + side * right, 1.));
    }
}

#[test]
fn frustum_measures_sphere_radius_in_world_units_at_each_edge() {
    let cam = Camera::new(Vec3::ZERO);
    let vp = cam.view_proj(1.);
    let forward = (cam.target - cam.eye()).normalize();
    let right = forward.cross(Vec3::Y).normalize();
    let up = right.cross(forward);
    let half_fov = 17_f32.to_radians();
    for side in [right, -right, up, -up] {
        let edge = cam.target + side * (cam.distance * half_fov.tan());
        let outward = side * half_fov.cos() - forward * half_fov.sin();
        let center = edge + outward * 0.5;
        assert!(!in_frustum(vp, center, 0.49));
        assert!(in_frustum(vp, center, 0.51));
    }
    for depth in [1., 95.5] {
        let center = cam.eye() + forward * depth;
        assert!(!in_frustum(vp, center, 0.49));
        assert!(in_frustum(vp, center, 0.51));
    }
}

#[test]
fn frustum_includes_exact_tangency_on_all_six_planes() {
    for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
        for distance in [-1.25, 1.25] {
            let center = axis * distance;
            assert!(in_frustum(Mat4::IDENTITY, center, 0.25));
            assert!(!in_frustum(Mat4::IDENTITY, center, 0.24));
        }
    }
}

#[test]
fn rays_recover_plaza_bridge_and_meadow() {
    let spawn = sim_core::SPAWN_POS;
    let deck = sim_core::continent_map::story::SPAN_SOUTH;
    let altar = sim_core::TALLY_ALTAR_POS;
    for (x, z) in [(spawn.x_mm, spawn.z_mm), deck, (altar.x_mm, altar.z_mm)] {
        assert!(Map::surface_at_mm(crate::zone_view::MAINLAND, x, z).is_walkable());
        let ground = Vec3::new(
            meters(x),
            meters(Map::sample_height_mm(crate::zone_view::MAINLAND, x, z)),
            meters(z),
        );
        // Off the middle of the screen, as a real pointer is.
        let cam = Camera::new(ground + Vec3::new(1.5, 0., -1.));
        let p = cam.view_proj(1.7).project_point3(ground);
        let (origin, dir) = cam.screen_ray(p.x, p.y, 1.7);
        assert!(
            pick_terrain(crate::zone_view::MAINLAND, origin, dir)
                .is_some_and(|(a, b)| x.abs_diff(a) <= 2 && z.abs_diff(b) <= 2)
        );
    }
    assert_eq!(
        pick_terrain(crate::zone_view::MAINLAND, Vec3::Y * 20., Vec3::Y),
        None
    );
}

#[test]
fn rays_recover_causeways_high_terrace_and_interior_floor() {
    use sim_core::{GRID_DEPTH, GRID_WIDTH, continent_map::story};
    let (stair, span, terrace) = (story::STAIR, story::SPAN_NORTH, story::RUBBING);
    // However high the map rises, a click on its top lands there.
    let summit = (0..GRID_DEPTH)
        .flat_map(|z| (0..GRID_WIDTH).map(move |x| (x, z)))
        .map(|(x, z)| Map::cell_center_mm(crate::zone_view::MAINLAND, x, z))
        .filter(|&(x, z)| Map::surface_at_mm(crate::zone_view::MAINLAND, x, z).is_walkable())
        .max_by_key(|&(x, z)| Map::sample_height_mm(crate::zone_view::MAINLAND, x, z))
        .unwrap();
    for (space, x, z) in [
        (crate::zone_view::MAINLAND, stair.0, stair.1),
        (crate::zone_view::MAINLAND, span.0, span.1),
        (crate::zone_view::MAINLAND, terrace.0, terrace.1),
        (crate::zone_view::MAINLAND, summit.0, summit.1),
        (crate::zone_view::SHRINE, 250, 8750),
    ] {
        let ground = crate::world_state::ground(space, (x, z));
        let (origin, dir) = Camera::new(ground).screen_ray(0., 0., 1.7);
        assert!(
            pick_terrain(space, origin, dir)
                .is_some_and(|(a, b)| x.abs_diff(a) <= 2 && z.abs_diff(b) <= 2)
        );
    }
}

#[test]
fn zoom_and_pitch_stay_in_bounds() {
    let mut c = Camera::new(Vec3::ZERO);
    for (sign, distance, pitch) in [(1., 25., 62.), (-1., 7.5, 22.)] {
        c.zoom(sign * 200.);
        c.orbit(0., sign * 500.);
        c.follow(Vec3::ZERO, 3.);
        assert!((c.distance - distance).abs() < 0.001);
        assert!((c.pitch.to_degrees() - pitch).abs() < 0.001);
    }
}

#[test]
fn quarter_turn_eases_as_a_function_of_elapsed_time() {
    let mut c = Camera::new(Vec3::ZERO);
    c.turn(1.);
    c.follow(Vec3::X, 0.05);
    assert!((-FRAC_PI_4..0.).contains(&c.yaw));
    c.follow(Vec3::X, 2.);
    assert!((c.yaw - FRAC_PI_4).abs() < 0.001);
}

#[test]
fn fitting_frames_the_hero_in_free_space_and_returns_to_the_previous_orbit() {
    let target = Vec3::Y * FIT_HEIGHT;
    let mut c = Camera::new(target);
    c.zoom(-2.);
    c.follow(target, 3.);
    let original = c.eye();
    for offset in [Vec2::new(-0.3, 0.), Vec2::new(0., 0.53)] {
        c.fit(0., offset, 1.);
        c.follow(target, 0.04);
        assert!(c.distance < 13.5 && c.distance > c.target_distance);
        c.orbit(310., 0.);
        c.follow(target, 3.);
        let vp = c.view_proj(1.);
        assert!(vp.project_point3(target).truncate().distance(offset) < 0.001);
        for point in [Vec3::ZERO, Vec3::Y * 1.76] {
            assert!(vp.project_point3(point).abs().max_element() < 1.);
        }
        c.unfit();
        c.follow(target, 3.);
        assert!(c.eye().distance(original) < 0.001);
    }
}

#[test]
fn fitting_keeps_the_default_orbit_close_and_pulls_back_above_the_staff() {
    let target = Vec3::Y * FIT_HEIGHT;
    let mut cam = Camera::new(target);
    cam.fit(0., Vec2::new(-0.25, 0.), 16. / 9.);
    cam.follow(target, 3.);
    let start = cam.distance;
    assert!((3.85..=4.25).contains(&start));
    cam.orbit(0., 500.);
    cam.follow(target, 3.);
    assert!(cam.distance > start);
    cam.orbit(0., -500.);
    cam.follow(target, 3.);
    assert!((cam.distance - start).abs() < 0.001);
}

#[test]
fn steering_uses_camera_axes() {
    assert_eq!(wasd_to_world_steer(0., 0., 0.), (0, 0));
    assert_eq!(wasd_to_world_steer(1., 0., 0.), (0, -100));
    assert_eq!(wasd_to_world_steer(0., 1., FRAC_PI_2), (0, -100));
    assert_eq!(wasd_to_world_steer(1., 0., -FRAC_PI_4), (71, -71));
    assert_eq!(wasd_to_world_steer(1., 1., -FRAC_PI_4), (100, 0));
}
mod fitting_tests {
    use super::*;
    use crate::glb::{
        Layout, Primitive, Scene, load,
        rig::{
            Palette,
            fixtures::{HEROES, PACK},
        },
    };

    fn vertices<'a>(p: &'a Primitive) -> impl Iterator<Item = Vec3> + 'a {
        p.attributes[0].as_chunks::<12>().0.iter().map(|xyz| {
            let coords = xyz.as_chunks::<4>().0;
            Vec3::from_array(std::array::from_fn(|i| f32::from_le_bytes(coords[i])))
        })
    }

    fn skinned(p: &Primitive, pose: &Palette, points: &mut Vec<Vec3>) {
        let joints = p.attributes[4].as_chunks::<4>().0;
        let weights = p.attributes[5].as_chunks::<4>().0;
        for (i, v) in vertices(p).enumerate() {
            let mut point = Vec3::ZERO;
            for (&joint, weight) in joints[i].iter().zip(weights[i]) {
                let m = Mat4::from_cols_array(&pose.bones[usize::from(joint)]);
                point += m.transform_point3(v) * (f32::from(weight) / 255.);
            }
            points.push(point);
        }
    }

    #[test]
    fn idle_bodies_and_all_equipment_fit_the_uncovered_canvas_through_a_turn()
    -> Result<(), &'static str> {
        let gear = load(PACK, Layout::Textured)?;
        for (class, (bytes, _)) in kernel::ClassId::PLAYABLE.into_iter().zip(HEROES) {
            let extent = fit_extent(load(bytes, Layout::Skinned)?, &gear)?;
            println!("{class:?} maximum relative extent {extent:?}");
            assert!(
                extent.max_element() < 0.94,
                "{class:?} projects to {extent:?}"
            );
        }
        Ok(())
    }

    fn fit_extent(body: Scene, gear: &Scene) -> Result<Vec2, &'static str> {
        let rig = body.rig.ok_or("skin")?;
        let mut extent = Vec2::ZERO;
        for (time, phase, stride, wave) in [
            (0., 0., 0., None),
            (0.6, 0., 0., None),
            (1.2, 0., 0., None),
            (1.8, 0., 0., None),
            (0., FRAC_PI_2, 0.55, None),
            (0., -FRAC_PI_2 + TAU, 0.55, None),
            (0., 0., 0., Some(0.7)),
        ] {
            let pose = rig.sample(time, phase, stride, wave);
            let mut points = Vec::new();
            for p in &body.meshes[0] {
                skinned(p, &pose, &mut points);
            }
            for (i, mesh) in gear.meshes.iter().take(12).enumerate() {
                let socket = pose.sockets[i / 3];
                points.extend(
                    mesh.iter()
                        .flat_map(vertices)
                        .map(|p| socket.transform_point3(p)),
                );
            }
            check_studio_depth(&points);
            if stride > 0. || wave.is_some() {
                continue;
            }
            for (aspect, offset) in [
                (16. / 9., Vec2::new(-0.25, 0.)),
                (0.75, Vec2::new(-0.48, 0.)),
                (1.1, Vec2::new(-0.5, 0.)),
                (0.46, Vec2::new(0., 0.53)),
            ] {
                extent = extent.max(orbit_extent(&points, aspect, offset));
            }
        }
        Ok(extent)
    }

    fn check_studio_depth(points: &[Vec3]) {
        let mut cam = Camera::new(Vec3::ZERO);
        cam.studio_fit(0., 1.6, false);
        cam.studio_zoom(-100.);
        for step in 0_u8..16 {
            cam.target_yaw = f32::from(step) * FRAC_PI_4 * 0.5;
            cam.studio_follow(Vec3::ZERO, 3., false);
            let vp = cam.view_proj(1.6);
            for &p in points {
                let ndc = vp.project_point3(p);
                assert!(ndc.z.abs() < 1., "Studio near plane clips {p:?} at {ndc:?}");
            }
        }
    }

    fn orbit_extent(points: &[Vec3], aspect: f32, offset: Vec2) -> Vec2 {
        let target = Vec3::Y * FIT_HEIGHT;
        let mut cam = Camera::new(target);
        cam.fit(0., offset, aspect);
        let free = Vec2::ONE - offset.abs();
        let mut extent = Vec2::ZERO;
        for pitch in [cam.target_pitch, 0.04, 0.6, 62_f32.to_radians()] {
            cam.target_pitch = pitch;
            for step in 0_u8..16 {
                cam.target_yaw = f32::from(step) * FRAC_PI_4 * 0.5;
                cam.follow(target, 3.);
                let vp = cam.view_proj(aspect);
                for &p in points {
                    let ndc = vp.project_point3(p);
                    assert!(
                        ndc.is_finite() && ndc.z.abs() < 1.,
                        "{p:?} projected to {ndc:?}"
                    );
                    extent = extent.max((ndc.truncate() - offset).abs() / free);
                }
            }
        }
        extent
    }
}

#[test]
fn dialogue_eases_in_and_restores_the_original_orbit_after_a_second_speaker() {
    let home = Vec3::new(4., 1., 12.);
    let mut cam = Camera::new(home);
    cam.follow(home, 4.);
    let eye = cam.eye();
    cam.dialogue(4, Some(home + Vec3::X), home);
    assert_eq!(cam.eye(), eye);
    cam.follow(home, 0.05);
    assert!(cam.target.x > home.x && cam.target.x < home.x + 1.);
    cam.dialogue(20, Some(home - Vec3::X), home);
    cam.follow(home, 4.);
    assert!(
        cam.target
            .abs_diff_eq(home - Vec3::X + Vec3::Y * 1.294, 0.001)
    );
    assert!(cam.distance < 6.);
    cam.dialogue(255, None, home);
    cam.follow(home, 4.);
    assert!(cam.eye().abs_diff_eq(eye, 0.001));
    assert_eq!(cam.offset, Vec2::ZERO);
}

#[test]
fn cast_camera_hits_the_eye_line_at_450ms_and_releases_on_takeover() {
    let feet = Vec3::new(-64., 8., 41.);
    let hero = feet + Vec3::Z * 1.4;
    for (actor, eye) in [(4, 1.397), (20, 1.294), (21, 1.443), (22, 1.348)] {
        let home = hero + Vec3::Y;
        let mut c = Camera::new(home);
        let previous = c.eye();
        c.dialogue(actor, Some(feet), hero);
        c.mouth(actor, 1.4);
        c.mouth(99, 0.3);
        assert_eq!(c.speaker(), (actor, 1.));
        let target = feet + Vec3::Y * eye;
        for _ in 0..9 {
            c.follow(home, 0.05);
        }
        assert!(c.close_up() && c.target.abs_diff_eq(target, 0.0001));
        let eyes = c.view_proj(1.6).project_point3(target + Vec3::Z * 0.18);
        assert!((-0.45..-0.20).contains(&eyes.x) && (0.15..0.3).contains(&eyes.y));
        assert!(c.eye().y - target.y < 0.06);
        c.mouth(actor, f32::NAN);
        assert_eq!(c.speaker().1, 0.);
        c.dialogue(255, None, hero);
        c.follow(home, 0.3);
        assert!(c.eye().abs_diff_eq(previous, 0.0001));
        c.dialogue(actor, Some(feet), hero);
        c.mouth(actor, 0.9);
        c.battle(Some(0.));
        assert_eq!(c.speaker().1, 0.);
        assert!(!c.close_up());
    }
}

#[test]
fn reduced_motion_keeps_the_orbit_and_only_the_current_jaw_can_move() {
    let hero = Vec3::new(1., 2., 3.);
    let mut c = Camera::new(hero);
    let eye = c.eye();
    for actor in [4, 20, 21, 22] {
        c.dialogue(actor, None, hero);
        c.mouth(actor, 0.6);
        c.follow(hero, 0.45);
        assert_eq!(c.speaker(), (actor, 0.6));
        assert!(c.speaking(actor).is_none());
        assert!(!c.close_up() && c.eye().abs_diff_eq(eye, 0.0001));
        c.dialogue(255, None, hero);
        c.mouth(actor, 1.);
        assert_eq!(c.speaker(), (255, 0.));
    }
}

#[test]
fn arrival_handoff_stays_on_one_arc_and_preserves_a_rotated_player_view() {
    let home = Vec3::new(-63.75, 9.05, 48.25);
    for angle in -48_i16..=48 {
        let mut c = Camera::new(home);
        c.target_yaw = f32::from(angle) * FRAC_PI_4;
        c.yaw = c.target_yaw;
        let eye = c.eye();
        let mut last = Vec3::ZERO;
        for i in 0..=120_u16 {
            let t = f32::from(i) / 120.;
            let k = 1. - t * t * (3. - 2. * t);
            c.flyover(home, home - Vec3::Z * 44., [-1.25 + 1.9 * t, 0.46, 34.], k);
            let sample = c.eye();
            if i > 0 {
                assert!(sample.distance(last) < 3.);
            }
            if k > 0. {
                c.follow(home, 0.06);
                assert_eq!(c.eye(), sample);
            }
            last = sample;
        }
        assert!(c.eye().abs_diff_eq(eye, 0.0001));
        assert!(!c.shot.flying);
    }
}
