//! Root motion of the animals, identical in both renderers. The body bends in
//! `beast` of hero.vert and hero.wgsl from the same three gait numbers.
use super::nature::{BOULDER, LILY};
use super::{Mat4, Rigid, Vec3, model};
use crate::world_state::PatrolPose;
use sim_core::Errand;

// Reach of the muzzle and size of the body, by species.
fn build(kind: u8) -> (f32, f32) {
    match kind {
        7 => (0.38, 0.69),
        0 | 6 | 8 => (0.56, 1.),
        9 => (0.4, 0.6),
        _ => (0.34, 0.9),
    }
}

/// Bounce, lean and sway about the feet.
fn stance(kind: u8, p: &PatrolPose, t: f32) -> Mat4 {
    let (walk, feed) = (p.trot(), p.feeding());
    let beat = p.phase.sin();
    let idle = t * 1.3 + p.pos.x;
    let (lift, pitch, roll) = match kind {
        // A trot bounces twice a stride and leans into the run.
        0 | 6..=8 => (
            0.055 * beat.abs() * walk,
            0.05 * walk + 0.035 * (2. * p.phase).sin() * walk + 0.09 * feed,
            0.02 * beat * walk,
        ),
        // Heavy guardians prowl from side to side.
        1 | 9 | 10 => (
            0.02 * beat.abs() * walk + 0.03 * idle.sin() * (1. - feed),
            0.07 * walk + 0.27 * feed,
            0.085 * beat * walk,
        ),
        // Sprouts and wisps hop.
        2 | 4 | 5 => (
            0.17 * beat.abs() * walk + 0.045 * (1.7 * idle).sin() - 0.1 * feed,
            0.1 * walk + 0.34 * feed,
            0.075 * beat * walk + 0.03 * (0.8 * idle).sin(),
        ),
        _ => (0.012 * idle.sin(), 0., 0.012 * (0.7 * idle).sin()),
    };
    Mat4::from_translation(Vec3::Y * lift)
        * Mat4::from_rotation_x(pitch)
        * Mat4::from_rotation_z(roll)
}

pub(super) fn animal(kind: u8, p: &PatrolPose, t: f32) -> Rigid {
    Rigid {
        mesh: u16::from(kind),
        tint: [1.; 3],
        gait: (p.phase, p.effort, p.look),
        model: model(p.pos, p.yaw, 0.) * stance(kind, p, t),
        flash: 0.,
    }
}

/// Leaves, crumbs or drops thrown up by a feeding animal. These are tiny
/// plants of the nature pack, so WebGPU and WebGL2 draw the same ones.
pub(super) fn morsels(kind: u8, p: &PatrolPose, t: f32) -> impl Iterator<Item = Rigid> + use<> {
    let (reach, size) = build(kind);
    let (mesh, scale, tint) = match p.errand {
        Errand::Graze => (LILY, 0.075, [0.95, 1.35, 0.6]),
        Errand::Drink => (BOULDER, 0.035, [0.95, 1.8, 2.4]),
        _ => (BOULDER, 0.022, [1.35, 1.1, 0.75]),
    };
    let feed = p.feeding();
    let muzzle = p.pos + Vec3::new(p.yaw.sin(), 0., p.yaw.cos()) * reach;
    let count = if feed > 0.3 { 3 } else { 0 };
    (0..count).map(move |i: u8| {
        let seed = f32::from(i) * 0.37 + muzzle.x * 0.31;
        let age = (t * 1.15 + seed).fract();
        let (sin, cos) = (seed * 17.).sin_cos();
        let out = 0.06 + 0.24 * age;
        let up = 0.07 + 1.3 * age * (1. - age) * size * 0.5;
        Rigid {
            mesh,
            tint,
            gait: Default::default(),
            model: super::model(
                muzzle + Vec3::new(cos * out, up, sin * out),
                seed + t * 3.,
                0.,
            ) * Mat4::from_rotation_x(seed + age * 5.)
                * Mat4::from_scale(Vec3::splat(scale * feed * (1. - 0.75 * age))),
            flash: 0.,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    // Every number of `beast` except 0, 1 and 2, in ascending order.
    fn numbers(source: &str) -> Vec<String> {
        let start = source.find("beast(").unwrap_or_default();
        let body = &source[start..];
        let body = &body[..body.find("\n}\n").unwrap_or(body.len())];
        let mut out: Vec<_> = body
            .lines()
            .map(|line| line.split("//").next().unwrap_or_default())
            .flat_map(|line| line.split(|c: char| !(c.is_ascii_alphanumeric() || c == '.')))
            .filter(|word| word.starts_with(|c: char| c == '.' || c.is_ascii_digit()))
            .filter_map(|word| word.parse::<f64>().ok())
            .filter(|n| ![0., 1., 2.].contains(n))
            .map(|n| n.to_string())
            .collect();
        out.sort();
        out
    }

    #[test]
    fn both_shaders_bend_the_animals_by_the_same_numbers() {
        let gl = numbers(include_str!("../hero.vert"));
        let wgsl = numbers(include_str!("../../../../../assets/shaders_wgsl/hero.wgsl"));
        assert!(gl.len() > 60, "{}", gl.len());
        assert_eq!(gl, wgsl);
    }

    #[test]
    fn species_bounce_sway_and_hop_only_while_they_walk() {
        let up = |kind, p: &PatrolPose| stance(kind, p, 0.).w_axis.y;
        for kind in [0, 1, 2, 4, 5, 6, 7, 8, 9, 10] {
            let mut still = PatrolPose::default();
            still.phase = 1.2;
            let mut walk = still;
            walk.effort = 1.;
            assert!(up(kind, &walk) > up(kind, &still) + 0.01, "{kind}");
            let mut feed = still;
            feed.effort = -1.;
            // A feeding animal leans its muzzle towards the ground.
            let nose = |p| stance(kind, p, 0.).transform_vector3(Vec3::Z).y;
            assert!(nose(&feed) < nose(&still) - 0.05, "{kind}");
        }
    }

    #[test]
    fn food_flies_from_the_muzzle_only_while_the_animal_feeds() {
        let mut p = PatrolPose::default();
        p.pos = Vec3::new(3., 1., -2.);
        p.errand = Errand::Graze;
        assert_eq!(morsels(0, &p, 1.).count(), 0);
        for (errand, mesh) in [
            (Errand::Graze, LILY),
            (Errand::Drink, BOULDER),
            (Errand::Sniff, BOULDER),
        ] {
            p.errand = errand;
            p.effort = -1.;
            for step in 0..40_u8 {
                let t = f32::from(step) * 0.1;
                let bits: Vec<_> = morsels(0, &p, t).collect();
                assert_eq!(bits.len(), 3);
                for bit in bits {
                    let at = bit.model.w_axis.truncate();
                    assert_eq!(bit.mesh, mesh);
                    assert!((at - p.pos).with_y(0.).length() < 0.9);
                    assert!((1.05..1.3).contains(&at.y), "{}", at.y);
                    assert!(bit.model.x_axis.length() < 0.08);
                }
            }
        }
    }
}
