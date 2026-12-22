use super::*;
use crate::input::pointer::Drag;
use sim_math::{MAX_FIGHT_DIST, MIN_FIGHT_DIST};
use std::f32::consts::TAU;

const CENTER: Vec3 = Vec3::new(6., 0., 6.);
const VIEW: [f32; 2] = [1920., 1080.];

fn board(side: u8) -> impl Iterator<Item = Vec3> + Clone {
    let edge = (13. - f32::from(side)) / 2.;
    (0..side).flat_map(move |x| {
        (0..side).map(move |z| Vec3::new(edge + f32::from(x), 0., edge + f32::from(z)))
    })
}

fn duel() -> [(Vec3, bool); 2] {
    [
        (CENTER - Vec3::X * 4., true),
        (CENTER + Vec3::X * 4., false),
    ]
}

fn shot(living: &[(Vec3, bool)], focus: usize) -> Shot<'_> {
    Shot {
        living,
        focus: Some(focus),
        cast: None,
        placement: false,
        still: false,
    }
}

fn opening(side: u8) -> Camera {
    let mut c = Camera::new(Vec3::new(40., 1., -30.));
    c.battle(Some(0.4));
    c.board(board(side).collect());
    c.lens(VIEW[0], VIEW[1]);
    c
}

fn run(c: &mut Camera, shot: Shot, seconds: f32, hz: u16) {
    let dt = 1. / f32::from(hz);
    let mut left = seconds;
    while left > 1e-4 {
        c.fight(shot, dt.min(left));
        left -= dt;
    }
}

fn inside(c: &Camera) -> bool {
    let [lo, hi] = c.shot.track.bounds;
    let p = c.target;
    p.is_finite() && p.cmpge(lo).all() && p.cmple(hi).all()
}

#[test]
fn weighted_centroid_active_holds_half_share() {
    for n in 1..=12_u8 {
        for allies in 0..=n {
            for active in 0..n {
                // Everyone else stands at the origin, so the result is the share.
                let living: Vec<_> = (0..n)
                    .map(|i| (Vec3::X * f32::from(u8::from(i == active)), i < allies))
                    .collect();
                let share = centroid(&living, Some(active.into()), None).map_or(0., |p| p.x);
                let base = if active < allies { 12. } else { 10. };
                let friends = f32::from(allies - u8::from(active < allies));
                let foes = f32::from(n - allies - u8::from(active >= allies));
                let expected =
                    base * f32::from(n) / (base * f32::from(n) + 12. * friends + 10. * foes);
                assert!((share - expected).abs() < 1e-5);
                // Ten against twelve is the worst mix of weights.
                assert!(share > 5. / 11., "{n} {allies} {active}: {share}");
            }
        }
    }
    let pair = duel();
    let even = centroid(&pair, None, None).unwrap_or_default();
    assert!((even.x - (CENTER.x - 4. + 8. * 10. / 22.)).abs() < 1e-5);
    // The impact of a spell stands in for the caster.
    let beat = centroid(&pair, Some(0), Some(CENTER)).unwrap_or_default();
    assert!(beat.x > centroid(&pair, Some(0), None).unwrap_or_default().x);
    assert_eq!(centroid(&[], None, None), None);
}

#[test]
fn manual_drag_sticky_across_turn_changes() {
    let pair = duel();
    let mut c = opening(13);
    run(&mut c, shot(&pair, 0), 1., 60);
    assert_eq!(c.fight_mode(), FightCameraMode::Intelligent);
    c.pan(0.2, 0.1);
    let held = c.target;
    // Turns, walks, spells, a new phase and a new profile leave it alone.
    for i in 0..600_u16 {
        let mut walk = pair;
        walk[1].0.z += f32::from(i % 60) * 0.05;
        let mut s = shot(&walk, usize::from(i / 60 % 2));
        s.cast = (i % 90 < 30).then_some([pair[0].0, pair[1].0]);
        s.placement = i > 300 && i < 400;
        if i == 200 {
            c.profile(2);
        }
        c.fight(s, 1. / 60.);
        assert_eq!(c.fight_mode(), FightCameraMode::ManualDrag);
        assert!(c.target.distance(held) < 1e-4);
    }
    c.recenter();
    c.profile(0);
    run(&mut c, shot(&pair, 1), 1., 60);
    assert_eq!(c.fight_mode(), FightCameraMode::Intelligent);
    let goal = centroid(&pair, Some(1), None).unwrap_or_default();
    assert!(c.target.distance(goal) < 0.01);
    // A fighter card holds the lens on its fighter the same way.
    c.look_at(pair[0].0);
    run(&mut c, shot(&pair, 1), 1., 60);
    assert_eq!(c.fight_mode(), FightCameraMode::ManualDrag);
    assert!(c.target.distance(pair[0].0) < 0.01);
}

#[test]
fn drag_threshold_14px_preserves_clicks() {
    // Every offset inside the circle is a click, even after many small moves.
    for x in -14_i32..=14 {
        for y in -14_i32..=14 {
            let mut drag = Drag::new((500, 300));
            let step = drag.travel((500 + x, 300 + y));
            let far = x * x + y * y >= 196;
            assert_eq!(step, far.then_some((x, y)));
            assert_eq!(drag.is_click(), !far);
        }
    }
    let mut drag = Drag::new((0, 0));
    for i in 0..200 {
        assert_eq!(drag.travel((i % 2 * 9, i % 3 * 5)), None);
    }
    assert!(drag.is_click());
    // Past the circle the first step catches up, and going back stays a drag.
    assert_eq!(drag.travel((0, 14)), Some((0, 14)));
    assert_eq!(drag.travel((3, 16)), Some((3, 2)));
    assert_eq!(drag.travel((0, 0)), Some((-3, -16)));
    assert!(!drag.is_click());

    // The pressed ground stays under the pointer, inside the padded arena.
    let pair = duel();
    let mut c = opening(13);
    run(&mut c, shot(&pair, 0), 2., 60);
    let [wide, high] = VIEW;
    let ground = |c: &Camera, right: f32, down: f32| {
        let (from, ray) = c.screen_ray(2. * right / wide, -2. * down / high, wide / high);
        from + ray * ((c.target.y - from.y) / ray.y)
    };
    let before = ground(&c, 0., 0.);
    c.pan(-60. / high, 40. / high);
    let after = ground(&c, 60., 40.);
    assert!(before.distance(after) < 0.12, "{before} {after}");
    for (right, ahead) in [(9., 0.), (-9., 0.), (0., 9.), (0., -9.), (5., -7.)] {
        c.pan(right, ahead);
        assert!(inside(&c));
        run(&mut c, shot(&pair, 0), 0.1, 60);
        assert!(inside(&c));
    }
}

fn contained(
    c: &Camera,
    [wide, high]: [f32; 2],
    tiles: impl Iterator<Item = Vec3>,
) -> Result<(), String> {
    let vp = c.view_proj(wide / high);
    for tile in tiles {
        for corner in [
            Vec3::new(-0.5, 0., -0.5),
            Vec3::new(0.5, 0., -0.5),
            Vec3::new(-0.5, 0., 0.5),
            Vec3::new(0.5, 0., 0.5),
            Vec3::Y * HEAD,
        ] {
            let at = vp.project_point3(tile + corner);
            let left = f32::midpoint(1., at.x) * wide;
            let down = f32::midpoint(1., -at.y) * high;
            if left < -0.5
                || left > wide - RIGHT + 0.5
                || down < TOP - 0.5
                || down > high - BOTTOM + 0.5
            {
                return Err(format!(
                    "{wide}x{high} {tile}: {left} {down} at {} m",
                    c.distance
                ));
            }
        }
    }
    Ok(())
}

#[test]
fn bubble_fit_contains_all_placement_tiles() -> Result<(), String> {
    let pair = duel();
    let mut far = 0_f32;
    for view in [
        [1280., 720.],
        [1366., 768.],
        [1600., 900.],
        [1920., 1080.],
        [2560., 1440.],
        [3840., 2160.],
        [2560., 1080.],
        [3440., 1440.],
        [3840., 1646.],
        [1280., 960.],
        [1600., 1200.],
        [2880., 2160.],
    ] {
        for side in [9, 13] {
            for turn in 0..32_u8 {
                let mut c = opening(side);
                c.battle(None);
                c.battle(Some(TAU * f32::from(turn) / 32.));
                c.board(board(side).collect());
                c.lens(view[0], view[1]);
                let mut s = shot(&pair, 0);
                s.placement = true;
                // From the very first frame, while the orbit still swings.
                for _ in 0..40 {
                    c.fight(s, 1. / 60.);
                    contained(&c, view, board(side))?;
                    assert!((18. ..=34.).contains(&c.distance));
                    assert!(inside(&c));
                }
                assert_eq!(c.fight_mode(), FightCameraMode::Placement);
                far = far.max(c.distance);
            }
        }
    }
    // Room to spare: the clamp at 34 m never has to crop a board.
    assert!(far < 33., "{far}");
    Ok(())
}

#[test]
fn zoom_save_restore_roundtrip() {
    let home = Vec3::new(40., 1., -30.);
    let pair = duel();
    let mut c = Camera::new(home);
    c.orbit(-300., 40.);
    c.zoom(-3.);
    c.follow(home, 3.);
    let before = [c.yaw, c.pitch, c.distance];
    let eye = c.eye();
    c.battle(Some(1.1));
    c.board(board(13).collect());
    let mut s = shot(&pair, 0);
    s.placement = true;
    c.fight(s, 1. / 60.);
    // The player's zoom replaces the fit, inside the fight range.
    for (delta, expected) in [(-200., MIN_FIGHT_DIST), (200., MAX_FIGHT_DIST), (-6., 30.)] {
        c.zoom(delta);
        run(&mut c, s, 3., 60);
        assert!((c.distance - expected).abs() < 0.01);
    }
    s.placement = false;
    run(&mut c, s, 1., 60);
    assert!(
        (c.distance - 30.).abs() < 0.01,
        "a new phase keeps the zoom"
    );
    c.battle(None);
    // Back to the exploration lens without a jump.
    let start = c.distance;
    c.follow(home, 1. / 60.);
    assert!((c.distance - start).abs() < 0.15 * start);
    c.follow(home, 3.);
    for (now, then) in [c.yaw, c.pitch, c.distance].into_iter().zip(before) {
        assert!((now - then).abs() < 0.001);
    }
    assert!(c.eye().distance(eye) < 0.01 && c.offset.length() < 0.001);
}

#[test]
fn finite_no_nan_under_dt_spikes() {
    let pair = duel();
    let mut c = opening(9);
    for i in 0..2000_u16 {
        let dt = f32::from(i % 501 * 37 % 501) / 1000.;
        let mut s = shot(&pair, usize::from(i / 7 % 2));
        s.placement = i % 400 < 40;
        s.cast = (i % 11 < 3).then_some([pair[0].0, pair[1].0]);
        match i % 97 {
            0 => c.zoom(if i % 2 == 0 { 50. } else { -50. }),
            13 => c.pan(3., -2.),
            40 => c.recenter(),
            55 => c.profile(u8::try_from(i % 3).unwrap_or_default()),
            71 => c.lens(f32::from(i), 1.),
            72 => c.lens(VIEW[0], VIEW[1]),
            _ => {}
        }
        c.fight(s, dt);
        assert!(inside(&c), "{i} {:?}", c.target);
        assert!((MIN_FIGHT_DIST..=MAX_FIGHT_DIST).contains(&c.distance));
        assert!(c.eye().is_finite() && c.view_proj(1.6).is_finite());
        assert!(c.shot.track.velocity.iter().all(|v| v.is_finite()));
    }
}

#[test]
fn the_spring_is_equal_at_every_frame_rate_and_never_overshoots() {
    let pair = duel();
    let goal = centroid(&pair, Some(1), None).unwrap_or_default();
    let ends = [30, 60, 144].map(|hz| {
        let mut c = opening(13);
        run(&mut c, shot(&pair, 0), 2., 60);
        run(&mut c, shot(&pair, 1), 0.2, hz);
        c.target
    });
    for end in ends {
        assert!(end.distance(ends[0]) < 0.002, "{ends:?}");
    }
    let mut c = opening(13);
    run(&mut c, shot(&pair, 0), 2., 60);
    let whole = c.target.distance(goal);
    let mut left = whole;
    for i in 0..60 {
        c.fight(shot(&pair, 1), 1. / 60.);
        let now = c.target.distance(goal);
        // The first frame already moves, and no frame moves away.
        assert!(now < left || now < 1e-3);
        left = now;
        if i == 28 {
            assert!(left < 0.06 * whole, "{left} of {whole} after 0.48 s");
        }
    }
}

#[test]
fn a_spell_holds_the_impact_for_one_beat_then_returns_to_the_actor() {
    let pair = duel();
    let mut c = opening(13);
    c.profile(2);
    run(&mut c, shot(&pair, 0), 2., 60);
    assert_eq!(c.fight_mode(), FightCameraMode::CenterActive);
    assert!(c.target.distance(pair[0].0) < 0.01);
    let mut s = shot(&pair, 0);
    s.cast = Some([pair[0].0, pair[1].0]);
    run(&mut c, s, 0.3, 60);
    let impact = pair[0].0.lerp(pair[1].0, 0.4);
    // The cast has left the screen, and its beat goes on.
    run(&mut c, shot(&pair, 0), 0.34, 60);
    assert!(c.target.distance(impact) < 0.1);
    run(&mut c, shot(&pair, 0), 1., 60);
    assert!(c.target.distance(pair[0].0) < 0.01);
    // A long cast on screen counts once.
    run(&mut c, s, 2., 60);
    assert!(c.target.distance(pair[0].0) < 0.01);
}

#[test]
fn the_soft_box_ignores_small_moves_and_scales_with_the_zoom() {
    let mut pair = duel();
    let mut c = opening(13);
    c.profile(1);
    run(&mut c, shot(&pair, 0), 3., 60);
    let rest = c.target;
    pair[0].0.z += 0.8;
    run(&mut c, shot(&pair, 0), 2., 60);
    assert!(c.target.distance(rest) < 1e-3);
    // The same 80 pixels cover less ground from nearby.
    let wide = c.grain();
    c.zoom(-100.);
    run(&mut c, shot(&pair, 0), 3., 60);
    assert!(c.grain().x < 0.7 * wide.x);
    pair[0].0 += Vec3::new(4., 0., 4.);
    run(&mut c, shot(&pair, 0), 4., 60);
    let gap = centroid(&pair, Some(0), None).unwrap_or_default() - c.target;
    for (axis, size) in c.axes().into_iter().zip((BOX * c.grain()).to_array()) {
        assert!(gap.dot(axis).abs() < size + 0.01);
    }
}

#[test]
fn a_jolt_stays_under_14_cm_ends_at_180_ms_and_picking_follows_the_same_lens() {
    let mut c = opening(13);
    let still = c.eye();
    c.shake(9., 0., false);
    let mut peak = 0_f32;
    for ms in 0..=400_u16 {
        let lift = c.eye().y - still.y;
        peak = peak.max(lift.abs());
        assert!(lift.abs() <= 0.14, "{ms}");
        // The accumulated clock may end one step late.
        assert!(ms < 181 || c.lift() == 0., "{ms}");
        if ms == 20 {
            assert!(lift > 0.05);
            let point = CENTER + Vec3::X;
            let screen = c.view_proj(1.6).project_point3(point);
            let (origin, dir) = c.screen_ray(screen.x, screen.y, 1.6);
            let hit = origin + dir * (-origin.y / dir.y);
            assert!(hit.distance(point) < 0.02);
        }
        c.shake(0., 0.001, false);
    }
    assert!(peak > 0.09);
    assert_eq!(c.eye(), still);
    // Reduced motion refuses a new jolt and ends a running one at once.
    c.shake(0.14, 0., false);
    c.shake(0., 0.02, false);
    assert!(c.lift() > 0.);
    c.shake(0.14, 0.02, true);
    assert_eq!(c.eye(), still);
    // Leaving the fight never freezes the lens in the middle of a jolt.
    c.shake(0.14, 0., false);
    c.shake(0., 0.02, false);
    c.battle(None);
    assert_eq!(c.lift(), 0.);
}

#[test]
fn reduced_motion_jumps_and_a_cinematic_keeps_priority() {
    let pair = duel();
    let mut c = opening(13);
    run(&mut c, shot(&pair, 0), 1., 60);
    let mut s = shot(&pair, 1);
    s.still = true;
    c.turn(1.);
    c.fight(s, 1. / 60.);
    let goal = centroid(&pair, Some(1), None).unwrap_or_default();
    assert!(c.target.distance(goal) < 1e-4 && (c.yaw - c.target_yaw).abs() < 1e-6);
    c.flyover(CENTER, Vec3::ZERO, [0., 0.5, 20.], 0.5);
    let held = c.target;
    c.fight(shot(&pair, 0), 0.1);
    assert_eq!(c.target, held);
}
