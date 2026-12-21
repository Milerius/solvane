use super::*;

const GLB: &[u8] = include_bytes!("../../../../assets/runtime/valdoria_runtime.glb");

#[test]
fn all_runtime_chunks_bind_every_animated_mesh() -> Result<()> {
    let chunks: [&[u8]; 5] = [
        GLB,
        include_bytes!("../../../../assets/runtime/transit_and_interior.glb"),
        include_bytes!("../../../../assets/runtime/solmere_chunk.glb"),
        include_bytes!("../../../../assets/runtime/aethelwood_chunk.glb"),
        include_bytes!("../../../../assets/runtime/heroes_pack.glb"),
    ];
    for (index, bytes) in chunks.into_iter().enumerate() {
        let scene = parse(bytes)?;
        crate::render3d::validate(&scene, index)?;
        assert!(!scene.meshes.is_empty());
        if index == 4 {
            for &root in &scene.roots {
                let mut zones = 0;
                for &joint in &scene.nodes[root].children {
                    let mesh = scene.nodes[joint].mesh.ok_or("missing joint mesh")?;
                    for primitive in &scene.meshes[mesh] {
                        zones |= 1 << scene.materials[primitive.material].dye_zone;
                    }
                }
                assert_eq!(zones, 0b11111);
            }
        }
        for n in &scene.nodes {
            if n.name.starts_with("Anim_") || n.name == "Interior_Shrine" {
                assert!(n.mesh.is_some());
            }
        }
    }
    Ok(())
}

#[test]
fn island_and_cast_bind_exported_meshes_and_orbit_pivots() -> Result<()> {
    let island = parse(include_bytes!(
        "../../../../assets/runtime/world_dawnbreak_v2.glb"
    ))?;
    crate::render3d::validate(&island, 5)?;
    for name in [
        "Sanctuary_Ground",
        "Tally_Bowl",
        "Dawn_Skiff",
        "Silent_Crypt",
        "Resonance_Floor",
    ] {
        assert!(island.roots.iter().any(|&r| island.nodes[r].name == name));
    }
    let mut cast = parse(include_bytes!(
        "../../../../assets/runtime/dawnbreak_cast_pack.glb"
    ))?;
    cast.dawn_cast()?;
    let body = &cast.nodes[cast.roots[0]];
    let bell = &cast.nodes[cast.roots[1]];
    assert_eq!(body.name, "Keeper_Sunweave");
    // The staff shares HandR (14) from its ferrule through its lantern.
    let mut staff = (f32::INFINITY, f32::NEG_INFINITY);
    let mut joints = [false; rig::BONES];
    for part in &cast.meshes[body.mesh.ok_or("keeper mesh")?] {
        let vertices = part.attributes[0].as_chunks::<12>().0;
        let ids = part.attributes[4].as_chunks::<4>().0;
        assert_eq!(vertices.len(), ids.len());
        for (xyz, joint) in vertices.iter().zip(ids) {
            joints[usize::from(joint[0])] = true;
            if joint[0] == 14 {
                let y = f32::from_le_bytes(xyz.as_chunks::<4>().0[1]);
                staff = (staff.0.min(y), staff.1.max(y));
            }
        }
    }
    assert!(staff.0 < 0.02 && staff.1 > 1.6);
    assert!([1, 3, 5, 10, 14, 17, 20, 21].iter().all(|&id| joints[id]));
    assert_eq!(bell.name, "Hollow_Bell");
    for (&part, name) in bell
        .children
        .iter()
        .zip(["Undertow", "Meridian", "Countertone"])
    {
        let node = &cast.nodes[part];
        assert_eq!(node.name, name);
        assert!((node.transform.w_axis.y - 0.529).abs() < 0.001);
    }
    Ok(())
}

#[test]
fn exported_sanctuary() -> Result<()> {
    let s = parse(GLB)?;
    let expected = "Env_Island Env_Bridge Anim_Lanterns Anim_Pond Anim_Waterfall Env_Archway Anim_Runes Env_Shrine Env_OakTrunk Anim_Canopy Env_FoliageStatic Hero_Aegiswarden Aegis_Torso Aegis_Head Aegis_LegL Aegis_ArmL Aegis_LegR Aegis_ArmR Aegis_Cloak Hero_Riftweaver Rift_Torso Rift_Head Rift_LegL Rift_ArmL Rift_LegR Rift_ArmR Rift_Cloak Rift_Astrolabe Anim_Koi_0 Anim_Koi_1";
    assert!(
        s.nodes
            .iter()
            .map(|n| n.name.as_str())
            .eq(expected.split_whitespace())
    );
    assert_eq!(
        (s.nodes.len(), s.meshes.len(), s.materials.len()),
        (30, 28, 7)
    );
    assert_eq!(s.meshes.iter().map(Vec::len).sum::<usize>(), 66);
    assert_eq!(s.materials.iter().filter(|m| m.blend).count(), 2);
    assert_eq!(s.nodes[11].children.len(), 7);
    assert_eq!(s.nodes[19].children.len(), 8);
    Ok(())
}

#[test]
fn accessor_offsets_and_bounds() -> Result<()> {
    let bin = [9, 9, 8, 8, 1, 2, 3, 4];
    let v = Value::parse(&mut r#"{"buffer":0,"byteOffset":2,"byteLength":6}"#, 0)?;
    let a = Value::parse(
        &mut r#"{"bufferView":0,"byteOffset":2,"count":2,"type":"SCALAR","componentType":5123}"#,
        0,
    )?;
    let bytes = view(&v, &bin)?;
    assert_eq!(accessor(&a, &[bytes])?.bytes, [1, 2, 3, 4]);
    assert!(accessor(&a, &[&bytes[..5]]).is_err());
    assert!(view(&v, &bin[..7]).is_err());
    Ok(())
}

#[test]
fn rejects_corrupt_headers_chunks_and_indices() -> Result<()> {
    let scene = parse(GLB)?;
    let indices = scene.meshes[0][0].indices;
    let offset = indices.as_ptr() as usize - GLB.as_ptr() as usize;
    let mut invalid = GLB.to_vec();
    invalid[offset..offset + 2].fill(255);
    assert!(parse(&invalid).is_err());
    for i in [0, 4, 8, 12, 16] {
        let mut b = GLB.to_vec();
        b[i] ^= 255;
        assert!(parse(&b).is_err());
    }
    assert!(parse(&GLB[..19]).is_err());
    Ok(())
}
#[test]
fn botanical_instances_have_uvs_and_flexible_tips() -> Result<()> {
    let scene = load(
        include_bytes!("../../../../assets/runtime/dawnbreak_v2_foliage.glb"),
        Layout::Botanical,
    )?;
    assert_eq!((scene.roots.len(), scene.placements.len()), (10, 1209));
    let first = scene.nodes[scene.placements[0]].transform;
    let (scale, yaw, pos) = first.to_scale_rotation_translation();
    assert!(pos.abs_diff_eq(bevy_math::Vec3::new(-45.55, 4.9134, -12.28), 0.0005));
    assert!(scale.abs_diff_eq(bevy_math::Vec3::splat(1.04), 0.0001));
    assert!(yaw.abs_diff_eq(Quat::from_xyzw(0., 0.612_998_3, 0., 0.790_084_2), 0.0001));
    let mut counts = [0; 10];
    for &id in &scene.placements {
        let node = &scene.nodes[id];
        counts[node.mesh.ok_or("placement")?] += 1;
        assert!(node.transform.determinant() > 0.);
    }
    assert_eq!(counts, [43, 19, 31, 136, 360, 166, 118, 159, 135, 42]);
    for (i, &id) in scene.roots.iter().enumerate() {
        assert_eq!(scene.nodes[id].mesh, Some(i));
        if i < 3 {
            assert!(scene.meshes[i].iter().any(|p| p.material == 0));
            assert!(scene.meshes[i].iter().any(|p| p.material == 1));
        }
        for prim in &scene.meshes[i] {
            let rgba = prim.attributes[2].as_chunks::<4>().0;
            assert_eq!(prim.attributes[3].len(), rgba.len() * 8);
            if prim.material == 1 && i < 8 {
                let mut min = 1_f32;
                let mut max = 0_f32;
                for data in prim.attributes[3].as_chunks::<4>().0 {
                    let uv = f32::from_le_bytes(*data);
                    assert!((0.0..=1.0).contains(&uv));
                    min = min.min(uv);
                    max = max.max(uv);
                }
                assert!(max - min > 0.1);
                assert!(rgba.iter().any(|c| c[3] == 255));
            } else if prim.material == 0 {
                // Branch tips carry a small weight, but trunk bases are fixed.
                for (vertex, c) in prim.attributes[0].as_chunks::<12>().0.iter().zip(rgba) {
                    let y = f32::from_le_bytes(vertex[4..8].try_into().unwrap());
                    if y < 1. {
                        assert_eq!(c[3], 0);
                    }
                    assert!(c[3] < 40);
                }
            }
        }
    }
    Ok(())
}
