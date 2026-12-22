use super::fixtures::{HEROES, PACK};
use super::*;
use crate::glb::{Scene, load};

fn triangles(scene: &Scene) -> i32 {
    scene.meshes.iter().flatten().map(|p| p.count / 3).sum()
}

#[test]
fn couture_bind_poses_cancel_only_for_skin() -> Result<()> {
    for (hero, count) in HEROES {
        let scene = load(hero, Layout::Skinned)?;
        assert_eq!(triangles(&scene), count);
        check_bind_pose(&scene)?;
    }
    Ok(())
}

fn check_bind_pose(scene: &Scene) -> Result<()> {
    assert_eq!(scene.nodes.len(), 29);
    assert_eq!(scene.materials[2].emission, [0.17, 0.9, 0.95]);
    assert!(
        scene.meshes[0]
            .iter()
            .all(|p| p.attributes.iter().all(|b| !b.is_empty()))
    );
    let rig = scene.rig.as_ref().ok_or("skin")?;
    assert_eq!(rig.inverse.len(), 24);
    let bind = rig.evaluate(&Frame {
        hips: rig.rest[1].w_axis.truncate(),
        ..Frame::default()
    });
    for matrix in bind.bones.into_iter().take(BONES) {
        assert!(Mat4::from_cols_array(&matrix).abs_diff_eq(Mat4::IDENTITY, 1e-6));
    }
    assert_eq!(bind.sockets.len(), 4);
    for (i, socket) in bind.sockets.iter().enumerate() {
        let parent = rig.parent[BONES + i];
        let rest = rig.inverse[parent].inverse() * scene.nodes[BONES + i].transform;
        assert!(socket.abs_diff_eq(rest, 1e-6));
    }
    assert!(bind.sockets[0].w_axis.y > 1.3);
    assert!(bind.sockets[1].w_axis.x < 0. && bind.sockets[2].w_axis.x > 0.);
    assert!(bind.sockets[1].transform_vector3(Vec3::Y).distance(Vec3::Y) > 0.15);
    assert!(bind.sockets[3].w_axis.z < 0.);
    Ok(())
}

#[test]
fn monsters_are_three_ordered_rigid_roots_with_tangent_space_atlases() -> Result<()> {
    let bytes = include_bytes!("../../../../../assets/runtime/monsters_pack.glb");
    let pack = load(bytes, Layout::Monsters)?;
    assert!(pack.rig.is_none());
    assert_eq!(pack.roots, [0, 1, 2]);
    for (i, name) in MONSTERS.into_iter().enumerate() {
        assert_eq!(pack.nodes[i].name, name);
        assert_eq!(pack.nodes[i].transform, Mat4::IDENTITY);
        assert_eq!(pack.meshes[i].len(), 3);
        for p in &pack.meshes[i] {
            assert!(p.attributes[..4].iter().all(|b| !b.is_empty()));
            assert!(p.attributes[4..].iter().all(|b| b.is_empty()));
        }
    }
    assert!(load(bytes, Layout::Textured).is_err());
    assert!(load(PACK, Layout::Monsters).is_err());
    Ok(())
}

#[test]
fn world_npcs_and_altars_have_six_rigid_couture_roots() -> Result<()> {
    let bytes = include_bytes!("../../../../../assets/runtime/world_npcs_and_altars.glb");
    let pack = load(bytes, Layout::WorldProps)?;
    assert!(pack.rig.is_none());
    assert_eq!(pack.roots, [0, 1, 2, 3, 4, 5]);
    for (i, name) in WORLD_PROPS.into_iter().enumerate() {
        assert_eq!(pack.nodes[i].name, name);
        assert_eq!(pack.nodes[i].transform, Mat4::IDENTITY);
        assert_eq!(pack.meshes[i].len(), 3);
        for p in &pack.meshes[i] {
            assert!(p.attributes[..4].iter().all(|b| !b.is_empty()));
            assert!(p.attributes[4..].iter().all(|b| b.is_empty()));
        }
    }
    assert!(load(bytes, Layout::Monsters).is_err());
    assert!(load(PACK, Layout::WorldProps).is_err());
    Ok(())
}

#[test]
fn nature_foliage_pack_has_eight_ordered_rigid_atlas_meshes() -> Result<()> {
    let bytes = include_bytes!("../../../../../assets/runtime/nature_foliage_pack.glb");
    let pack = load(bytes, Layout::Nature)?;
    assert!(pack.rig.is_none());
    assert_eq!(pack.roots, [0, 1, 2, 3, 4, 5, 6, 7]);
    for (i, name) in NATURE.into_iter().enumerate() {
        assert_eq!(pack.nodes[i].name, name);
        assert_eq!(pack.nodes[i].transform, Mat4::IDENTITY);
        assert_eq!(pack.meshes[i].len(), 3);
        for p in &pack.meshes[i] {
            assert!(p.attributes[..4].iter().all(|b| !b.is_empty()));
            assert!(p.attributes[4..].iter().all(|b| b.is_empty()));
        }
    }
    assert!(load(bytes, Layout::WorldProps).is_err());
    assert!(load(PACK, Layout::Nature).is_err());
    Ok(())
}

#[test]
fn all_equipment_roots_are_rigid_and_slot_ordered() -> Result<()> {
    let pack = load(PACK, Layout::Textured)?;
    assert_eq!(pack.roots.len(), 16);
    assert_eq!(triangles(&pack), 31_550);
    assert!(pack.rig.is_none());
    for (slot, kind) in ["Helm", "Weapon", "Offhand", "Cloak"]
        .into_iter()
        .enumerate()
    {
        for item in 1..=3 {
            let i = slot * 3 + item - 1;
            let node = &pack.nodes[pack.roots[i]];
            assert_eq!(node.name, format!("Equip_{kind}_{item}"));
            assert_eq!(node.mesh, Some(i));
            assert!(!pack.meshes[i].is_empty());
            for p in &pack.meshes[i] {
                assert!(p.attributes[4..].iter().all(|b| b.is_empty()));
                assert_eq!(p.attributes[2].len(), 2 * p.attributes[3].len());
            }
        }
    }
    Ok(())
}

#[test]
fn four_seamless_clips_animate_joints_and_right_hand_socket() -> Result<()> {
    for (hero, _) in HEROES {
        let rig = load(hero, Layout::Skinned)?.rig.ok_or("skin")?;
        check_clips(&rig);
    }
    Ok(())
}

fn check_clips(rig: &Rig) {
    assert_eq!(rig.clips.len(), 4);
    for (clip, duration) in rig.clips.iter().zip([2.4, 0.8, 0.55, WAVE_SECONDS]) {
        assert!((clip.duration() - duration).abs() < 1e-6);
        let start = rig.evaluate(&clip.sample(0.));
        let end = rig.evaluate(&clip.sample(duration));
        let middle = rig.evaluate(&clip.sample(duration * 0.25));
        assert_eq!(start.bones, end.bones);
        assert_eq!(start.sockets, end.sockets);
        assert_ne!(start.sockets, middle.sockets);
        assert!(middle.bones.as_flattened().iter().all(|v| v.is_finite()));
    }
    let idle = rig.sample(0., 0., 0., None);
    check_stance(rig);
    let wave = rig.sample(0., 0., 0., Some(0.7));
    assert!(wave.sockets[1].w_axis.y > idle.sockets[1].w_axis.y + 0.3);
    assert_eq!(idle.bones, rig.sample(0., 0., 0., Some(1.5)).bones);
    let walk = rig.sample(0., 0., 0.55, None);
    let run = rig.sample(0., 0., 1., None);
    assert_ne!(walk.bones, run.bones);
    let blend = rig.sample(0., 0., 0.65, None);
    for value in [walk, run] {
        assert_ne!(blend.bones, value.bones);
    }
}

fn check_stance(rig: &Rig) {
    use crate::world_state::{Life, RELEASE};
    let foot = |pose: &Palette, i: usize| {
        let pivot = rig.inverse[i].inverse().w_axis.truncate();
        (
            Mat4::from_cols_array(&pose.bones[i]).transform_point3(pivot),
            pivot.y,
        )
    };
    let hurt = Life {
        wounded: 1.,
        ..Life::default()
    };
    for class in kernel::ClassId::PLAYABLE {
        let at = |time, age, life: &Life| rig.fight(time, [0.; 3], age, class, life);
        let guard = at(0., 0., &Life::default());
        let head = guard.sockets[0].w_axis.y;
        // Breathing moves the guard, and low health lowers the head.
        assert_ne!(guard.bones, at(0.6, 0., &Life::default()).bones);
        assert!(at(0., 0., &hurt).sockets[0].w_axis.y < head - 0.05);
        let gather = at(0., 0.09, &Life::default());
        let release = at(0., RELEASE + 0.05, &Life::default());
        assert!(release.sockets[1].w_axis.y > guard.sockets[1].w_axis.y + 0.3);
        assert_ne!(gather.bones, release.bones);
        assert_eq!(at(0., 0.46, &Life::default()).bones, guard.bones);
        for pose in [&guard, &gather, &release, &at(0.4, 0.2, &hurt)] {
            assert!(pose.bones.as_flattened().iter().all(|v| v.is_finite()));
            // Both boots stay on the floor, one ahead of the other.
            let [left, right] = [rig.left_thigh + 2, 20].map(|i| foot(pose, i));
            for (p, floor) in [left, right] {
                assert!((p.y - floor).abs() < 0.012, "{class:?} {p:?} {floor}");
            }
            assert!(left.0.z > right.0.z + 0.1);
        }
        // A full run is the ordinary gait, so tiles never show a crouched slide.
        let run = rig.fight(0.3, [0.8, 1., 0.1], 0., class, &Life::default());
        assert_eq!(run.bones, rig.travelling(0.3, 0.8, 1., None, 0.1).bones);
    }
}

#[test]
fn clip_interpolates_at_subframe_times_on_the_short_rotation_arc() {
    let end = Frame {
        hips: Vec3::Y,
        rotations: [-Quat::from_rotation_x(TAU / 4.); BONES],
        ..Frame::default()
    };
    let clip = Clip {
        times: vec![0., 0.3, 0.7],
        frames: vec![Frame::default(), Frame::default(), end],
    };
    let pose = clip.sample(0.4);
    assert!(pose.hips.abs_diff_eq(Vec3::Y * 0.25, 1e-6));
    assert!(pose.rotations[1].abs_diff_eq(Quat::from_rotation_x(TAU / 16.), 1e-5));
}

#[test]
fn invalid_joint_and_mismatched_pack_are_rejected() -> Result<()> {
    let hero = HEROES[0].0;
    let scene = load(hero, Layout::Skinned)?;
    let offset = scene.meshes[0][0].attributes[4].as_ptr() as usize - hero.as_ptr() as usize;
    let mut bad = hero.to_vec();
    bad[offset] = 24;
    assert!(load(&bad, Layout::Skinned).is_err());
    assert!(load(PACK, Layout::Skinned).is_err());
    assert!(load(hero, Layout::Textured).is_err());
    Ok(())
}

#[test]
fn every_order_locks_both_ankles_through_support_even_while_waving() -> Result<()> {
    for (hero, _) in HEROES {
        let rig = load(hero, Layout::Skinned)?.rig.ok_or("skin")?;
        for (foot, phase) in [(rig.left_thigh + 2, 0.), (20, TAU * 0.5)] {
            let pivot = rig.inverse[foot].inverse().w_axis.truncate();
            for stride in [0.55, 1.] {
                let step = crate::world_state::step_length(stride);
                let ankle = |travel: f32| {
                    let pose = rig.travelling(
                        0.7,
                        phase + travel * TAU / (2. * step),
                        stride,
                        Some(0.7),
                        0.3,
                    );
                    Mat4::from_cols_array(&pose.bones[foot]).transform_point3(pivot)
                        + Vec3::Z * travel
                };
                let landing = ankle(0.);
                assert!((landing.y - pivot.y).abs() < 0.0001);
                for i in 1..=8_u8 {
                    let current = ankle(f32::from(i) * 0.05);
                    assert!(
                        current.abs_diff_eq(landing, 0.0001),
                        "{landing:?} -> {current:?}"
                    );
                }
            }
        }
    }
    Ok(())
}

#[test]
fn saddle_joints_reach_the_named_bones_and_hips_rest_on_the_socket() -> Result<()> {
    const JOINTS: [&str; RIDER_JOINTS] = [
        "Spine",
        "Chest",
        "Neck",
        "Head",
        "ShoulderL",
        "UpperArmL",
        "ForearmL",
        "HandL",
        "ShoulderR",
        "UpperArmR",
        "ForearmR",
        "HandR",
        "ThighL",
        "ShinL",
        "FootL",
        "ThighR",
        "ShinR",
        "FootR",
    ];
    for (hero, _) in HEROES {
        let scene = load(hero, Layout::Skinned)?;
        let rig = scene.rig.ok_or("skin")?;
        let rest = [[0., 0., 0., 1.]; RIDER_JOINTS];
        let pose = rig.seated(0., &rest, None);
        let hips = rig.inverse[1].inverse().w_axis.truncate();
        let seat = Mat4::from_cols_array(&pose.bones[1]).transform_point3(hips);
        assert!(seat.length() < 1e-5, "hips {seat}");
        for (i, name) in JOINTS.into_iter().enumerate() {
            let mut turned = rest;
            turned[i] = Quat::from_rotation_x(0.7).to_array();
            let moved = rig.seated(0., &turned, None);
            let first = (0..BONES)
                .find(|&b| pose.bones[b].map(f32::to_bits) != moved.bones[b].map(f32::to_bits));
            assert_eq!(scene.nodes[first.ok_or(name)?].name, name);
        }
        let hand = |wave| rig.seated(0., &rest, wave).sockets[1].w_axis;
        assert!(hand(Some(0.7)).distance(hand(None)) > 0.2, "riders wave");
        assert_eq!(hand(Some(1.5)), hand(None));
    }
    Ok(())
}
