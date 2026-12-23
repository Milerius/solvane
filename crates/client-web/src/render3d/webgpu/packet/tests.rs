use super::*;
use bevy_math::Vec3;

#[test]
fn a_lethal_contact_keeps_the_element_and_guard_but_emits_one_flare() {
    use crate::world_state::tests::{encounter, joined};
    use proto::CombatLogEvent::{CastStarted, Damaged, Defeated};
    let (mut client, _) = joined();
    let mut battle = encounter();
    battle.units[1].hp = 3;
    battle.units[1].shield = 2;
    client.receive(crate::Reply::BattleUpdate(Some(battle.clone())), 0);
    battle.events = vec![
        CastStarted {
            unit: 0,
            to: battle.units[1].pos,
            spell_id: 32,
        },
        Damaged {
            unit: 1,
            amount: 5,
            backstab: false,
            flank: false,
        },
        Defeated(1),
    ];
    battle.units[1].hp = 0;
    battle.units[1].shield = 0;
    client.receive(crate::Reply::BattleUpdate(Some(battle)), 0);
    for _ in 0..10 {
        client.frame(0.05);
    }
    let mut buffer = [[0.; 8]; 64];
    {
        let s = client.state();
        let impacts = &s.combat.tactics.bursts;
        assert_eq!(impacts.len(), 2);
        assert!(!impacts[0].heavy && impacts[1].heavy);
        assert_eq!(impacts[0].absorbed, 2);
        let rows = FrameView::contacts(&s, &mut buffer);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0][7], f32::from(impacts[0].signature() | 128));
    }
    client.state_mut().combat.tactics.bursts[0].age += 0.02;
    assert_eq!(FrameView::contacts(&client.state(), &mut buffer).len(), 2);
    client.state_mut().combat.tactics.bursts.remove(0);
    assert_eq!(FrameView::contacts(&client.state(), &mut buffer).len(), 1);
}

#[test]
fn contacts_keep_the_newest_rows_and_expire_before_the_floaters() {
    use crate::render3d::State;
    use crate::world_state::tests::{encounter, joined};
    let (mut client, _) = joined();
    let mut b = encounter();
    client.receive(crate::Reply::BattleUpdate(Some(b.clone())), 0);
    b.events = vec![proto::CombatLogEvent::StatusTick {
        unit: 1,
        status: 0,
        amount: 2,
    }];
    client.receive(crate::Reply::BattleUpdate(Some(b)), 0);
    client.frame(0.01);
    let fx = client.state().combat.tactics.bursts[0];
    let pack = |s: &State| FrameView::contacts(s, &mut [[0.; 8]; 64]).to_vec();
    client.state_mut().combat.tactics.bursts = (1_u8..=70)
        .map(|n| {
            let mut row = fx;
            row.age = 0.325;
            row.pos = Vec3::splat(f32::from(n));
            row.direction = Vec3::NEG_Z;
            row
        })
        .collect();
    let rows = pack(&client.state());
    assert_eq!(rows.len(), 64);
    assert_eq!(rows[0], [70., 70., 70., 0.5, 0., 0., -1., 10.]);
    assert_eq!(rows[63][0], 7.);
    client.state_mut().ui.reduced_motion = true;
    for row in pack(&client.state()) {
        assert_eq!(row[7], 4106.);
    }
    for burst in &mut client.state_mut().combat.tactics.bursts {
        burst.age = 0.65;
    }
    assert_eq!(pack(&client.state()), [] as [[f32; 8]; 0]);
}

#[test]
fn ambient_draws_follow_the_same_climate_and_suppression_as_gl() {
    use crate::render3d::{Frustum, State, environment::FrameLight};
    use crate::world_state::tests::{encounter, joined};
    let (mut client, _) = joined();
    let scene = Scene::new();
    let mut packet = Packet::default();
    let mut ambient = |s: &State, weather, lamps, interior| {
        let view = Frustum::new(s.camera.view_proj(1.6));
        let mut light = FrameLight::new(s, 1., Mat4::IDENTITY, view.vp);
        light.climate = [930., weather, 1., lamps];
        light.biome[3] = interior;
        packet.prepare(
            &scene,
            FrameView {
                spells: &[],
                state: s,
                view: &view,
                light: &light,
                t: 1.,
                wind: 1.,
                dt: 0.015,
                extent: [1440, 900],
            },
        );
        packet.commands.iter().find(|c| c[5] == 16).copied()
    };
    assert_eq!(
        ambient(&client.state(), 3., 1., 0.),
        Some([0, 0, 4, 0, 760, 16])
    );
    assert_eq!(
        ambient(&client.state(), 1., 1., 0.),
        Some([0, 0, 4, 760, 192, 16])
    );
    assert_eq!(
        ambient(&client.state(), 0., 1., 0.),
        Some([0, 0, 4, 952, 44, 16])
    );
    assert_eq!(ambient(&client.state(), 0., 0., 0.), None);
    assert_eq!(ambient(&client.state(), 3., 1., 1.), None);
    client.state_mut().ui.reduced_motion = true;
    assert_eq!(ambient(&client.state(), 3., 1., 0.), None);
    client.state_mut().ui.reduced_motion = false;
    client.state_mut().hero.preview = Some([0; 12]);
    assert_eq!(ambient(&client.state(), 3., 1., 0.), None);
    client.state_mut().hero.preview = None;
    client.receive(crate::Reply::BattleUpdate(Some(encounter())), 0);
    assert_eq!(ambient(&client.state(), 3., 1., 0.), None);
}

#[test]
fn four_soa_planes_preserve_each_instance_and_shrink_with_the_logical_count() {
    let mut p = Packet::default();
    for count in [0_u16, 1, 63, 64, 65, 256, 1] {
        p.models.clear();
        p.surfaces.clear();
        p.commands.clear();
        for i in 0..count {
            let model = Mat4::from_translation(Vec3::splat(f32::from(i)))
                * Mat4::from_rotation_y(f32::from(i));
            p.instance(model, &Surface::new(8.));
        }
        p.draw([7, 3, 2], 0, 6, 0, Passes::ColorAndShadow);
        p.transpose();
        let n = usize::from(count);
        assert_eq!(p.transforms.len(), 4 * n);
        assert_eq!(p.surfaces.len(), n);
        for (i, model) in p.models.iter().enumerate() {
            for c in 0..4 {
                assert_eq!(p.transforms[c * n + i], model.col(c).to_array());
            }
        }
        if n > 0 {
            assert_eq!(p.commands, [[0x0007_0302, 0, 6, 0, u32::from(count), 3]]);
        } else {
            assert_eq!(p.commands, [] as [[u32; 6]; 0]);
        }
    }
}

#[test]
fn surface_matches_wgsl_material_dyes_flash_and_cast_hinges() {
    assert_eq!(size_of::<Surface>(), 160);
    let mut s = Surface::material(
        &Material {
            base: [0.5; 4],
            rough_metal: [0.2, 0.6],
            emission: [1., 0.4, 0.2],
            dye_zone: 3,
            blend: false,
        },
        19.,
    );
    s.dye(&[[0.1; 3], [0.2; 3], [0.3; 3], [0.4; 3]]);
    s.0[7] = 0.5;
    assert_eq!(&s.0[..4], &[0.5; 4]);
    assert_eq!(&s.0[4..12], &[0.2, 0.6, 19., 0.5, 1., 0.4, 0.2, 3.]);
    assert_eq!(&s.0[24..28], &[0.3, 0.3, 0.3, 1.]);
    assert_eq!(&s.0[32..], &[1.; 8]);
    s.gait((2., 0.75, -0.4));
    assert_eq!(&s.0[12..16], &[-1., 2., 0.75, -0.4]);
    // The four authored hinges must not drift between the two backends.
    let gl = include_str!("../../world.vert");
    let wgsl = include_str!("../../../../../../assets/shaders_wgsl/hero.wgsl");
    for [y, z] in [
        ["1.312", ".045"],
        ["1.23276", ".08536"],
        ["1.38892", ".07912"],
        ["1.29164", ".08104"],
    ] {
        assert!(gl.contains(&format!("vec2({y},-{z})")));
        assert!(wgsl.contains(&format!("vec2<f32>({y},-0{z})")));
    }
}

fn prepared(scene: &mut Scene, state: &crate::world_state::State<'_>, t: f32) -> Packet {
    use crate::render3d::{Frustum, environment::FrameLight};
    for chunk in &mut scene.chunks {
        chunk.animate(state, t);
    }
    let view = Frustum::new(state.camera.view_proj(1.6));
    let light = FrameLight::new(state, t, Mat4::IDENTITY, view.vp);
    let mut packet = Packet::default();
    packet.prepare(
        scene,
        FrameView {
            spells: &[],
            state,
            view: &view,
            light: &light,
            t,
            wind: t,
            dt: 0.015,
            extent: [1920, 1080],
        },
    );
    packet
}

// Surface words of every draw from one asset, with the pass mask.
fn drawn(packet: &Packet, asset: u32) -> Vec<(u32, [f32; 40])> {
    packet
        .commands
        .iter()
        .filter(|c| c[0] >> 16 == asset && c[5] != 16)
        .map(|c| {
            let first = usize::try_from(c[3]).unwrap_or_default();
            (c[5], packet.surfaces[first])
        })
        .collect()
}

#[test]
fn elder_gait_then_speech_and_both_cloud_banks_reach_the_surfaces() -> crate::JsResult {
    use crate::world_state::tests::{joined, snapshot_tick};
    let (mut client, mut peer) = joined();
    peer.space = crate::zone_view::ISLE;
    peer.pos = sim_core::dawnbreak_map::SPAWN_POS;
    for tick in [29, 30] {
        snapshot_tick(&mut client, vec![peer.clone()], tick, tick);
    }
    client.frame(0.05);
    let mut scene = Scene::new();
    scene.chunks.push(Chunk::upload(
        None,
        6,
        include_bytes!("../../../../../../assets/runtime/dawnbreak_cast_pack.glb"),
    )?);
    let s = client.state();
    let (phase, weight, look) = s.resident_motion(0);
    assert!(phase != 0. && weight > 0.8);
    let packet = prepared(&mut scene, &s, 2.);
    let body = drawn(&packet, 6);
    assert_ne!(body.len(), 0);
    for (passes, words) in &body {
        assert_eq!(*passes, 3, "color and shadow share the walk");
        assert_eq!(words[6], 16.);
        assert_eq!(words[12..16], [-1., phase, weight, look]);
    }
    let clouds = drawn(&packet, 15);
    let modes: Vec<_> = clouds.iter().map(|(p, w)| (*p, w[6])).collect();
    assert_eq!(modes, [(8, 13.), (8, 14.)]);

    let feet = s.residents().next().map(|r| r.1);
    let mut s = client.state_mut();
    let hero = s.hero.local.pos;
    s.camera.dialogue(4, feet, hero);
    s.camera.mouth(4, 0.75);
    let packet = prepared(&mut scene, &s.view(), 2.);
    let speech = drawn(&packet, 6);
    assert_eq!(speech.len(), body.len());
    for (_, words) in speech {
        assert_eq!((words[6], words[13]), (19., 0.75));
    }
    Ok(())
}

#[test]
fn only_the_crown_over_the_hero_fades_and_the_mainland_has_no_clouds() -> crate::JsResult {
    let (mut client, _) = crate::world_state::tests::joined();
    let mut scene = Scene::new();
    scene.chunks.push(Chunk::upload(
        None,
        0,
        include_bytes!("../../../../../../assets/runtime/valdoria_runtime.glb"),
    )?);
    scene.chunks[0].animate(&client.state(), 0.);
    let root = scene.chunks[0]
        .draws(layer::CROWN)
        .find(|(node, ..)| node.name.ends_with("_Canopy"))
        .ok_or("no canopy")?
        .0
        .transform
        .transform_point3(Vec3::ZERO);
    let mut foliage = |client: &mut crate::world_state::ClientWorld, root: Vec3| {
        let mut s = client.state_mut();
        s.hero.local.pos = root;
        s.camera.target = root;
        let packet = prepared(&mut scene, &s.view(), 1.);
        assert!(
            drawn(&packet, 15)
                .iter()
                .all(|(p, w)| (*p, w[6]) == (4, 4.))
        );
        drawn(&packet, 0)
            .into_iter()
            .filter(|(_, w)| (w[6] - 10.).abs() < 0.5)
            .collect::<Vec<_>>()
    };
    let far = foliage(&mut client, Vec3::splat(400.));
    assert_ne!(far.len(), 0);
    assert!(far.iter().all(|(p, w)| (*p, w[7]) == (3, 0.)));
    let near = foliage(&mut client, root);
    assert_eq!(near.len(), far.len());
    let faded: Vec<_> = near.iter().filter(|(p, _)| *p == 34).collect();
    assert!(faded.iter().all(|(_, w)| w[7] > 0. && w[7] <= 1.));
    assert_ne!(faded.len(), 0);
    Ok(())
}
