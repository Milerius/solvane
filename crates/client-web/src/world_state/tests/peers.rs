use super::*;
#[test]
fn satchel_and_emote_audio_follow_new_server_receipts_only() {
    let (mut client, p) = joined();
    let update = |count, emotes| Reply::Snapshot {
        total_online: 1,
        server_tick_us: 400,
        mobs: vec![],
        players: vec![p.clone()],
        skiff: (&sim::SkiffState::default()).into(),
        tick: 2,
        last_seq: 2,
        satchel: [0, count, 0],
        harvest_ready_mask: 0xfef,
        emotes,
    };
    client.receive(update(1, vec![]), 0);
    assert_eq!(client.state_mut().ui.cue.take(), Some(Cue::Harvest));
    let phrase = sim::ActiveEmote {
        char_id: p.char_id,
        emote: sim::EmoteKind::Bow,
        started_tick: 1,
    };
    client.receive(update(1, vec![phrase]), 0);
    assert_eq!(client.state_mut().ui.cue.take(), Some(Cue::Emote));
    client.receive(update(1, vec![phrase]), 0);
    assert_eq!(client.state().ui.cue, None);
    client.receive(update(1, vec![]), 0);
    assert_eq!(client.state().peers.emotes, []);
    assert_eq!(client.state().ui.cue, None);
}

#[test]
fn walk_and_run_reach_distinct_strides_locally_and_on_peers() {
    let (mut client, mut peer) = joined();
    peer.char_id = CharId(9);
    peer.moving = true;
    snapshot(&mut client, vec![peer.clone()], 1);
    client.predict(
        2,
        Intent::Steer {
            dir_x: 100,
            dir_z: 0,
        },
    );
    for (run, step) in [(false, 260), (true, 440), (false, 260)] {
        client.predict(3, Intent::SetRunMode(run));
        for _ in 0..3 {
            peer.pos.x_mm += step;
            snapshot(&mut client, vec![peer.clone()], 3);
            client.frame(0.1);
        }
        for h in client.state().heroes() {
            assert!(h.stride > 0.5);
            assert_eq!(h.stride > 0.65, run);
        }
    }
}

#[test]
fn wave_uses_server_start_tick_without_restarting_on_each_snapshot() {
    let (mut client, local) = joined();
    let mut other = local.clone();
    other.char_id = CharId(8);
    let wave = |char_id, started_tick| sim::ActiveEmote {
        char_id,
        started_tick,
        emote: sim::EmoteKind::Wave,
    };
    let update = |tick, emotes| Reply::Snapshot {
        total_online: 2,
        server_tick_us: 400,
        mobs: vec![],
        players: vec![local.clone(), other.clone()],
        skiff: (&sim::SkiffState::default()).into(),
        tick,
        last_seq: 2,
        satchel: [0; 3],
        harvest_ready_mask: 0xfff,
        emotes,
    };
    let waves = vec![wave(local.char_id, 9), wave(other.char_id, 5)];
    client.receive(update(10, waves.clone()), 0);
    client.frame(0.07);
    client.receive(update(11, waves), 0);
    let s = client.state();
    assert_eq!(s.hero.local.wave, Some((9, 0.07)));
    assert!(
        s.peers.remotes[0]
            .wave
            .is_some_and(|(tick, age)| tick == 5 && (age - 0.47).abs() < 1e-6)
    );
    client.receive(update(31, vec![wave(local.char_id, 30)]), 0);
    assert_eq!(client.state().hero.local.wave, Some((30, 0.)));
    assert!(client.state().peers.remotes[0].wave.is_none());
}

#[test]
fn challenge_requires_a_free_patrol_in_spherical_reach_on_foot() {
    let (mut client, peer) = joined();
    let mut s = client.state_mut();
    let mut mob = sim::CombatRoom::default().mobs()[0];
    mob.pos = peer.pos;
    mob.pos.x_mm += 3500;
    s.combat.mobs.push(mob);
    assert_eq!(s.view().challenge(), Some(0));
    s.net.authoritative.x_mm -= 1;
    assert_eq!(s.view().challenge(), None);
    s.net.authoritative = peer.pos;
    s.combat.mobs[0].pos.y_mm += 1;
    assert_eq!(s.view().challenge(), None);
    s.combat.mobs[0] = mob;
    s.combat.mobs[0].alive = false;
    assert_eq!(s.view().challenge(), None);
    s.combat.mobs[0] = mob;
    s.combat.mobs[0].in_combat = true;
    assert_eq!(s.view().challenge(), None);
    s.combat.mobs[0] = mob;
    s.hero.local.aboard = true;
    assert_eq!(s.view().challenge(), None);
    s.hero.local.aboard = false;
    s.zone.space = crate::zone_view::SHRINE;
    assert_eq!(s.view().challenge(), None);
}

#[test]
fn guides_interpolate_twelve_frames_per_tick_and_talk_follows_the_bellkeeper() {
    let (mut client, peer) = joined();
    let mut s = client.state_mut();
    s.hero.local.pos = position(sim::SHRINE_ENTRANCE_POS);
    s.zone.poi = s.view().nearby();
    assert_eq!(s.view().interaction(), Some(Poi::ShrineDoor));
    for tick in [40, 41] {
        snapshot_tick(&mut client, vec![peer.clone()], tick, tick);
    }
    for frame in 1_u8..=12 {
        client.frame(1. / 120.);
        let s = client.state();
        for (id, pos, yaw, walking) in s.sites().take(sim::NPC_COUNT) {
            let (a, _, _) = sim::npc_pose(id, 40);
            let (b, heading, _) = sim::npc_pose(id, 41);
            let expected = position(a).lerp(position(b), f32::from(frame) / 12.);
            assert!(walking && pos.abs_diff_eq(expected, 1e-5));
            assert!((yaw - radians(heading)).abs() < 1e-5);
        }
    }
    snapshot_tick(&mut client, vec![peer], 110, 110);
    let mut s = client.state_mut();
    s.hero.local.pos = position(sim::npc_pose(0, 110).0);
    s.zone.poi = s.view().nearby();
    assert!(!s.peers.guides[0].walking);
    assert_eq!(s.view().interaction(), Some(Poi::Site(0)));
    s.hero.local.pos = position(sim::SHRINE_ENTRANCE_POS);
    s.zone.poi = s.view().nearby();
    assert_eq!(s.view().interaction(), Some(Poi::ShrineDoor));
}

#[test]
fn a_full_swarm_keeps_offscreen_peers_out_of_rendering_and_in_sync() {
    use sim::FreeWorld;
    let (mut client, local) = joined();
    let mut server = sim::spawn_valdoria_world();
    server.set_bot_count(60);
    let mut peers = sim::snapshot_free_world(&mut server);
    peers.push(local);
    snapshot(&mut client, peers, 1);
    let s = client.state();
    let view = crate::camera::Frustum::new(s.camera.view_proj(16. / 9.));
    let visible = s.visible_heroes(&view).count();
    assert_eq!((s.net.total_online, s.net.server_tick_us), (61, 400));
    assert_eq!(s.heroes().count(), 61);
    assert!((2..61).contains(&visible));
    for h in s.visible_heroes(&view) {
        assert!(view.actor(h.pos));
    }
    client.disconnect();
    let s = client.state();
    assert_eq!(
        (s.net.total_online, s.net.server_tick_us, s.net.downlink_bps),
        (0, 0, 0)
    );
}

#[test]
fn ten_residents_follow_the_authoritative_tick_even_when_the_player_is_idle() {
    use crate::zone_view::ISLE;
    let (mut client, mut peer) = joined();
    peer.space = ISLE;
    peer.pos = sim::dawnbreak_map::SPAWN_POS;
    snapshot_tick(&mut client, vec![peer.clone()], 1, 40);
    snapshot_tick(&mut client, vec![peer], 2, 41);
    let at = |tick| sim::npc_routine_poses(ISLE, tick);
    for f in [0.5, 1.] {
        client.frame(0.05);
        let s = client.state();
        assert_eq!(s.residents().count(), 10);
        assert!(s.residents().any(|(_, _, _, walking)| walking));
        for ((id, p, _, walking), (from, to)) in s.residents().zip(at(40).zip(at(41))) {
            assert_eq!((id, walking), (to.id, to.walking));
            assert!(p.abs_diff_eq(position(from.pos).lerp(position(to.pos), f), 1e-5));
        }
    }
}

#[test]
fn all_seven_stations_use_grounded_reach_and_wait_for_a_server_receipt() {
    let (mut client, mut peer) = joined();
    peer.space = crate::zone_view::ISLE;
    for (id, stand) in (0_u8..).zip(sim::dawnbreak_map::WORKSHOPS) {
        let seq = 2 * u64::from(id) + 2;
        peer.pos = stand.pos;
        snapshot_tick(&mut client, vec![peer.clone()], seq - 1, seq - 1);
        {
            let mut s = client.state_mut();
            s.hero.local.pos = position(stand.pos);
            s.zone.poi = s.view().nearby();
            assert_eq!(s.view().interaction(), Some(Poi::Workshop(id)));
        }
        client.predict(seq, Intent::UseWorkshop(id));
        assert_eq!(client.state().ui.workshop, None);
        snapshot_tick(&mut client, vec![peer.clone()], seq, seq);
        assert_eq!(client.state_mut().ui.workshop.take(), Some(id));
    }
}

#[test]
fn walking_gait_survives_a_saturated_snapshot_window() {
    let mut g = actors::InterpolatedPose::default();
    let mut gait = actors::GaitState::default();
    // At the last moving tick, the next known pose is already at rest.
    let at = |tick| {
        sim::npc_routine_poses(crate::zone_view::ISLE, tick)
            .next()
            .unwrap()
    };
    let arrival = (1..=240)
        .find(|&t| at(t).walking && !at(t + 1).walking)
        .unwrap();
    for tick in arrival - 4..=arrival {
        let p = at(tick);
        g.target(
            &mut gait,
            p.pos,
            at(tick + 1).pos,
            p.yaw_mrad,
            p.walking,
            tick == arrival - 4,
        );
        g.advance(&mut gait, 0.1);
    }
    assert_eq!(g.pos, g.goal);
    let mut long_frame = g;
    let mut long_gait = gait;
    long_frame.advance(&mut long_gait, 0.16);
    let before = gait.phase;
    let mut last = before;
    for _ in 0..8 {
        g.advance(&mut gait, 0.02);
        let step = (gait.phase - last).rem_euclid(TAU);
        assert!(gait.walking && gait.stride > 0.85, "weight {}", gait.stride);
        assert!((0.05..0.17).contains(&step), "phase step {step}");
        last = gait.phase;
    }
    println!(
        "160 ms saturated: weight {:.4}, phase +{:.4} rad",
        gait.stride,
        (last - before).rem_euclid(TAU)
    );
    assert!((long_gait.phase - last).abs() < 1e-5 && long_gait.stride > 0.85);
    assert!(((last - before).rem_euclid(TAU) - 0.95 * 0.15 * PI / 0.55).abs() < 1e-5);
    g.advance(&mut gait, 0.1);
    assert_eq!(gait.phase, last);
    let stop = at(arrival).pos;
    g.target(&mut gait, stop, stop, 0, false, false);
    g.advance(&mut gait, 0.1);
    assert!(gait.stride < 0.4);
}

#[test]
fn duplicate_snapshot_and_pong_do_not_rewind_or_restart_a_stride() {
    let (mut client, p) = joined();
    for tick in [40, 41] {
        snapshot_tick(&mut client, vec![p.clone()], tick, tick);
    }
    client.frame(0.05);
    let at = |t| position(sim::npc_pose(0, t).0);
    let pose = |client: &mut ClientWorld| {
        let mut query = client
            .world
            .query::<(&actors::ResidentNpc, &actors::InterpolatedPose)>();
        *query
            .iter(&client.world)
            .find(|(n, _)| n.kind == actors::NpcKind::Guide && n.id == 0)
            .unwrap()
            .1
    };
    for reply in [false, true] {
        if reply {
            snapshot_tick(&mut client, vec![p.clone()], 41, 41);
        } else {
            client.receive(Reply::Pong { client_ms: 0 }, 1);
        }
        let guide = pose(&mut client);
        assert_eq!((guide.from, guide.goal), (at(40), at(41)));
    }
    client.frame(0.05);
    assert_eq!(client.state().peers.guides[0].pos, at(41));
    snapshot_tick(&mut client, vec![p], 44, 44);
    let g = pose(&mut client);
    assert_eq!((g.pos, g.goal), (at(41), at(44)));
}

#[test]
fn every_patrol_can_be_picked_and_reached_from_its_map_marker() {
    let (mut client, mut peer) = joined();
    peer.space = crate::zone_view::ISLE;
    peer.pos = sim::dawnbreak_map::SPAWN_POS;
    for tick in 1..=240 {
        snapshot_tick(&mut client, vec![peer.clone()], tick, tick);
        client.frame(0.1);
        let mut s = client.state_mut();
        for (id, stand) in (0..).zip(sim::dawnbreak_map::NPCS) {
            let g = s.peers.residents[usize::from(id)];
            let poi = Poi::Site(island::resident_site(id));
            s.hero.local.pos = position(stand.pos);
            let site = s.view().island_sites().nth(usize::from(id));
            assert_eq!(site, Some((poi, g.pos, true, stand.pos)));
            s.hero.local.pos = g.pos;
            assert_eq!(s.view().interaction(), Some(poi));
        }
    }
}

#[test]
fn late_pose_confirms_the_next_leg_without_replaying_it() {
    let (mut client, mut peer) = joined();
    peer.space = crate::zone_view::ISLE;
    peer.pos = sim::dawnbreak_map::SPAWN_POS;
    for tick in [29, 30] {
        snapshot_tick(&mut client, vec![peer.clone()], tick, tick);
    }
    let at = |tick| position(sim::npc_routine_poses(peer.space, tick).next().unwrap().pos);
    let mut last = client.state().peers.residents[0];
    for frame in 1_u8..=10 {
        if frame == 10 {
            snapshot_tick(&mut client, vec![peer.clone()], 31, 31);
        }
        client.frame(0.02);
        let g = client.state().peers.residents[0];
        let f = f32::from(frame) * 0.2;
        let expected = if frame <= 5 {
            at(29).lerp(at(30), f)
        } else {
            at(30).lerp(at(31), f - 1.)
        };
        assert!(g.pos.abs_diff_eq(expected, 1e-5));
        assert!(g.walking && g.weight > 0.85);
        let phase = (g.phase - last.phase).rem_euclid(TAU);
        assert!((0.11..0.13).contains(&phase));
        last = g;
    }
}

#[test]
fn station_lesson_samples_do_not_gate_recipes_but_server_reach_does() {
    let (mut client, _) = joined();
    for (seq, reason, receipt) in [
        (2, "harvest_too_far", None),
        (3, "item_not_owned", Some(0)),
        (4, "combat_busy", None),
    ] {
        client.predict(seq, Intent::UseWorkshop(0));
        client.receive(
            Reply::Rejected {
                seq,
                reason: reason.into(),
            },
            0,
        );
        assert_eq!(client.state_mut().ui.workshop.take(), receipt);
        assert_eq!(client.state().net.workshop, None);
    }
}

#[test]
fn rides_follow_snapshots_for_the_local_hero_and_every_peer() {
    use kernel::mount::{Mount, Ride};
    let ride = |mount, mounted| Ride {
        mount: Some(mount),
        mounted,
    };
    for (mine, theirs, speed) in [
        (
            ride(Mount::SunStrider, true),
            ride(Mount::SkyDrake, true),
            6.16,
        ),
        (
            ride(Mount::SkyDrake, true),
            ride(Mount::ReefSkimmer, false),
            6.82,
        ),
        (ride(Mount::SkyDrake, false), Ride::default(), 4.4),
    ] {
        let (mut client, mut local) = joined();
        let mut other = local.clone();
        other.char_id = CharId(9);
        local.ride = mine;
        other.ride = theirs;
        snapshot(&mut client, vec![local, other.clone()], 1);
        client.frame(0.1);
        assert_eq!(client.state().hero.local.ride, mine);
        let state = client.state();
        let peer = state.heroes().find(|h| h.id == other.char_id);
        assert_eq!(peer.map(|h| h.ride), Some(theirs));
        // Prediction moves at the replicated speed. It never picks its own.
        client.predict(
            2,
            Intent::Steer {
                dir_x: 100,
                dir_z: 0,
            },
        );
        client.frame(0.1);
        let start = client.state().hero.local.pos;
        client.frame(0.1);
        let moved = client.state().hero.local.pos.distance(start) / 0.1;
        assert!((moved - speed).abs() < speed * 0.1, "{moved} vs {speed}");
    }
}
