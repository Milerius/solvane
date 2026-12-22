use super::*;
use bevy_math::Vec2;

const CENTER: Vec3 = Vec3::new(6., 0., 6.);

fn action(point: Vec3) -> Action {
    Action {
        center: CENTER,
        point,
        actor: 0,
        aiming: false,
        still: false,
    }
}

fn opening() -> Camera {
    let mut c = Camera::new(CENTER);
    c.battle(Some(0.4));
    c.follow(CENTER, 3.);
    c
}

fn run(c: &mut Camera, a: Action, seconds: f32, hz: u16) {
    let dt = 1. / f32::from(hz);
    let mut left = seconds;
    while left > 1e-4 {
        c.fight(a, dt.min(left), |_| true);
        left -= dt;
    }
}

#[test]
fn tracking_is_equal_at_every_frame_rate_and_never_overshoots() {
    let far = CENTER + Vec3::new(5., 0., -4.);
    let ends = [30, 60, 144].map(|hz| {
        let mut c = opening();
        run(&mut c, action(far), 0.5, hz);
        c.target
    });
    for end in ends {
        assert!(end.distance(ends[0]) < 0.001, "{ends:?}");
    }
    let mut c = opening();
    let mut covered = 0.;
    for _ in 0..240 {
        c.fight(action(far), 1. / 60., |_| true);
        let now = c.target.distance(CENTER);
        assert!(now + 1e-5 >= covered);
        covered = now;
    }
    // At 30 m the board stays whole, so the lens covers a third of the way.
    let rest = far.distance(CENTER) / 3.;
    assert!((covered - rest).abs() < 0.01, "{covered} {rest}");
}

#[test]
fn the_opening_distance_is_thirty_and_zoom_sets_the_tracking_gain() {
    let far = CENTER + Vec3::X * 6.;
    let offset = |zoom: f32| {
        let mut c = opening();
        assert!((c.target_distance - 30.).abs() < 1e-6);
        c.zoom(zoom);
        run(&mut c, action(far), 3., 60);
        c.target.x - CENTER.x
    };
    assert!(offset(10.).abs() < 0.01);
    assert!((offset(0.) - 2.).abs() < 0.02);
    assert!((offset(-14.) - 4.8).abs() < 0.02);
}

#[test]
fn small_moves_and_short_actions_do_not_shake_the_frame() {
    let mut c = opening();
    c.zoom(-20.);
    let start = CENTER + Vec3::X * 3.;
    run(&mut c, action(start), 3., 60);
    let rest = c.target;
    run(&mut c, action(start + Vec3::Z), 1., 60);
    assert!(c.target.distance(rest) < 0.001);
    // The same actor's focus is held for a moment, then the lens moves.
    let mut c = opening();
    run(&mut c, action(start), 0.1, 60);
    let track = c.shot.track.focus;
    run(&mut c, action(start + Vec3::Z * 4.), 0.2, 60);
    assert_eq!(c.shot.track.focus, track);
    run(&mut c, action(start + Vec3::Z * 4.), 0.3, 60);
    assert_ne!(c.shot.track.focus, track);
}

#[test]
fn a_pan_holds_then_returns_and_recenter_answers_quickly() {
    let hero = CENTER + Vec3::X * 3.;
    let mut c = opening();
    run(&mut c, action(hero), 3., 60);
    let rest = c.target;
    c.pan(4., 0.);
    run(&mut c, action(hero), 1., 60);
    assert!((c.target.distance(CENTER) - REACH).abs() < 0.01);
    run(&mut c, action(hero), 1.5, 60);
    assert!((c.target.distance(CENTER) - REACH).abs() < 0.01);
    run(&mut c, action(hero), 4., 60);
    assert!(c.target.distance(rest) < 0.05);

    c.pan(0., 0.3);
    run(&mut c, action(hero), 1., 60);
    let away = c.target.distance(rest);
    assert!(away > 2.);
    c.recenter();
    run(&mut c, action(hero), 0.35, 60);
    assert!(c.target.distance(rest) < 0.05 * away);

    // A chosen fighter is centered, with the lens limit as the only bound.
    let foe = CENTER - Vec3::Z * 5.;
    c.look_at(CENTER, foe);
    run(&mut c, action(hero), 1., 60);
    assert!(c.target.distance(foe) < 0.05);
}

#[test]
fn turning_tracking_off_keeps_the_players_frame_until_a_recenter() {
    let hero = CENTER + Vec3::X * 4.;
    let foe = Action {
        actor: 1,
        ..action(CENTER - Vec3::X * 5.)
    };
    let mut c = opening();
    run(&mut c, action(hero), 2., 60);
    c.track(false);
    assert!(!c.tracking());
    let rest = c.target;
    run(&mut c, foe, 6., 60);
    assert!(c.target.distance(rest) < 0.001);
    c.pan(0.2, 0.);
    run(&mut c, foe, 8., 60);
    assert!(c.target.distance(rest) > 2.);
    c.recenter();
    run(&mut c, foe, 1., 60);
    assert!(c.target.x < CENTER.x - 1.);
    c.track(true);
    assert!(c.tracking());
}

#[test]
fn an_armed_spell_freezes_the_lens_or_moves_it_once() {
    let foe = Action {
        aiming: true,
        ..action(CENTER + Vec3::X * 6.)
    };
    let mut c = opening();
    run(&mut c, action(CENTER - Vec3::X * 6.), 3., 60);
    let rest = c.target;
    for _ in 0..90 {
        c.fight(foe, 1. / 60., |_| true);
    }
    assert!(c.target.distance(rest) < 0.001 && !c.reframing());

    // One legal target is off screen: reframe the board, refuse clicks, freeze.
    let mut c = opening();
    run(&mut c, action(CENTER - Vec3::X * 6.), 3., 60);
    let mut asked = 0;
    c.fight(foe, 1. / 60., |_| {
        asked += 1;
        false
    });
    assert!(c.reframing());
    for _ in 0..90 {
        c.fight(foe, 1. / 60., |_| {
            asked += 1;
            false
        });
    }
    assert_eq!(asked, 1);
    assert!(c.target.distance(CENTER) < 0.05 && !c.reframing());
}

#[test]
fn an_impulse_ends_itself_and_picking_follows_the_same_lens() {
    let mut c = opening();
    let steady = c.offset;
    c.kick(0.014);
    let point = CENTER + Vec3::X;
    let screen = c.view_proj(1.6).project_point3(point);
    let (origin, dir) = c.screen_ray(screen.x, screen.y, 1.6);
    let hit = origin + dir * (-origin.y / dir.y);
    assert!(hit.distance(point) < 0.02);
    run(&mut c, action(CENTER), 1., 60);
    assert!(c.offset.distance(steady) < 1e-4);
    assert_ne!(c.offset, Vec2::ZERO);
}

#[test]
fn reduced_motion_jumps_and_a_cinematic_keeps_priority() {
    let far = CENTER + Vec3::X * 6.;
    let mut c = opening();
    let mut a = action(far);
    a.still = true;
    c.fight(a, 1. / 60., |_| true);
    assert!((c.target.x - CENTER.x - 2.).abs() < 1e-4);
    c.flyover(CENTER, Vec3::ZERO, [0., 0.5, 20.], 0.5);
    let shot = c.target;
    c.fight(a, 0.1, |_| true);
    assert_eq!(c.target, shot);
}
