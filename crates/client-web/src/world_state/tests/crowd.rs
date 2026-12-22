//! Two minutes of the full swarm through the real client playback, including
//! the gaps that the reliable lane leaves while a changed view is in flight.
use super::*;
use sim::FreeWorld;

const FRAME: f32 = 1. / 60.;

struct Watch {
    pos: Vec3,
    // Seconds spent striding without covering ground.
    spot: f32,
}

#[derive(Default)]
struct Report {
    longest_spot: f32,
    largest_jump: f32,
    largest_lag: f32,
}

// Snapshots land early or late by up to three display frames. Every 13th
// tick is missing, and one in 29 carries the previous pose of every third bot.
fn replay(ticks: u32, lossy: bool) -> Report {
    let (mut client, local) = joined();
    let mut server = sim::spawn_valdoria_world();
    server.set_bot_count(sim::MAX_BOTS);
    let mut held = sim::snapshot_free_world(&mut server);
    let mut seen = std::collections::BTreeMap::<u64, Watch>::new();
    let mut out = Report::default();
    for tick in 1..=ticks {
        sim::step_free_world(&mut server, 100);
        let mut now = sim::snapshot_free_world(&mut server);
        if lossy && tick % 29 < 2 {
            for (fresh, old) in now.iter_mut().zip(&held).step_by(3) {
                fresh.clone_from(old);
            }
        }
        held.clone_from(&now);
        let goals: Vec<_> = now.iter().map(|p| (p.char_id.0, position(p.pos))).collect();
        now.push(local.clone());
        if !lossy || !tick.is_multiple_of(13) {
            snapshot_tick(&mut client, now, u64::from(tick), u64::from(tick));
        }
        let frames = if lossy {
            [3, 9, 6, 8, 4][tick as usize % 5]
        } else {
            6
        };
        for _ in 0..frames {
            client.frame(FRAME.into());
            for peer in &client.state().peers.remotes {
                let row = seen.entry(peer.id.0).or_insert(Watch {
                    pos: peer.pos,
                    spot: 0.,
                });
                let step = (peer.pos - row.pos).with_y(0.).length();
                row.pos = peer.pos;
                row.spot = if peer.stride > 0.1 && step < 0.001 {
                    row.spot + FRAME
                } else {
                    0.
                };
                out.largest_jump = out.largest_jump.max(step);
                out.longest_spot = out.longest_spot.max(row.spot);
            }
        }
        for (id, goal) in goals {
            if let Some(row) = seen.get(&id) {
                out.largest_lag = out.largest_lag.max(row.pos.distance(goal));
            }
        }
    }
    out
}

#[test]
fn sixty_bots_never_walk_on_the_spot_or_jump_for_two_minutes() {
    for lossy in [false, true] {
        let r = replay(1200, lossy);
        println!(
            "lossy {lossy}: spot {:.3} s, step {:.3} m, lag {:.3} m",
            r.longest_spot, r.largest_jump, r.largest_lag
        );
        // 150 ms of held pose plus the time the stride takes to settle.
        assert!(r.longest_spot < 0.3, "{} s on the spot", r.longest_spot);
        // Running covers 7 cm per display frame.
        assert!(r.largest_jump < 0.25, "{} m in a frame", r.largest_jump);
        assert!(r.largest_lag < 3., "{} m behind", r.largest_lag);
    }
}

#[test]
fn a_clean_stream_replays_a_constant_walk_at_ground_speed() {
    let (mut client, mut peer) = joined();
    peer.char_id = CharId(9);
    peer.moving = true;
    snapshot(&mut client, vec![peer.clone()], 1);
    let mut last = position(peer.pos).x;
    for tick in 2..40 {
        peer.pos.x_mm += 260;
        snapshot_tick(&mut client, vec![peer.clone()], tick, tick);
        for _ in 0..6 {
            client.frame(FRAME.into());
            let x = client.state().peers.remotes[0].pos.x;
            if tick > 12 {
                assert!((x - last - 2.6 * FRAME).abs() < 0.0005, "{}", x - last);
            }
            last = x;
        }
    }
    // The room stops talking about this peer without ever ending the walk.
    let mut stride = [0.; 2];
    for frame in 0..48 {
        client.frame(FRAME.into());
        stride[usize::from(frame >= 12)] = client.state().peers.remotes[0].stride;
    }
    assert!(stride[0] > 0.5, "a short gap keeps the pose");
    assert!(stride[1] < 0.001, "then the feet come to rest");
}

#[test]
fn long_gaps_catch_up_quickly_and_only_a_real_teleport_snaps() {
    for (gap, snaps) in [
        (2_640, false),
        (8_000, false),
        (11_900, false),
        (12_100, true),
    ] {
        let (mut client, mut peer) = joined();
        peer.char_id = CharId(9);
        peer.moving = true;
        snapshot_tick(&mut client, vec![peer.clone()], 1, 1);
        let from = position(peer.pos);
        peer.pos.x_mm += gap;
        let goal = position(peer.pos);
        snapshot_tick(&mut client, vec![peer.clone()], 7, 7);
        client.frame(FRAME.into());
        let at = client.state().peers.remotes[0].pos;
        assert_eq!(at == goal, snaps, "{gap}");
        assert!(snaps || at.distance(from) < 1.5);
        for _ in 0..21 {
            client.frame(FRAME.into());
        }
        assert_eq!(client.state().peers.remotes[0].pos, goal);
    }
}
