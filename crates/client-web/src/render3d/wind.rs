//! Keep colour and depth deformation in lockstep across both mesh formats.
use super::State;

pub(super) fn sample(state: &State) -> [f32; 4] {
    let hero = &state.hero.local;
    if state.ui.reduced_motion || state.hero.preview.is_some() || hero.aboard {
        return [500., 500., 500., 0.];
    }
    hero.pos.extend(hero.speed).to_array()
}

#[test]
fn response_is_radial_bounded_and_finite_at_the_root() {
    use bevy_math::Vec2;
    // Reference the radial term at a flexible tip, independent of wind.
    let bend = |d: Vec2, speed: f32| {
        let r = d.length();
        let x = ((r - 0.08) / 1.32).clamp(0., 1.);
        let spring = 1. - x * x * (3. - 2. * x);
        d / r.max(0.08) * spring * (0.113 + 0.034 * speed.min(5.))
    };
    assert_eq!(bend(Vec2::ZERO, 4.), Vec2::ZERO);
    for d in [Vec2::X, Vec2::NEG_Y, Vec2::new(-0.6, 0.8)] {
        assert!(bend(d * 1.4, 5.).length() < 1e-6);
        assert_eq!(bend(d * 2., 5.), Vec2::ZERO);
        let push = bend(d * 0.4, 4.);
        assert!(push.dot(d) > 0. && push.perp_dot(d).abs() < 1e-6);
        assert!(push.length() > bend(d * 0.4, 0.).length());
    }
    let source = include_str!("wind.glsl");
    assert!(source.contains("1.-smoothstep(.08,1.4,r)") && source.contains("bend*d/max(.08,r)"));
}
