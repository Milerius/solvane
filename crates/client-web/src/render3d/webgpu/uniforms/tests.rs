use super::*;
use crate::{
    render3d::{
        Frustum,
        environment::{FrameLight, sun_axis},
        shadow::Shadow,
    },
    world_state::tests::{encounter, joined},
};
use bevy_math::Vec3;
use std::mem::offset_of;

#[test]
fn wgsl_frame_fields_are_identical_to_the_rust_abi() {
    let wgsl = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/shaders_wgsl/common_frame.wgsl"
    ));
    let fields = wgsl
        .split("struct FrameUniforms {")
        .nth(1)
        .unwrap_or_default()
        .split('}')
        .next()
        .unwrap_or_default()
        .lines()
        .filter_map(|line| line.trim().split_once(':').map(|pair| pair.0))
        .collect::<Vec<_>>();
    macro_rules! layout {
        ($($field:ident => $offset:literal),*) => {
            assert_eq!(fields, [$(stringify!($field)),*]);
            $(assert_eq!(offset_of!(FrameUniforms, $field), $offset);)*
        };
    }
    layout!(view_proj=>0, light_vp=>64, cam_pos=>128, cam_ray_inv_dist=>144,
        climate=>160, biome=>176, arena=>192, arena_rows=>208, lanterns=>336, u_time=>432, sun_dir=>448, combat_fx=>464);
    assert_eq!(align_of::<FrameUniforms>(), 16);
    assert_eq!(size_of::<FrameUniforms>(), 480);
    assert_eq!(size_of::<Lane>(), 16);
}

#[test]
fn every_word_in_the_borrowed_slice_reaches_its_little_endian_byte_offset() {
    let mut next = (1_u16..=120).map(f32::from);
    let mut word = || next.next().unwrap_or_default();
    let frame = FrameUniforms {
        view_proj: std::array::from_fn(|_| word()),
        light_vp: std::array::from_fn(|_| word()),
        cam_pos: std::array::from_fn(|_| word()),
        cam_ray_inv_dist: std::array::from_fn(|_| word()),
        climate: std::array::from_fn(|_| word()),
        biome: std::array::from_fn(|_| word()),
        arena: std::array::from_fn(|_| word()),
        arena_rows: std::array::from_fn(|_| word()),
        lanterns: std::array::from_fn(|_| std::array::from_fn(|_| word())),
        u_time: std::array::from_fn(|_| word()),
        sun_dir: std::array::from_fn(|_| word()),
        combat_fx: std::array::from_fn(|_| word()),
    };
    let actual = frame.words().map(f32::to_ne_bytes);
    let expected: Vec<_> = (1_u16..=120)
        .flat_map(|i| f32::from(i).to_le_bytes())
        .collect();
    assert_eq!(actual.as_flattened(), &expected);
}

#[test]
fn day_and_night_match_gl_camera_and_shadow_with_only_depth_remapped() {
    let (mut client, _) = joined();
    for day in [470., 930.] {
        client.state_mut().zone.climate = [day, 3., 0.75, 1.];
        let s = client.state();
        let view = Frustum::new(s.camera.view_proj(1.6));
        let light = FrameLight::new(&s, 8., Shadow::matrix(&s), view.vp);
        let frame = FrameUniforms::new(FrameView {
            spells: &[],
            state: &s,
            view: &view,
            light: &light,
            t: 8.,
            wind: 8.,
            dt: 0.24,
            extent: [1440, 900],
        });
        for (gl, gpu) in [(view.vp, frame.view_proj), (light.sun, frame.light_vp)] {
            let gpu = Mat4::from_cols_array(&gpu);
            for p in [s.camera.target, s.hero.local.pos, s.camera.eye()] {
                let v = gl * p.extend(1.);
                let expected = v.with_z(v.z.midpoint(v.w));
                // Single precision, measured against the size of the coordinates.
                let error = 0.00001 * p.abs().max_element().max(1.);
                assert!((gpu * p.extend(1.)).abs_diff_eq(expected, error));
            }
        }
        assert_eq!(frame.cam_pos, s.camera.eye().extend(0.).to_array());
        assert_eq!(frame.cam_ray_inv_dist, light.sight.to_array());
        assert!(frame.cam_ray_inv_dist[3] > 0.);
        assert_eq!(frame.sun_dir, sun_axis(day).extend(0.).to_array());
        assert_eq!(frame.u_time, [8., 0.05, 8., 0.]);
        assert_eq!(frame.climate, [day, 3., 0.75, 1.]);
        assert_eq!(frame.lanterns, light.lamps);
    }
}

#[test]
fn two_padded_arena_layers_and_reduced_motion_are_preserved() {
    let (mut client, _) = joined();
    let mut battle = encounter();
    battle.walkable_mask = [1; 13];
    battle.pillar_mask[0] = 4;
    battle.pit_mask[12] = 4096;
    client.receive(crate::Reply::BattleUpdate(Some(battle)), 0);
    client.state_mut().ui.reduced_motion = true;
    let s = client.state();
    let view = Frustum::new(s.camera.view_proj(1.6));
    let light = FrameLight::new(&s, 0., Shadow::matrix(&s), view.vp);
    let frame = FrameUniforms::new(FrameView {
        spells: &[],
        state: &s,
        view: &view,
        light: &light,
        t: 810.,
        wind: 0.,
        dt: 0.017,
        extent: [1440, 900],
    });
    let mut expected = [0.; 32];
    expected[..13].fill(1.);
    expected[0] = 5.;
    expected[12] = 4097.;
    expected[28] = 4096.;
    let actor = s.combat.tactics.visual[0].pos + Vec3::Y * 0.96;
    let clip = view.vp * actor.extend(1.);
    let projected = [clip.x / clip.w, clip.y / clip.w, clip.w];
    expected[13..16].copy_from_slice(&projected);
    expected[29..].copy_from_slice(&projected);
    assert_eq!(frame.arena_rows, expected);
    assert_eq!(frame.combat_fx, [0., 1., 0., 1.15]);
    assert_eq!(frame.u_time, [0.; 4]);
}
