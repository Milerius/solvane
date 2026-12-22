use super::*;

#[test]
fn selection_keys_fit_three_candidates_in_a_cache_line() {
    assert!(3 * size_of::<DrawKey>() <= 64);
    assert!(size_of::<Palette>() >= 28 * 64);
}

#[test]
fn shadow_range_follows_the_orbit_target_in_world_space() {
    let target = Vec3::new(21., 1., -4.);
    assert!(casts_shadow(target, target + Vec3::Z * 22.));
    assert!(!casts_shadow(target, target - Vec3::X * 22.01));
}

#[test]
fn patrols_hover_but_combat_models_face_exactly_along_the_cardinal_axes() {
    let start = Vec3::new(1., 0.1, -1.);
    let at = |kind, time| Rigid::patrol(kind, start, 0., time).model;
    assert_eq!(at(0, 0.), at(0, 1.));
    assert_ne!(at(1, 0.).z_axis, at(1, 1.).z_axis);
    assert_ne!(at(2, 0.).w_axis, at(2, 1.).w_axis);
    for (dir, axis) in (0_u8..).zip([Vec3::Z, Vec3::X, Vec3::NEG_Z, Vec3::NEG_X]) {
        let pose = model(start, f32::from(dir) * std::f32::consts::FRAC_PI_2, 0.2);
        assert!(pose.transform_vector3(Vec3::Z).abs_diff_eq(axis, 1e-5));
        assert!(
            pose.transform_point3(Vec3::ZERO)
                .abs_diff_eq(start + axis * 0.2, 1e-5)
        );
    }
}

#[test]
fn only_a_streaming_peer_borrows_the_first_loaded_rig_and_pack() {
    let mut bodies = [None; 8];
    assert_eq!(body_for(&bodies, 6, true), None);
    bodies[4] = Some("Briarhex");
    bodies[1] = Some("Riftweaver");
    assert_eq!(body_for(&bodies, 4, false), Some((4, &"Briarhex")));
    assert_eq!(body_for(&bodies, 6, false), None);
    assert_eq!(body_for(&bodies, 6, true), Some((1, &"Riftweaver")));
    bodies[6] = Some("Galeblade");
    assert_eq!(body_for(&bodies, 6, true), Some((6, &"Galeblade")));
}

fn check_mount(index: u8, slot: usize, node: &str, triangles: i32) -> Result<(), &'static str> {
    let bytes = include_bytes!("../../../../../assets/runtime/equipment_act1_ext_pack.glb");
    let pack = glb::load(bytes, Layout::Wearables)?;
    let mut gear = [0; 4];
    gear[slot] = 4 + index;
    assert_eq!(wearables::visual_equipment(&gear)?, gear);
    assert!(crate::validated_equipment(&gear).is_err());
    assert_eq!(wearables::mesh(0, slot, gear[slot]), None);
    let mesh = wearables::mesh(1, slot, gear[slot]).ok_or("socket")?;
    assert_eq!(pack.nodes[mesh].name, node);
    assert_eq!(pack.nodes[mesh].mesh, Some(mesh));
    assert_eq!(
        pack.meshes[mesh].iter().map(|p| p.count / 3).sum::<i32>(),
        triangles
    );
    assert_eq!(wearables::covers_hair(gear[0]), slot == 0);
    for (class, (body, _)) in [0, 1, 2, 3, 4, 6]
        .into_iter()
        .zip(glb::rig::fixtures::HEROES)
    {
        let scene = glb::load(body, Layout::Skinned)?;
        let rig = scene.rig.ok_or("skin")?;
        assert_eq!(
            scene.nodes[glb::rig::BONES + slot].name,
            ["Socket_Head", "Socket_HandR", "Socket_HandL", "Socket_Back"][slot]
        );
        if slot == 0 {
            for (i, p) in scene.meshes[0].iter().enumerate() {
                let mut end = 0;
                for &(a, b) in wearables::hair(class, i) {
                    assert!(end <= a && a < b && b * 3 <= p.count);
                    end = b;
                }
            }
        }
        let idle = rig.sample(0., 0., 0., None);
        for pose in [
            idle,
            rig.travelling(0.5, 0.7, 1., None, 0.1),
            rig.fight(
                1.,
                [0.; 3],
                0.2,
                kernel::ClassId(u8::try_from(class).unwrap()),
                &crate::world_state::Life::default(),
            ),
        ] {
            let mount = model(Vec3::new(1., 0., 1.), 0.5, 0.) * pose.sockets[slot];
            assert!(mount.is_finite() && (mount.determinant() - 1.).abs() < 1e-4);
            for p in &pack.meshes[mesh] {
                let xyz: [f32; 3] = std::array::from_fn(|i| {
                    f32::from_le_bytes(p.attributes[0][i * 4..i * 4 + 4].try_into().unwrap())
                });
                let vertex = mount.transform_point3(xyz.into());
                assert!(vertex.is_finite() && vertex.distance(mount.w_axis.truncate()) < 1.6);
            }
        }
    }
    Ok(())
}

#[test]
fn mount_thistledown_cap_on_all_rigs() -> Result<(), &'static str> {
    check_mount(0, 0, "head_thistledown_cap", 2436)
}
#[test]
fn mount_amber_bough_on_all_rigs() -> Result<(), &'static str> {
    check_mount(1, 0, "head_amber_bough", 2796)
}
#[test]
fn mount_wake_silk_on_all_rigs() -> Result<(), &'static str> {
    check_mount(2, 3, "cloak_wake_silk", 2624)
}
#[test]
fn mount_eddy_crook_on_all_rigs() -> Result<(), &'static str> {
    check_mount(3, 1, "weapon_eddy_crook", 2722)
}
#[test]
fn mount_canopy_maul_on_all_rigs() -> Result<(), &'static str> {
    assert!(wearables::visual_equipment(&[0, 8, 9, 0]).is_err());
    check_mount(4, 1, "weapon_canopy_maul", 4016)
}
#[test]
fn mount_bark_sun_on_all_rigs() -> Result<(), &'static str> {
    check_mount(5, 2, "offhand_bark_sun", 3596)
}

#[test]
fn a_saddle_only_unpacks_a_known_mount_into_its_own_mesh() -> Result<(), &'static str> {
    let mut words = [0.; saddle::WORDS];
    for (word, i) in words.iter_mut().zip(0_u16..) {
        *word = f32::from(i);
    }
    for unknown in [0, 4, u8::MAX] {
        assert!(Saddle::unpack(unknown, &words).is_none());
    }
    let mut heroes = Heroes::new();
    for kind in 1..=3 {
        let s = Saddle::unpack(kind, &words).ok_or("mount")?;
        assert_eq!(s.pose.bones[31][15].to_bits(), 511_f32.to_bits());
        assert_eq!(s.seat.w_axis, glam::Vec4::new(524., 525., 526., 527.));
        assert_eq!(
            s.joints[17].map(f32::to_bits),
            [596., 597., 598., 599.].map(f32::to_bits)
        );
        let seat = heroes.mount(s, Vec3::X, Mat4::IDENTITY, true);
        assert_eq!(seat.w_axis.w.to_bits(), 527_f32.to_bits());
        let key = heroes.keys.last().ok_or("queued")?;
        assert_eq!(key.body(), (MOUNTS, usize::from(kind) - 1));
        assert!(!key.seated && key.shadow && key.gear == [0; 4]);
    }
    assert_eq!(heroes.visible_peers(), 0, "animals are not players");
    let radii: Vec<_> = heroes.contacts().map(|(_, r, _)| r.to_bits()).collect();
    assert_eq!(radii, [0.95_f32.to_bits(); 3]);
    Ok(())
}
