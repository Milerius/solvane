use super::*;

#[test]
fn layer_masks_preserve_separate_depth_and_composite_rules() {
    use layer::*;
    let motions = [
        Motion::Static,
        Motion::Bay,
        Motion::Water,
        Motion::Canopy,
        Motion::Foliage,
        Motion::Trees,
        Motion::Fire,
        Motion::Koi(true),
    ];
    for m in motions {
        for hidden in [false, true] {
            let passes = layers(m, hidden);
            assert_eq!(passes & SHADOW != 0, !hidden && m != Motion::Bay);
            assert_eq!(
                passes & OPAQUE != 0,
                !hidden && !matches!(m, Motion::Canopy | Motion::Bay)
            );
            assert_eq!(
                passes & BLEND != 0,
                !hidden && matches!(m, Motion::Water | Motion::Bay)
            );
            assert_eq!(passes & CROWN != 0, m == Motion::Canopy);
            assert_eq!(passes & BAY != 0, m == Motion::Bay);
        }
    }
}

#[test]
fn echo_tracks_the_patrol_and_the_ring_in_both_battle_views() {
    use crate::world_state::{
        tests::{encounter, joined},
        tile,
    };
    use sim_core::HOLLOW_ECHO;
    let (mut client, _) = joined();
    client.state_mut().combat.mobs = vec![HOLLOW_ECHO];
    client.frame(0.1);
    let at = |s: &super::super::State, t| echo_model(s, t).map(|m| m.w_axis.truncate());
    assert_eq!(at(&client.state(), 0.), Some(position(HOLLOW_ECHO.pos)));
    assert_ne!(at(&client.state(), 1.), at(&client.state(), 0.));
    let mut b = encounter();
    b.mob_id = HOLLOW_ECHO.id;
    b.origin = HOLLOW_ECHO.pos;
    b.origin.x_mm -= 4000;
    b.origin.z_mm -= 4000;
    b.units.truncate(2);
    b.units[1].kind = Some(sim_core::MobKind::HollowEcho);
    b.units[1].pos = kernel::CellCoord::new(6, 5);
    let target = tile(&b, b.units[1].pos);
    assert!((target.y - 1.0).abs() < 0.001);
    client.receive(crate::Reply::BattleUpdate(Some(b)), 0);
    let mut s = client.state_mut();
    assert_eq!(at(&s.view(), 0.), Some(target));
    for _ in 0..2 {
        s.combat.tactics.cycle_tactical();
        assert_eq!(at(&s.view(), 0.), Some(target));
    }
    s.combat.tactics.visual[1].hp = 0;
    assert!(at(&s.view(), 0.).is_none());
}

#[test]
fn cairn_orbits_its_parent() -> Result<(), &'static str> {
    let mut pack = glb::parse(include_bytes!(
        "../../../../../assets/runtime/heroes_pack.glb"
    ))?;
    let client = crate::world_state::ClientWorld::new("Mira".into(), [0; 12])?;
    let h = &client.state().hero.local;
    let index = pack
        .nodes
        .iter()
        .position(|n| n.name == "Golem_Cairn")
        .ok_or("cairn")?;
    let at = |t| cairn(&pack.nodes[index], h, t).transform_point3(Vec3::ZERO);
    assert!((at(0.).y - h.pos.y - 0.96).abs() < 1e-5);
    assert!(at(1.).distance(at(0.)) > 0.2);
    assert!((at(1.).y - at(0.).y).abs() > 0.03);
    let smith = pack
        .nodes
        .iter_mut()
        .find(|n| n.name == "Hero_Golemsmith")
        .ok_or("smith")?;
    smith.children.retain(|&child| child != index);
    assert_eq!(validate(&pack, 4), Err("Golem_Cairn"));
    Ok(())
}

#[test]
fn sanctuary_water_nodes_bind_to_brook_and_cascade_shaders() -> Result<(), &'static str> {
    let scene = glb::parse(include_bytes!(
        "../../../../../assets/runtime/world_dawnbreak_v2.glb"
    ))?;
    validate(&scene, ISLAND)?;
    for (name, mode) in [
        ("Sun_Dew_Brook", 11),
        ("Pond_Cascade", 12),
        ("Southern_Cleft", 12),
    ] {
        let mesh = scene
            .nodes
            .iter()
            .find(|n| n.name == name)
            .and_then(|n| n.mesh)
            .ok_or("missing river")?;
        assert!(
            scene.meshes[mesh]
                .iter()
                .any(|p| scene.materials[p.material].blend)
        );
        assert_eq!(surface_mode(name, binding(name)), mode);
    }
    Ok(())
}

#[test]
fn chambers_and_cast_load_the_runtime_glbs() -> Result<(), &'static str> {
    let mut scene = glb::parse(include_bytes!(
        "../../../../../assets/runtime/dungeon_belfry.glb"
    ))?;
    chambers::prepare(&mut scene, HALL)?;
    assert_eq!(scene.meshes.len(), 10);
    for (&root, origin) in scene
        .roots
        .iter()
        .zip([[-22., 0., -4.], [-4., 2., -4.], [14., 4., -4.]])
    {
        let parent = &scene.nodes[root];
        assert_eq!(
            parent.transform.w_axis.truncate(),
            Vec3::from_array(origin) + Vec3::new(4., 0., 4.)
        );
    }
    let mut actors = glb::parse(include_bytes!(
        "../../../../../assets/runtime/act1_cast_pack.glb"
    ))?;
    chambers::prepare(&mut actors, MAIN_CAST)?;
    for (i, &r) in actors.roots.iter().enumerate() {
        assert_eq!(actors.nodes[r].mesh, Some(i));
        assert_eq!(actors.nodes[r].children, [] as [usize; 0]);
    }
    Ok(())
}

#[test]
fn signed_bells_and_spire_tiles_share_the_world_origin() {
    use crate::world_state::{
        bell_pad,
        tests::{encounter, joined},
        tile,
    };
    use kernel::CellCoord as Cell;
    let (mut client, _) = joined();
    let mut b = encounter();
    b.mob_id = sim_core::BELFRY_DUNGEON;
    b.board_id = kernel::BoardId(7);
    b.origin = kernel::WorldPos {
        x_mm: 12000,
        y_mm: 4000,
        z_mm: -6000,
    };
    b.dungeon_room = 3;
    b.active_pillar = Some(Cell::new(6, 1));
    b.units[1].kind = Some(sim_core::MobKind::BellArchon);
    b.units[1].pos = Cell::new(6, 5);
    b.hero_turn = true;
    for (x, y, z) in [(4, 6, 0.), (8, 6, 0.), (6, 1, -5.), (6, 11, 5.)] {
        let p = Cell::new(x, y);
        assert!(tile(&b, p).abs_diff_eq(Vec3::new(12. + f32::from(x), 4., z), 0.00001));
        assert!(kernel::dungeon::BELL_PADS.contains(&bell_pad(p)));
    }
    client.receive(crate::Reply::BattleUpdate(Some(b)), 0);
    let s = client.state();
    let archon = chambers::enemy(&s, sim_core::MobKind::BellArchon, 0.);
    assert!(archon.is_some_and(|m| {
        m.w_axis
            .truncate()
            .abs_diff_eq(Vec3::new(18., 4., -1.), 0.00001)
    }));
}

#[test]
fn bestiary_turntable_uses_selected_mesh_and_restores_hero_on_disconnect() {
    let (mut client, _) = crate::world_state::tests::joined();
    for kind in sim_core::MobKind::ALL {
        let mut s = client.state_mut();
        let id = kind as u8;
        s.hero.preview_monster = Some(id);
        let view = s.view();
        assert_eq!(view.heroes().count(), 0);
        assert_eq!(echo_model(&view, 0.).is_some(), matches!(id, 3 | 16));
        for candidate in &sim_core::MobKind::ALL[12..16] {
            assert_eq!(
                chambers::enemy(&view, *candidate, 0.).is_some(),
                kind == *candidate
            );
        }
    }
    client.disconnect();
    let s = client.state();
    assert!(s.hero.preview_monster.is_none());
    assert!(s.heroes().next().is_some());
}

#[test]
fn cast_masks_move_only_lower_head_vertices_down_at_twelve_degrees() -> Result<(), &'static str> {
    let island = glb::parse(include_bytes!(
        "../../../../../assets/runtime/dawnbreak_cast_pack.glb"
    ))?;
    let mainland = glb::parse(include_bytes!(
        "../../../../../assets/runtime/act1_cast_pack.glb"
    ))?;
    for (mesh, y, z, count) in [
        (&island.meshes[0], 1.312, -0.045, 78),
        (&mainland.meshes[0], 1.23276, -0.08536, 119),
        (&mainland.meshes[1], 1.38892, -0.07912, 51),
        (&mainland.meshes[2], 1.29164, -0.08104, 119),
    ] {
        let mut flagged = 0;
        for p in mesh {
            for (j, point) in p.attributes[4]
                .as_chunks::<4>()
                .0
                .iter()
                .zip(p.attributes[0].as_chunks::<12>().0)
            {
                if j[1] == 0 {
                    continue;
                }
                assert_eq!(*j, [5, 1, 0, 0]);
                let dy = f32::from_le_bytes(point[4..8].try_into().map_err(|_| "y")?) - y;
                let dz = f32::from_le_bytes(point[8..].try_into().map_err(|_| "z")?) - z;
                let (s, c) = 12_f32.to_radians().sin_cos();
                assert!(dy * c + dz * s < dy);
                flagged += 1;
            }
        }
        assert_eq!(flagged, count);
    }
    Ok(())
}

#[test]
fn the_packed_hall_isolated_from_transit_has_animated_fire_and_light_anchors()
-> Result<(), &'static str> {
    use crate::world_state::tests::{joined, snapshot_tick};
    let bytes = include_bytes!("../../../../../assets/runtime/transit_and_interior.glb");
    assert!(bytes.len() <= 2_621_440);
    let data = glb::parse(bytes)?;
    validate(&data, 1)?;
    let mut scene = Chunk::upload(None, 1, bytes).map_err(|_| "transit upload")?;
    let (mut client, mut peer) = joined();
    peer.space = crate::zone_view::SHRINE;
    peer.pos = sim_core::SHRINE_SPAWN_POS;
    snapshot_tick(&mut client, vec![peer], 2, 2);
    client.frame(0.02);
    let s = client.state();
    scene.animate(&s, 0.);
    let mut lights = vec![];
    let mut table = false;
    let mut stairs = 0;
    for (node, model, mode) in scene.draws(layer::OPAQUE) {
        assert_eq!(
            mode,
            if node.name == "Anim_Interior_Fire" {
                6
            } else {
                15
            }
        );
        if node.name.starts_with("Guild_Lantern_") || node.name.starts_with("Guild_Chandelier_") {
            lights.push(model.w_axis.truncate());
        }
        if node.name == "Continent_Map_Table" {
            table = true;
            assert_eq!(model.transform_point3(Vec3::ZERO), Vec3::ZERO);
        }
        stairs += usize::from(node.name.starts_with("Guild_Stair_"));
    }
    assert!(table && stairs == 2);
    assert_eq!(lights.len(), sim_core::LANTERN_POSITIONS[3].len());
    for &p in sim_core::LANTERN_POSITIONS[3] {
        assert!(lights.iter().any(|q| q.distance(position(p)) < 0.001));
    }
    let fire = |chunk: &Chunk| {
        chunk
            .draws(layer::OPAQUE)
            .find_map(|(n, m, _)| (n.name == "Anim_Interior_Fire").then_some(m))
            .ok_or("fire")
    };
    let cold = fire(&scene)?;
    scene.animate(&s, 0.2);
    let hot = fire(&scene)?;
    assert_eq!(cold.w_axis, hot.w_axis);
    assert_ne!(cold.y_axis, hot.y_axis);
    Ok(())
}
