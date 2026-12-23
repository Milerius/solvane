use super::*;
#[test]
fn route_tracks_ten_hz_server_and_finishes_at_shrine() {
    let (mut s, p) = joined();
    let mut server = sim::spawn_valdoria_world();
    sim::add_free_player(&mut server, p.char_id, p.name, p.class);
    let dest = sim::SHRINE_DOOR_POS;
    sim::set_player_destination(&mut server, p.char_id, dest.x_mm, dest.z_mm);
    s.predict(
        2,
        Intent::MoveTo {
            x_mm: dest.x_mm,
            z_mm: dest.z_mm,
        },
    );
    assert_eq!(s.state().motion.path.last(), Some(&position(dest)));
    let mut ticks = 0;
    while !s.state().motion.path.is_empty() || ticks < 10 {
        for _ in 0..6 {
            let before = s.state().hero.local.pos;
            s.frame(1. / 60.);
            assert!(before.distance(s.state().hero.local.pos) < 0.12);
        }
        sim::step_free_world(&mut server, 100);
        snapshot(&mut s, sim::snapshot_free_world(&mut server), 2);
        ticks += 1;
        assert!(ticks < 900, "still walking");
    }
    assert!(s.state().hero.local.pos.distance(position(dest)) < 0.002);
    assert_eq!(s.state().zone.poi, Some(Poi::ShrineDoor));
}

#[test]
fn stale_snapshot_does_not_cancel_new_motion_or_class() {
    let (mut s, p) = joined();
    s.predict(
        2,
        Intent::Steer {
            dir_x: 100,
            dir_z: 0,
        },
    );
    s.predict(3, Intent::SwitchClass(ClassId::RIFTWEAVER));
    s.frame(0.016);
    let x = s.state().hero.local.pos.x;
    snapshot(&mut s, vec![p.clone()], 1);
    s.frame(0.016);
    assert!(s.state().hero.local.pos.x > x);
    assert_eq!(s.state().hero.local.class, ClassId::RIFTWEAVER);
    assert_eq!(s.state().hero.local.equipment, [2, 2, 2, 1]);
    s.predict(4, Intent::Steer { dir_x: 0, dir_z: 0 });
    snapshot(&mut s, vec![p.clone()], 4);
    for _ in 0..60 {
        s.frame(1. / 60.);
    }
    assert!(s.state().hero.local.pos.distance(position(p.pos)) < 0.001);
    assert_eq!(s.state().hero.local.class, p.class);
    assert_eq!(s.state().hero.local.equipment, p.equipment);
}

#[test]
fn peers_interpolate_and_leave() {
    let (mut s, mut p) = joined();
    p.char_id = CharId(7);
    snapshot(&mut s, vec![p.clone()], 1);
    p.pos.x_mm += 340;
    p.equipment = [2, 3, 0, 0];
    snapshot(&mut s, vec![p.clone()], 2);
    s.frame(0.05);
    assert_eq!(s.state().peers.remotes[0].equipment, p.equipment);
    assert!((s.state().peers.remotes[0].pos.x - position(p.pos).x + 0.255).abs() < 0.001);
    snapshot(&mut s, vec![], 3);
    assert_eq!(s.state().heroes().count(), 1);
}

#[test]
fn predicted_routes_cross_both_causeways_with_the_correct_footing() {
    for (index, surface) in [(1, SurfaceKind::Bridge), (2, SurfaceKind::Wood)] {
        let (mut client, p) = joined();
        let (region, arch) = sim::WAYSTONES[index];
        travel_to(&mut client, 2, arch);
        // The grid knows one kind of deck. Only the northern one is timber.
        let on_span = |point: Vec3| {
            let space = crate::zone_view::MAINLAND;
            let (x, z) = (
                crate::camera::millimeters(point.x),
                crate::camera::millimeters(point.z),
            );
            Map::surface_at_mm(space, x, z) == SurfaceKind::Bridge
                && crate::zone_view::timber_bridge(space, z) == (surface == SurfaceKind::Wood)
        };
        assert!(client.state().motion.path.iter().copied().any(on_span));
        let mut server = sim::spawn_valdoria_world();
        sim::add_free_player(&mut server, p.char_id, p.name, p.class);
        sim::set_player_destination(&mut server, p.char_id, arch.x_mm, arch.z_mm);
        let mut crossed = false;
        let mut ticks = 0;
        while !client.state().motion.path.is_empty() || ticks < 110 {
            ticks += 1;
            assert!(ticks < 3000, "still walking");
            for _ in 0..5 {
                let before = client.state().hero.local.pos;
                client.frame(0.02);
                let state = client.state();
                assert!(before.distance(state.hero.local.pos) < 0.20);
                if on_span(state.hero.local.pos) {
                    crossed = true;
                    assert_eq!(state.zone.surface, surface);
                }
            }
            sim::step_free_world(&mut server, 100);
            snapshot(&mut client, sim::snapshot_free_world(&mut server), 2);
        }
        let state = client.state();
        assert!(crossed);
        assert_eq!(state.zone.mask, RegionId::Valdoria.bit() | region.bit());
        assert_eq!(state.zone.region, region);
        assert!(state.zone.biome[index] > 0.75);
        assert_eq!(state.zone.poi, Some(Poi::WaystoneArch));
        assert!(state.can_warp(RegionId::Valdoria));
    }
}

#[test]
fn toggling_gait_preserves_route_and_changes_speed() {
    let (mut client, _) = joined();
    travel_to(&mut client, 2, sim::SHRINE_ENTRANCE_POS);
    for (seq, run, speed) in [(3, false, 2600), (4, true, 4400)] {
        client.predict(seq, Intent::SetRunMode(run));
        assert_eq!(client.state().motion.run, run);
        let p = client.player();
        assert_eq!(p.speed_mm_s, speed);
        assert_eq!(p.waypoints.len(), client.state().motion.path.len());
        assert_eq!(p.waypoints.last().copied(), client.state().motion.goal);
        assert!(client.state().motion.goal.is_some());
    }
}

#[test]
fn shrine_walk_and_doorstep_return_clear_old_paths_and_camera_offsets() {
    let (mut client, mut p) = joined();
    let mut other = p.clone();
    other.char_id = CharId(5);
    snapshot(&mut client, vec![p.clone(), other.clone()], 1);
    travel_to(&mut client, 2, sim::SHRINE_ENTRANCE_POS);
    client.predict(3, Intent::ToggleShrineDoor);
    p.space = crate::zone_view::SHRINE;
    p.pos = sim::SHRINE_SPAWN_POS;
    snapshot(&mut client, vec![p.clone(), other], 3);
    client.frame(0.02);
    assert_eq!(client.state().heroes().count(), 1);
    assert_eq!(client.state().camera.target, focus(position(p.pos)));
    assert_eq!(client.state().ui.cue, Some(Cue::Door));
    assert_eq!(client.state().zone.poi, Some(Poi::ShrineDoor));
    assert_eq!(client.state().motion.path, Vec::<Vec3>::new());
    travel_to(&mut client, 4, sim::AUDIO_ANCHORS[3].1);
    assert!(client.state().motion.path.len() > 2);
    for &point in &client.state().motion.path {
        assert_eq!(
            point,
            ground(
                p.space,
                (
                    crate::camera::millimeters(point.x),
                    crate::camera::millimeters(point.z)
                )
            )
        );
    }
    for _ in 0..40 {
        client.frame(0.1);
    }
    assert!(client.state().hero.local.pos.z < -1. && client.state().zone.biome[3] > 0.99);
    assert_eq!(client.state().zone.poi, None);
    travel_to(&mut client, 5, sim::SHRINE_EXIT_POS);
    for _ in 0..40 {
        client.frame(0.1);
    }
    assert_eq!(client.state().zone.poi, Some(Poi::ShrineDoor));
    client.predict(6, Intent::ToggleShrineDoor);
    p.space = crate::zone_view::MAINLAND;
    p.pos = sim::SHRINE_ENTRANCE_POS;
    snapshot(&mut client, vec![p.clone()], 6);
    client.frame(0.016);
    assert_eq!(client.state().hero.local.pos, position(p.pos));
    assert_eq!(client.state().camera.target, focus(position(p.pos)));
}

#[test]
fn skiff_interpolates_both_riders_and_only_offers_docked_actions() {
    let (mut client, mut p) = joined();
    client.state_mut().hero.local.pos = position(sim::SKIFF_SOLMERE_DOCK);
    assert_eq!(client.state().nearby(), Some(Poi::Skiff));
    client.predict(2, Intent::ToggleSkiff);
    let mut boat = proto::SkiffSnapshot::from(&sim::SkiffState::default());
    p.aboard_skiff = true;
    p.surface = SurfaceKind::Wood;
    p.pos = boat.pos;
    p.pos.y_mm += 250;
    let mut other = p.clone();
    other.char_id = CharId(55);
    snapshot(&mut client, vec![p.clone(), other.clone()], 2);
    client.frame(0.016);
    assert_eq!(client.state().ui.cue, Some(Cue::Bell));
    assert_eq!(client.state().zone.poi, Some(Poi::Skiff));
    boat.phase = kernel::SkiffPhase::SailingToAethelwood;
    boat.pos.x_mm -= 240;
    boat.yaw_mrad = -1800;
    client.receive(
        Reply::Snapshot {
            total_online: 2,
            server_tick_us: 400,
            mobs: vec![],
            satchel: [0; 3],
            harvest_ready_mask: 4095,
            emotes: vec![],
            players: vec![p, other],
            last_seq: 2,
            tick: 2,
            skiff: boat,
        },
        0,
    );
    assert!(!client.frame(0.05));
    let state = client.state();
    assert_eq!(state.zone.poi, None);
    assert!((state.zone.skiff.pos.x - position(sim::SKIFF_SOLMERE_WATER).x + 0.12).abs() < 0.001);
    assert!((-1.8..-1.571).contains(&state.zone.skiff.yaw));
    assert_eq!(state.heroes().count(), 2);
    assert_eq!(state.hero.local.pos, state.zone.skiff.deck());
    assert_ne!(state.hero.local.pos, state.peers.remotes[0].pos);
    for h in state.heroes() {
        assert!((h.pos.y - state.zone.skiff.pos.y - 0.25).abs() < 0.001);
        assert!(h.pos.distance(state.zone.skiff.deck()) < 0.8);
        assert!((h.yaw - state.zone.skiff.yaw).abs() < 0.001);
    }
}

#[test]
fn attunement_is_confirmed_once_and_travel_waits_for_server() {
    let (mut client, mut p) = joined();
    let target = RegionId::Solmere;
    assert!(!client.state().can_warp(target));
    p.attuned_mask |= target.bit();
    snapshot(&mut client, vec![p.clone()], 1);
    assert!(client.state().can_warp(target));
    assert_eq!(client.state_mut().ui.cue.take(), Some(Cue::Waystone));
    assert_eq!(
        client.state().ui.toast.as_ref().map(|t| t.0.as_str()),
        Some("waystone_attuned")
    );
    client.predict(2, Intent::WarpWaystone(target));
    snapshot(&mut client, vec![p.clone()], 1);
    assert_eq!(client.state().net.pending_travel, Some(2));
    assert_eq!(client.state().ui.cue, None);
    client.receive(
        Reply::Rejected {
            seq: 2,
            reason: "waystone_locked".into(),
        },
        0,
    );
    assert!(client.state().net.online);
    assert_eq!(client.state().net.pending_travel, None);
    client.predict(3, Intent::WarpWaystone(target));
    p.region = target;
    p.pos = sim::SKIFF_SOLMERE_DOCK;
    snapshot(&mut client, vec![p.clone()], 3);
    client.frame(0.016);
    assert!(client.state().hero.local.pos.distance(position(p.pos)) < 0.001);
    assert_eq!(client.state().camera.target, focus(position(p.pos)));
    assert_eq!(client.state().ui.cue, Some(Cue::Waystone));
    for _ in 0..30 {
        client.frame(0.1);
    }
    assert!(client.state().ui.toast.is_none());
}

#[test]
fn dawn_skiff_waits_for_the_room_and_filters_peers_and_sites_by_space() {
    let (mut client, mut peer) = joined();
    client.frame(0.1);
    assert_eq!(client.state().interaction(), Some(Poi::Site(8)));
    client.predict(1, Intent::TravelDawnbreak { to_mainland: false });
    assert_eq!(client.state().zone.space, crate::zone_view::MAINLAND);
    assert_eq!(client.state().interaction(), None);
    let mut mainland = peer.clone();
    mainland.char_id = CharId(501);
    peer.space = crate::zone_view::ISLE;
    peer.pos = sim::dawnbreak_map::JETTY;
    assert_eq!(
        Map::world_to_cell(peer.space, peer.pos.x_mm, peer.pos.z_mm),
        Some((279, 252))
    );
    let mut other = peer.clone();
    other.char_id = CharId(502);
    let yaw = client.state().camera.yaw;
    snapshot(&mut client, vec![peer.clone(), mainland, other], 1);
    client.frame(0.1);
    let s = client.state();
    assert!((s.camera.yaw - yaw).abs() < 0.001);
    assert_eq!(s.interaction(), Some(Poi::Site(7)));
    assert_eq!(
        s.heroes().map(|h| h.id).collect::<Vec<_>>(),
        [peer.char_id, CharId(502)]
    );
    client.predict(2, Intent::TravelDawnbreak { to_mainland: true });
    assert_eq!(client.state().zone.space, crate::zone_view::ISLE);
    peer.space = crate::zone_view::MAINLAND;
    peer.pos = sim::SPAWN_POS;
    snapshot(&mut client, vec![peer], 2);
    client.frame(0.1);
    assert_eq!(client.state().interaction(), Some(Poi::Site(8)));
    assert_eq!(client.state().heroes().count(), 1);
}

#[test]
fn isle_targets_share_the_server_grid_and_harvest_bits() {
    let (mut client, _) = joined();
    let mut s = client.state_mut();
    s.zone.space = crate::zone_view::ISLE;
    let at = |c, r| {
        ground(
            crate::zone_view::ISLE,
            Map::cell_center_mm(crate::zone_view::ISLE, c, r),
        )
    };
    s.peers.residents[0].pos = position(sim::dawnbreak_map::NPCS[0].pos);
    assert_eq!(s.peers.residents[0].pos, at(31, 211));
    for (stand, id) in [
        (sim::dawnbreak_map::NPCS[0], 4),
        (sim::dawnbreak_map::FIXTURES[0], 5),
        (sim::dawnbreak_map::FIXTURES[1], 6),
    ] {
        s.net.authoritative = stand.pos;
        s.hero.local.pos = position(stand.pos);
        assert_eq!(s.view().nearby(), Some(Poi::Site(id)));
    }
    for (id, stand) in (0..).zip(sim::dawnbreak_map::WORKSHOPS) {
        s.net.authoritative = stand.pos;
        s.hero.local.pos = position(stand.pos);
        assert_eq!(s.view().interaction(), Some(Poi::Workshop(id)));
    }
    assert_eq!(sim::DAWNBREAK_NODES.len(), 32);
    for n in sim::DAWNBREAK_NODES {
        s.hero.local.pos = position(n.pos);
        s.zone.harvest_ready_mask = 1 << n.id;
        assert_eq!(s.view().interaction(), Some(Poi::Harvest(n.id)));
        s.zone.harvest_ready_mask = 0;
        assert_eq!(s.view().interaction(), None);
    }
    s.combat.mobs = vec![sim::HOLLOW_ECHO];
    s.net.authoritative = sim::HOLLOW_ECHO.pos;
    s.hero.local.pos = at(157, 107);
    assert_eq!(
        s.view().interaction(),
        Some(Poi::Challenge(sim::HOLLOW_ECHO.id))
    );
    s.hero.local.pos = at(156, 107);
    assert_eq!(s.view().interaction(), None);
}

#[test]
fn harvest_pill_checks_all_sites_height_cooldown_and_space() {
    let (mut client, _) = joined();
    let mut state = client.state_mut();
    for site in sim::HARVEST_NODES {
        state.hero.local.pos = position(site.pos);
        state.zone.harvest_ready_mask = 1 << site.id;
        assert_eq!(state.view().harvest_target(), Some(site.id));
        state.hero.local.pos.y += 2.4;
        assert_eq!(state.view().harvest_target(), Some(site.id));
        state.hero.local.pos.y += 0.001;
        assert_eq!(state.view().harvest_target(), None);
        state.hero.local.pos = position(site.pos);
        state.zone.space = crate::zone_view::SHRINE;
        assert_eq!(state.view().harvest_target(), None);
        state.zone.space = crate::zone_view::MAINLAND;
        state.zone.harvest_ready_mask = 0;
        assert_eq!(state.view().harvest_target(), None);
    }
}

#[test]
fn sites_are_walkable_reachable_clear_of_patrols_and_interactive() -> Result<(), &'static str> {
    let (mut client, _) = joined();
    let mut s = client.state_mut();
    // A guide's own stand may lie next to a door or a pier. Meet them away from it.
    for id in 0..3 {
        let stand = position(sim::npc_pose(id, 0).0);
        s.peers.guides[usize::from(id)].pos = (0..600)
            .map(|tick| position(sim::npc_pose(id, tick).0))
            .max_by(|a, b| a.distance(stand).total_cmp(&b.distance(stand)))
            .ok_or("guide")?;
    }
    let space = crate::zone_view::MAINLAND;
    let spawn = sim::SPAWN_POS;
    let start = Map::world_to_cell(space, spawn.x_mm, spawn.z_mm).ok_or("missing cell")?;
    s.combat.mobs = sim::CombatRoom::default().mobs();
    for (id, p, _, _) in s.view().sites().collect::<Vec<_>>() {
        let (x, z) = (
            crate::camera::millimeters(p.x),
            crate::camera::millimeters(p.z),
        );
        assert!(Map::surface_at_mm(space, x, z).is_walkable());
        assert_eq!(Map::region_at_mm(x, z), RegionId::from_u8(id % 3));
        let end = Map::world_to_cell(space, x, z).ok_or("missing cell")?;
        assert_eq!(Map::find_path(space, start, end).last(), Some(&end));
        for group in sim::ROAMING_MOBS {
            let (left, top) = group.start;
            let dx = f64::from(x - x.clamp(left, left + 1000));
            let dz = f64::from(z - z.clamp(top, top + 1000));
            assert!(dx.hypot(dz) >= 1500.);
        }
        s.hero.local.pos = p;
        s.zone.poi = s.view().nearby();
        assert_eq!(s.view().interaction(), Some(Poi::Site(id)));
        s.hero.local.pos += Vec3::X * 3.01;
        assert_ne!(s.view().interaction(), Some(Poi::Site(id)));
    }
    Ok(())
}

#[test]
fn authoritative_hatch_reach_and_story_ack_follow_the_world_sequence() {
    let (mut client, mut peer) = joined();
    peer.pos = sim::BELFRY_GATE_POS;
    snapshot(&mut client, vec![peer.clone()], 1);
    client.state_mut().hero.local.pos = position(peer.pos);
    assert_eq!(client.state().interaction(), Some(Poi::Site(19)));
    client.predict(4, Intent::StoryStep(5));
    snapshot(&mut client, vec![peer.clone()], 3);
    assert_eq!(client.state().ui.story, Some(4));
    snapshot(&mut client, vec![peer.clone()], 4);
    assert_eq!(client.state().ui.story, None);
    client.predict(5, Intent::StoryStep(5));
    client.receive(
        Reply::Rejected {
            seq: 5,
            reason: "too_far".into(),
        },
        0,
    );
    assert_eq!(client.state().ui.story, None);
    peer.pos.x_mm += 1501;
    snapshot(&mut client, vec![peer], 5);
    assert_ne!(client.state().interaction(), Some(Poi::Site(19)));
}

#[test]
fn client_climbs_one_flight_and_descends_the_other_with_server_snapshots() {
    let (mut client, mut p) = joined();
    let mut server = sim::spawn_valdoria_world();
    sim::add_free_player(&mut server, p.char_id, p.name.clone(), p.class);
    let entry = sim::SHRINE_ENTRANCE_POS;
    sim::set_player_destination(&mut server, p.char_id, entry.x_mm, entry.z_mm);
    sim::step_free_world(&mut server, 60_000);
    sim::toggle_shrine_door(&mut server, p.char_id).unwrap();
    p.space = crate::zone_view::SHRINE;
    p.pos = sim::SHRINE_SPAWN_POS;
    let mut tick = 2;
    snapshot_tick(&mut client, vec![p.clone()], 2, tick);
    client.frame(0.02);
    for (seq, x_mm, z_mm, y_mm) in [
        (3, -4750, -8750, 3360),
        (4, 4750, -8750, 3360),
        (5, 4750, 1250, 0),
    ] {
        let goal = WorldPos { x_mm, y_mm, z_mm };
        travel_to(&mut client, seq, goal);
        sim::set_player_destination(&mut server, p.char_id, x_mm, z_mm);
        for _ in 0..70 {
            for _ in 0..6 {
                let before = client.state().hero.local.pos;
                client.frame(1. / 60.);
                let s = client.state();
                assert!(s.hero.local.pos.distance(before) < 0.12);
                assert!(s.camera.target.distance(focus(s.hero.local.pos)) < 0.8);
            }
            tick += 1;
            sim::step_free_world(&mut server, 100);
            let peers = sim::snapshot_free_world(&mut server);
            assert!(
                client
                    .state()
                    .hero
                    .local
                    .pos
                    .distance(position(peers[0].pos))
                    < 0.18
            );
            snapshot_tick(&mut client, peers, seq, tick);
        }
        assert!(client.state().hero.local.pos.distance(position(goal)) < 0.002);
    }
}
