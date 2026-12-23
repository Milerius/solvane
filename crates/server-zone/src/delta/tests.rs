mod scalar;
use super::*;
use crate::aoi::{
    Allies, Grid, Visibility,
    tests::{PLAZA, peer},
};
use kernel::{CharId, SkiffPhase};

type BindingsAndContent = (
    (u64, [u8; 32]),
    std::collections::BTreeMap<u8, WorldPeerState>,
    Vec<(u8, MobSnapshot)>,
);

fn snapshot(tick: u32, players: Vec<WorldPeerState>, mobs: Vec<MobSnapshot>) -> Reply {
    Reply::Snapshot {
        tick: u64::from(tick),
        players,
        mobs,
        last_seq: u64::from(tick),
        total_online: 200,
        server_tick_us: 124,
        satchel: [3, 10, 6],
        harvest_ready_mask: u64::MAX,
        emotes: vec![],
        skiff: proto::SkiffSnapshot {
            pos: WorldPos {
                x_mm: 14300,
                y_mm: 600,
                z_mm: -326,
            },
            yaw_mrad: 5500,
            phase: SkiffPhase::SailingToAethelwood,
            dock_remaining_ms: 0,
        },
    }
}

// Independent receiver: exact header, canonical length, unique live slots and checked sums.
fn take<const N: usize>(data: &mut &[u8]) -> Option<[u8; N]> {
    let (head, rest) = data.split_first_chunk()?;
    *data = rest;
    Some(*head)
}
fn decode(mut data: &[u8], base: &Sent, view: u32) -> Option<Sent> {
    let header = take::<20>(&mut data)?;
    let word = |p: usize| u32::from_le_bytes(header[p..p + 4].try_into().unwrap());
    let tick = word(8);
    if header[0] != MOTION
        || header[1] != 0
        || header[3] != 0
        || usize::from(header[2]) > SLOTS
        || word(4) != view
        || !newer(tick, base.tick)
        || word(12) != base.tick
    {
        return None;
    }
    let mut poses = base.poses;
    let mut seen = [false; SLOTS];
    for _ in 0..header[2] {
        let [slot, mask] = take(&mut data)?;
        let i = usize::from(slot);
        let pose = poses.get_mut(i)?.as_mut()?;
        if std::mem::replace(&mut seen[i], true) || !(1..32).contains(&mask) {
            return None;
        }
        for (k, axis) in pose.xyz.iter_mut().enumerate() {
            if mask & (1 << k) != 0 {
                let delta = i16::from_le_bytes(take(&mut data)?);
                *axis = axis.checked_add(i32::from(delta))?;
            }
        }
        if mask & 8 != 0 {
            pose.yaw = *data.split_off_first()?;
        }
        if mask & 16 != 0 {
            pose.gait = *data.split_off_first()?;
        }
    }
    data.is_empty().then_some(Sent { tick, poses })
}

#[test]
fn ack_loss_reordering_wrap_large_warps_and_untrusted_data() -> Result<()> {
    let mut c = Codec::default();
    let mut p = peer(1, -100, 100);
    let frame = |t, p: &WorldPeerState| snapshot(t, vec![p.clone(), peer(2, 100, 100)], vec![]);
    let start = u32::MAX - 1;
    let first = c.publish(&frame(start, &p), 0)?;
    assert_eq!(first.reliable[0][0], BASELINE);
    assert!(!c.acknowledge(2, start) && !c.acknowledge(1, 42));
    assert!(c.acknowledge(1, start) && c.installed(1));
    p.pos.x_mm += 20;
    let lost = c.publish(&frame(u32::MAX, &p), 11)?;
    assert!(lost.datagram.is_some());
    p.pos.x_mm += 50;
    p.yaw_mrad = -1111;
    p.moving = false;
    let bytes = c.publish(&frame(0, &p), 17)?.datagram.ok_or("no delta")?;
    let base = c.sent.front().ok_or("lost base")?;
    assert_eq!(
        decode(&bytes, base, 1).ok_or("decode")?.poses[0],
        Some(Pose::hero(&p))
    );
    for len in 0..bytes.len() {
        assert!(decode(&bytes[..len], base, 1).is_none());
    }
    for (i, v) in [
        (0, 0),
        (1, 8),
        (2, 73),
        (3, 1),
        (4, 7),
        (12, 0),
        (20, 72),
        (20, 5),
        (21, 0),
        (21, 32),
    ] {
        let mut bad = bytes.clone();
        bad[i] = v;
        assert!(decode(&bad, base, 1).is_none());
    }
    let mut bad = bytes.clone();
    bad.extend(&bytes[20..]);
    assert!(decode(&bad, base, 1).is_none());
    bad[2] = 2;
    assert!(decode(&bad, base, 1).is_none());
    assert!(c.acknowledge(1, 0) && !c.acknowledge(1, u32::MAX));
    let warp = snapshot(1, vec![p, peer(2, 40_000, 100)], vec![]);
    assert_eq!(c.publish(&warp, 0)?.reliable[0][0], BASELINE);
    assert!(!c.acknowledge(1, 0));
    assert!(
        c.publish(&snapshot(2, vec![peer(1, 1, 1)], vec![]), 0)?
            .datagram
            .is_none()
    );
    assert_eq!(
        c.publish(&snapshot(6, vec![peer(1, 1, 1)], vec![]), 0)?
            .reliable[0][0],
        BASELINE
    );
    assert!(
        c.publish(&snapshot(11, vec![peer(1, 1, 1)], vec![]), 0)
            .is_err()
    );
    Ok(())
}

#[test]
fn slot_stability_removal_replacement_and_reliable_rebase() -> Result<()> {
    let mut c = Codec::default();
    let first = vec![peer(1, 0, 0), peer(2, 10, 0), peer(3, 20, 0)];
    c.publish(&snapshot(1, first.clone(), vec![]), 0)?;
    assert!(c.acknowledge(1, 1));
    let mut second = first;
    second.swap(1, 2);
    let steady = c.publish(&snapshot(2, second.clone(), vec![]), 0)?;
    assert_eq!(steady.datagram.ok_or("motion")?.len(), 20);
    assert!(c.acknowledge(1, 2));
    second[2] = peer(4, 30, 30);
    let patch = c.publish(&snapshot(3, second.clone(), vec![]), 0)?;
    assert_eq!(patch.reliable[0][0], PATCH);
    assert!(patch.datagram.is_none() && !c.acknowledge(1, 3));
    assert!(c.acknowledge(2, 3));
    let slots = c.bindings.baseline(c.content)?;
    let (_, heroes, _): BindingsAndContent =
        postcard::from_bytes(&slots).map_err(|_| "invalid bindings")?;
    assert_eq!(heroes[&1].char_id, CharId(4));
    assert_eq!(heroes[&2].char_id, CharId(3));
    c.content(2, [1; 32]);
    assert_eq!(
        c.publish(&snapshot(4, second, vec![]), 0)?.reliable[0][0],
        BASELINE
    );
    Ok(())
}

#[test]
fn new_regalia_or_a_mount_alone_is_told_reliably_and_only_once() -> Result<()> {
    let mut c = Codec::default();
    let mut players = vec![peer(1, 0, 0), peer(2, 10, 0)];
    c.publish(&snapshot(1, players.clone(), vec![]), 0)?;
    assert!(c.acknowledge(1, 1));
    let dress: [fn(&mut WorldPeerState); 3] = [
        |p| p.regalia.ornament = 1,
        |p| p.regalia.title = 1,
        |p| p.ride.mount = Some(kernel::mount::Mount::SunStrider),
    ];
    for (tick, change) in (2..).step_by(2).zip(dress) {
        change(&mut players[1]);
        let told = c.publish(&snapshot(tick, players.clone(), vec![]), 0)?;
        assert_eq!(told.reliable[0][0], PATCH);
        assert!(c.acknowledge(tick / 2 + 1, tick));
        let steady = c.publish(&snapshot(tick + 1, players.clone(), vec![]), 0)?;
        assert!(steady.datagram.is_some());
        assert!(
            steady
                .reliable
                .iter()
                .all(|f| ![PATCH, BASELINE].contains(&f[0]))
        );
        assert!(c.acknowledge(tick / 2 + 1, tick + 1));
    }
    let slots = c.bindings.baseline(c.content)?;
    let (_, heroes, _): BindingsAndContent =
        postcard::from_bytes(&slots).map_err(|_| "invalid bindings")?;
    assert_eq!(heroes[&1], players[1]);
    Ok(())
}

#[test]
fn every_exported_pack_gets_a_slot_and_one_more_is_refused() {
    let mut mobs = vec![sim_core::CombatRoom::default().mobs()[0]; sim_core::PACK_SLOTS + 1];
    for (id, m) in (0..).zip(&mut mobs) {
        m.id = id;
    }
    let full = mobs[..sim_core::PACK_SLOTS].to_vec();
    let publish = |mobs| Codec::default().publish(&snapshot(1, vec![peer(1, 0, 0)], mobs), 0);
    assert!(publish(full).is_ok());
    assert!(publish(mobs).is_err());
}

#[test]
fn maximum_frame_and_checked_decode_boundaries() {
    let mut base = Sent {
        tick: 1,
        poses: [Some(Pose {
            xyz: [0; 3],
            yaw: 0,
            gait: 1,
        }); SLOTS],
    };
    let next = Sent {
        tick: 2,
        poses: [Some(Pose {
            xyz: [1, -32768, 32767],
            yaw: 255,
            gait: 0,
        }); SLOTS],
    };
    let bytes = next.changes(&base, 1, 77).unwrap();
    assert_eq!(bytes.len(), MAX_BYTES);
    assert_eq!(decode(&bytes, &base, 1).unwrap().poses, next.poses);
    base.poses[0].as_mut().unwrap().xyz[0] = i32::MAX;
    assert!(decode(&bytes, &base, 1).is_none());
    let large = chunks(BASELINE, 7, 9, 1, &[42; 16 * 1024]).unwrap();
    assert!(large.iter().all(|f| f.len() <= 4096));
    assert_eq!(large.iter().map(|b| b.len() - 16).sum::<usize>(), 16 * 1024);
    assert!(chunks(BASELINE, 1, 1, 1, &vec![0; 16 * 1024 + 1]).is_err());
}

#[test]
fn valdoria_plaza_200_clients_10hz_under_15kbps() -> Result<()> {
    // All actors move in formation. Every quantized field changes, including a full mainland roster.
    let mut peers: Vec<_> = (0..200)
        .map(|i| {
            peer(
                u64::try_from(i + 1).unwrap(),
                (i % 20) * 300 - 3000,
                (i / 20) * 300 - 1500,
            )
        })
        .collect();
    let mut clients: Vec<_> = (0..200)
        .map(|_| (Visibility::default(), Codec::default()))
        .collect();
    let mut mobs = vec![sim_core::CombatRoom::default().mobs()[0]; sim_core::PACK_SLOTS];
    let mut bytes = [0_usize; 200];
    let mut initial = 0;
    for tick in 0..=10_u32 {
        let mut grid = Grid::default();
        for p in &mut peers {
            p.pos.x_mm += 95;
            p.pos.y_mm += 1;
            p.pos.z_mm -= 50;
            p.yaw_mrad += 72;
            p.moving = !p.moving;
        }
        for p in &peers {
            grid.insert(p, PLAZA, Allies::default());
        }
        for (i, m) in mobs.iter_mut().enumerate() {
            m.id = u8::try_from(i).unwrap();
            m.pos = peers[i].pos;
            m.yaw_mrad = peers[i].yaw_mrad;
            m.alive = !m.alive;
        }
        for (i, (known, codec)) in clients.iter_mut().enumerate() {
            let view = grid.view(peers[i].char_id, known);
            assert_eq!(view.len(), 49);
            let frames = codec.publish(&snapshot(tick, view, mobs.clone()), tick)?;
            let reliable: usize = frames.reliable.iter().map(|p| p.len() + 2).sum();
            if tick == 0 {
                initial = initial.max(reliable);
            } else {
                let payload = frames.datagram.ok_or("unexpected rebase")?;
                assert_eq!(payload.len(), MAX_BYTES);
                assert!(frames.reliable.iter().all(|p| p.len() <= 4096));
                bytes[i] += payload.len() + reliable;
            }
            assert!(codec.acknowledge(codec.view, tick));
        }
    }
    let peak = bytes.into_iter().max().ok_or("no clients")?;
    let budget = MAX_BYTES * 10 + 4_000 + 3500;
    println!(
        "Plaza 200 x 10 Hz: max framed app {peak} B/s, initial {initial} B, with 3500 B/s network allowance {} B/s, full ADR allowance {budget} B/s",
        peak + 3500
    );
    assert!(peak + 3500 < 15_000 && budget < 15_000);
    Ok(())
}
