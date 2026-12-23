//! Real patrols through the real display clock.
use super::*;
use crate::world_state::{PatrolPose, followers};
use crate::zone_view::MAINLAND;
use sim::CombatRoom;

const FRAME: f32 = 1. / 60.;

fn show(client: &mut ClientWorld, mobs: Vec<proto::MobSnapshot>, tick: u64, peer: &Peer) {
    client.receive(
        Reply::Snapshot {
            total_online: 1,
            server_tick_us: 400,
            mobs,
            satchel: [0; 3],
            harvest_ready_mask: 4095,
            emotes: vec![],
            players: vec![peer.clone()],
            last_seq: tick,
            tick,
            skiff: (&sim::SkiffState::default()).into(),
        },
        0,
    );
}

fn room(client: &mut ClientWorld, clock: &mut World, tick: u64, peer: &Peer) {
    sim::step_free_world(clock, 100);
    let mobs = clock
        .resource::<CombatRoom>()
        .mobs_for(peer.char_id, MAINLAND);
    show(client, mobs, tick, peer);
}

#[derive(Default)]
struct Seen {
    walked: bool,
    fed: bool,
    looked: bool,
    // Seconds of striding without displacement.
    spot: f32,
}

fn watch(seen: &mut Seen, before: Vec3, p: &PatrolPose, what: &str) {
    let step = (p.pos - before).with_y(0.).length();
    assert!(
        before == Vec3::ZERO || step < 0.06,
        "{what} jumped {step} m"
    );
    seen.walked |= p.trot() > 0.8;
    seen.fed |= p.feeding() > 0.5;
    seen.looked |= p.look.abs() > 0.3;
    seen.spot = if p.trot() > 0.3 && step < 0.0005 {
        seen.spot + FRAME
    } else {
        0.
    };
    assert!(seen.spot < 0.2, "{what} walks on the spot");
}

#[test]
fn packs_stroll_eat_look_and_stay_together_for_a_minute() {
    let (mut client, mut peer) = joined();
    let packs = CombatRoom::default().mobs();
    // Out of sight of every pack. A noticed leader stops eating.
    let (x_mm, z_mm) = (0..sim::GRID_DEPTH)
        .flat_map(|z| (0..sim::GRID_WIDTH).map(move |x| Map::cell_center_mm(MAINLAND, x, z)))
        .find(|&(x, z)| {
            Map::surface_at_mm(MAINLAND, x, z).is_walkable()
                && packs
                    .iter()
                    .all(|m| m.pos.x_mm.abs_diff(x).max(m.pos.z_mm.abs_diff(z)) > 8000)
        })
        .unwrap();
    (peer.pos.x_mm, peer.pos.z_mm) = (x_mm, z_mm);
    peer.pos.y_mm = Map::sample_height_mm(MAINLAND, x_mm, z_mm);
    let mut clock = sim::spawn_valdoria_world();
    let mut leads: Vec<Seen> = packs.iter().map(|_| Seen::default()).collect();
    let mut herd: Vec<[Seen; 2]> = packs.iter().map(|_| Default::default()).collect();
    let mut reach = vec![[f32::INFINITY, 0_f32]; packs.len()];
    for tick in 1..=600 {
        let before = {
            let t = &client.state().combat.tactics;
            (t.patrols, t.followers)
        };
        room(&mut client, &mut clock, tick, &peer);
        let mut last = before;
        for _ in 0..6 {
            client.frame(FRAME.into());
            let state = client.state();
            let t = &state.combat.tactics;
            for (i, m) in state.combat.mobs.iter().enumerate() {
                let lead = &t.patrols[i];
                watch(&mut leads[i], last.0[i].pos, lead, "leader");
                for (slot, _) in followers(m) {
                    let p = &t.followers[i][slot];
                    watch(&mut herd[i][slot], last.1[i][slot].pos, p, "follower");
                    let gap = p.pos.distance(lead.pos);
                    reach[i] = [reach[i][0].min(gap), reach[i][1].max(gap)];
                    let (x, z) = (
                        crate::camera::millimeters(p.pos.x),
                        crate::camera::millimeters(p.pos.z),
                    );
                    assert!(
                        Map::surface_at_mm(MAINLAND, x, z).is_walkable(),
                        "pack {i}/{slot} left the ground at ({x}, {z})"
                    );
                }
            }
            last = (t.patrols, t.followers);
        }
    }
    println!("distance to the leader: {reach:.2?}");
    // Never inside the leader, and well short of the 4 m that would snap.
    for &[low, high] in &reach {
        assert!(low > 0.6 && high < 3., "{reach:?}");
    }
    for (i, (lead, pack)) in leads.iter().zip(&herd).enumerate() {
        let done = [lead.walked, lead.fed, lead.looked];
        assert_eq!(done, [true; 3], "pack {i}");
        assert!(pack[0].walked && pack[0].fed, "follower of pack {i}");
    }
}

#[test]
fn a_leader_faces_a_close_hero_unless_it_fights() {
    for in_combat in [false, true] {
        let (mut client, mut peer) = joined();
        let mut clock = sim::spawn_valdoria_world();
        room(&mut client, &mut clock, 1, &peer);
        let mut mob = client.state().combat.mobs[0];
        mob.in_combat = in_combat;
        peer.pos = mob.pos;
        peer.pos.x_mm -= 2500;
        for tick in 2..30 {
            show(&mut client, vec![mob], tick, &peer);
            for _ in 0..6 {
                client.frame(FRAME.into());
            }
        }
        let p = client.state().combat.tactics.patrols[0];
        let toward = position(peer.pos) - p.pos;
        let facing = Vec3::new(p.yaw.sin(), 0., p.yaw.cos()).dot(toward.normalize());
        assert_eq!(facing > 0.95, !in_combat, "{facing}");
        assert!(
            p.feeding() < 0.01,
            "a noticed or fighting leader stops eating"
        );
    }
}

#[test]
fn reduced_motion_keeps_animals_calm_at_their_stops() {
    let (mut client, peer) = joined();
    client.world.resource_mut::<HudState>().reduced_motion = true;
    let mut clock = sim::spawn_valdoria_world();
    for tick in 1..=240 {
        room(&mut client, &mut clock, tick, &peer);
        for _ in 0..6 {
            client.frame(FRAME.into());
        }
        let t = &client.state().combat.tactics;
        for (lead, pack) in t.patrols[..6].iter().zip(&t.followers) {
            assert!(lead.feeding() < 0.001 && pack[0].feeding() < 0.001);
            assert!(pack[0].look.abs() < 0.001);
        }
    }
}
