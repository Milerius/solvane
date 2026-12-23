//! Release-mode micro and actor performance benchmark (`just bench`).
//!
//! Measures exact ns/op, wire byte sizes, and p50/p95/p99 room actor latency.

use std::hint::black_box;
use std::time::Instant;

#[path = "../src/antibot.rs"]
#[expect(dead_code, reason = "Only the per-intent update is measured here")]
mod antibot;
#[path = "../src/aoi.rs"]
mod aoi;
use kernel::{
    CellCoord, CharId, ClassId, MatchId, RegionId, SpaceId, SpellId, SurfaceKind, UnitId, WorldPos,
};
use proto::{
    ClientEnvelope, ClientIntent, PROTOCOL_VERSION, ServerEnvelope, decode_client, decode_server,
    encode_client, encode_server,
};
use sim_core::{
    CombatCommand, MatchSnapshot, StarterMatch, TacticalBoard, apply_command, run_enemy_turns,
    snapshot_world, spawn_starter_world,
};
use sim_math::{apply_damage, transfer_kamas};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Gaming M0 Performance Benchmark (--release) ===");
    bench_sim_math();
    bench_sim_core();
    bench_wire_codec();
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    rt.block_on(run_actor_samples());
    bench_plaza();
    rt.block_on(bench_build())?;
    bench_paths();
    bench_antibot();
    bench_harvest()?;
    Ok(())
}

fn bench_sim_math() {
    let iters = 1_000_000u32;
    let t0 = Instant::now();
    let mut acc = 0u64;
    for i in 0..iters {
        let out = apply_damage(black_box(140), black_box(15), black_box(i % 50));
        let tr = transfer_kamas(
            black_box(10_000),
            black_box(500),
            black_box(u64::from(i % 250)),
        );
        acc = acc.wrapping_add(u64::from(out.hp_after));
        if let Some((a, b)) = tr {
            acc = acc.wrapping_add(a ^ b);
        }
    }
    let elapsed_ns = t0.elapsed().as_nanos();
    let ns_x100 = (elapsed_ns * 100) / u128::from(iters);
    let mops = (u128::from(iters) * 1_000)
        .checked_div(elapsed_ns)
        .unwrap_or(0);
    black_box(acc);
    println!(
        "sim-math (damage+transfer): {}.{:02} ns/pair (~{} M ops/s)",
        ns_x100 / 100,
        ns_x100 % 100,
        mops
    );
}

fn bench_sim_core() {
    let board = TacticalBoard::starter_arena();
    let los_iters = 200_000u32;
    let t0 = Instant::now();
    let mut hits = 0u64;
    for i in 0..los_iters {
        let tx = i16::try_from(i % 7).unwrap_or(0);
        let ty = i16::try_from((i / 7) % 7).unwrap_or(0);
        if board.has_line_of_sight(CellCoord::new(1, 3), CellCoord::new(tx, ty)) {
            hits += 1;
        }
    }
    let los_ns = t0.elapsed().as_nanos() / u128::from(los_iters);
    black_box(hits);
    println!("sim-core LoS raycast:       {los_ns} ns/ray");

    let turn_iters = 10_000u32;
    let t1 = Instant::now();
    let mut world = spawn_starter_world();
    for i in 0..turn_iters {
        let dest = if i % 2 == 0 {
            CellCoord::new(2, 3)
        } else {
            CellCoord::new(1, 3)
        };
        let _ = apply_command(
            &mut world,
            CombatCommand::Move {
                actor: UnitId(1),
                to: dest,
            },
        );
        let _ = apply_command(&mut world, CombatCommand::EndTurn { actor: UnitId(1) });
        run_enemy_turns(&mut world);
        if snapshot_world(&mut world).state.winner.is_some() {
            world = spawn_starter_world();
        }
    }
    let turn_ns = t1.elapsed().as_nanos() / u128::from(turn_iters);
    let turns_per_sec = 1_000_000_000u128.checked_div(turn_ns).unwrap_or(0);
    println!(
        "sim-core full turn+AI+snap: {}.{:02} us/turn ({turns_per_sec} turns/s)",
        turn_ns / 1_000,
        (turn_ns % 1_000) / 10
    );
}

fn bench_wire_codec() {
    let mut world = spawn_starter_world();
    let snap = snapshot_world(&mut world);
    let req = ClientEnvelope {
        version: PROTOCOL_VERSION,
        seq: 42,
        intent: ClientIntent::Command(CombatCommand::Cast {
            actor: UnitId(1),
            spell: SpellId(0),
            target: CellCoord::new(5, 2),
        }),
    };
    let resp = ServerEnvelope::StateUpdate {
        last_seq: 42,
        snapshot: snap,
        note: "cast_applied".into(),
    };

    let req_bytes = encode_client(&req).unwrap_or_default();
    let resp_bytes = encode_server(&resp).unwrap_or_default();

    let iters = 100_000u32;
    let t0 = Instant::now();
    for _ in 0..iters {
        if let Ok(b) = encode_client(black_box(&req)) {
            let _ = black_box(decode_client(&b));
        }
        if let Ok(b) = encode_server(black_box(&resp)) {
            let _ = black_box(decode_server(&b));
        }
    }
    let ns = t0.elapsed().as_nanos() / u128::from(iters);
    let k_per_sec = 1_000_000u128.checked_div(ns).unwrap_or(0);
    println!(
        "proto postcard wire size:   ClientIntent={} B, ServerSnapshot={} B",
        req_bytes.len(),
        resp_bytes.len()
    );
    println!("proto encode+decode pair:   {ns} ns/pair ({k_per_sec} k pairs/s)");
}

async fn bench_build() -> Result<(), Box<dyn std::error::Error>> {
    let db = server_db::DbReactor::in_memory()?;
    let look = kernel::dye_catalog::default_appearance(ClassId::AEGISWARDEN).to_bytes();
    let (owner, id) = db.create_guest(1, "Mira".into(), look, None).await?;
    let guarded = db.for_session(owner, db.session_epoch(owner).await?);
    black_box(guarded.build(owner, id).await?);
    let start = Instant::now();
    let iters = 5_000_u32;
    for _ in 0..iters {
        black_box(guarded.build(owner, id).await?);
    }
    let ns = start.elapsed().as_nanos() / u128::from(iters);
    println!(
        "DbReactor guarded build:    {}.{:02} us/read (in-memory)",
        ns / 1_000,
        ns % 1_000 / 10
    );
    db.close().await?;
    Ok(())
}

const PLAZA: aoi::Scope = aoi::Scope {
    realm: "orelia",
    run: 0,
    space: SpaceId::Exterior,
};

fn plaza_peer(i: i32) -> sim_core::WorldPeerState {
    sim_core::WorldPeerState {
        char_id: CharId(u64::from(i.unsigned_abs())),
        name: format!("Player{i:03}"),
        class: ClassId::AEGISWARDEN,
        appearance: [0; 12],
        equipment: [0; 4],
        pos: WorldPos {
            x_mm: (i * 13_703) % 54_001 - 27_000,
            y_mm: 80,
            z_mm: (i * 31_997) % 54_001 - 27_000,
        },
        space: PLAZA.space,
        region: RegionId::Valdoria,
        attuned_mask: 1,
        aboard_skiff: false,
        yaw_mrad: 0,
        surface: SurfaceKind::Bridge,
        moving: true,
        ride: kernel::mount::Ride::default(),
        regalia: kernel::regalia::Regalia::default(),
    }
}

// Include rebuild, 200 viewers, hysteresis, mixed affiliations and the owned
// wire rows. Keep a digest of every ordered view to catch benchmark drift.
fn bench_plaza() {
    const TICKS: u32 = 200;
    let mut peers: Vec<_> = (1..=200).map(plaza_peer).collect();
    let mut histories: Vec<_> = peers
        .iter()
        .map(|_| (aoi::Visibility::default(), Vec::new()))
        .collect();
    let mut scratch = aoi::AoiScratch::default();
    let mut storage = aoi::GridStorage::default();
    let mut digest = 0_u64;
    let mut start = Instant::now();
    for tick in 0..TICKS + 8 {
        if tick == 8 {
            start = Instant::now();
        }
        let mut grid = aoi::Grid::rebuild(storage, peers.len());
        for peer in &mut peers {
            let id = peer.char_id.0;
            let step = if (u64::from(tick / 16) + id).is_multiple_of(2) {
                180
            } else {
                -180
            };
            peer.pos.x_mm += step;
            peer.pos.z_mm += if id.is_multiple_of(3) { -step } else { step };
            grid.insert(
                peer,
                PLAZA,
                aoi::Allies {
                    party: (id <= 80).then_some((id - 1) / 4),
                    battle: (id <= 36).then_some(MatchId((id - 1) / 6)),
                },
            );
        }
        for (i, (history, view)) in (1..=200).zip(&mut histories) {
            grid.view_into(CharId(i), history, &mut scratch, view);
            for peer in black_box(view.as_slice()) {
                digest = digest.rotate_left(7) ^ peer.char_id.0;
            }
        }
        storage = grid.recycle();
    }
    let ns = start.elapsed().as_nanos() / u128::from(TICKS);
    assert_eq!(digest, 0x3e39_ad4c_3551_b4fd);
    println!(
        "AOI plaza (200 viewers):    {}.{:02} us/tick (digest={digest:016x})",
        ns / 1_000,
        ns % 1_000 / 10
    );
}

fn bench_paths() {
    let origin = sim_core::SPAWN_POS;
    let mut floor = [0x1fff; 13];
    for row in &mut floor[2..11] {
        *row &= !0x40;
    }
    let iters = 20_000_u32;
    let start = Instant::now();
    for _ in 0..iters {
        let path = sim_core::find_battle_path(
            origin,
            black_box(floor),
            &[],
            CellCoord::new(1, 6),
            CellCoord::new(11, 6),
        );
        assert_eq!(black_box(path).len(), 20);
    }
    let ns = start.elapsed().as_nanos() / u128::from(iters);
    println!("sim-core tactical BFS:      {ns} ns/path (20 steps)");

    let mut world = sim_core::spawn_valdoria_world();
    sim_core::add_free_player(&mut world, CharId(1), "Mira".into(), ClassId::AEGISWARDEN);
    let dest = sim_core::SHRINE_DOOR_POS;
    let iters = 2_000_u32;
    let start = Instant::now();
    let mut steps = 0;
    for _ in 0..iters {
        let path = sim_core::set_player_destination(&mut world, CharId(1), dest.x_mm, dest.z_mm);
        steps += black_box(path).len();
    }
    let ns = start.elapsed().as_nanos() / u128::from(iters);
    assert!(steps > 0);
    println!("sim-core world route:       {ns} ns/path ({steps} total steps)");
}

// 500 accounts, mixed intents at human spacing, through the shared monitor lock.
fn bench_antibot() {
    let monitor = antibot::Monitor::default();
    let base = tokio::time::Instant::now();
    let iters = 400_000_u32;
    let start = Instant::now();
    for i in 0..iters {
        let intent = match (i / 500) % 4 {
            0 => proto::WorldClientIntent::HarvestNode(5),
            1 => proto::WorldClientIntent::MoveTo {
                x_mm: i.cast_signed(),
                z_mm: 5,
            },
            2 => proto::WorldClientIntent::Steer { dir_x: 1, dir_z: 1 },
            _ => proto::WorldClientIntent::CombatEndTurn,
        };
        let us = u64::from(i / 500) * 90_000 + u64::from(i) * 7919 % 30_000;
        let owner = kernel::AccountId(u64::from(1 + i % 500));
        monitor.observe(
            owner,
            black_box(&intent),
            base + std::time::Duration::from_micros(us),
        );
    }
    let ns = start.elapsed().as_nanos() / u128::from(iters);
    assert_eq!(
        monitor.audited.load(std::sync::atomic::Ordering::Relaxed),
        0
    );
    black_box(monitor.highest());
    println!("antibot evidence update:    {ns} ns/intent (500 accounts)");
}

// Gathering used to copy the room's whole ledger before validating a request.
// Keep that copy as the control for the staged check that replaced it.
fn bench_harvest() -> Result<(), &'static str> {
    let mut world = sim_core::spawn_valdoria_world();
    sim_core::add_free_player(&mut world, CharId(1), "Mira".into(), ClassId::AEGISWARDEN);
    let mut ledger = world.resource_mut::<sim_core::HarvestLedger>();
    for hero in 2..=512 {
        for site in sim_core::HARVEST_NODES {
            ledger.try_harvest(CharId(hero), site.pos, SpaceId::Exterior, site.id, 0)?;
        }
    }
    let iters = 2_000_u32;
    let start = Instant::now();
    for _ in 0..iters {
        black_box(world.resource::<sim_core::HarvestLedger>().clone());
    }
    let copy = start.elapsed().as_nanos() / u128::from(iters);
    let start = Instant::now();
    for _ in 0..iters {
        let _ = black_box(sim_core::stage_harvest(&mut world, CharId(1), 5));
    }
    let staged = start.elapsed().as_nanos() / u128::from(iters);
    println!("harvest attempt, 512 heroes: {staged} ns staged, {copy} ns ledger copy control");
    Ok(())
}

async fn run_actor_samples() {
    let mut arena = StarterMatch::default();
    actor_samples("room actor (10k cmds):     ", move |intent| {
        match intent {
            ClientIntent::Command(c) => {
                let _ = arena.apply(c);
            }
            ClientIntent::Reset => arena.reset(),
            ClientIntent::Join { .. } | ClientIntent::Ping { .. } => {}
        }
        arena.snapshot()
    })
    .await;
    // Keep the original rebuild workload as a control for the cached actor.
    let mut world = spawn_starter_world();
    actor_samples("actor fresh-world control: ", move |intent| {
        match intent {
            ClientIntent::Command(c) => {
                let _ = apply_command(&mut world, c);
            }
            ClientIntent::Reset => world = spawn_starter_world(),
            ClientIntent::Join { .. } | ClientIntent::Ping { .. } => {}
        }
        snapshot_world(&mut world)
    })
    .await;
}

async fn actor_samples(
    label: &str,
    mut dispatch: impl FnMut(ClientIntent) -> MatchSnapshot + Send + 'static,
) {
    let (tx, mut rx) =
        tokio::sync::mpsc::channel::<(ClientEnvelope, tokio::sync::oneshot::Sender<Vec<u8>>)>(128);
    tokio::spawn(async move {
        let mut last_seq = 0u64;
        while let Some((env, reply)) = rx.recv().await {
            if env.seq > last_seq {
                last_seq = env.seq;
                let snap = dispatch(env.intent);
                let msg = ServerEnvelope::StateUpdate {
                    last_seq,
                    snapshot: snap,
                    note: "ok".into(),
                };
                let _ = reply.send(encode_server(&msg).unwrap_or_default());
            }
        }
    });

    let samples = 10_000usize;
    let mut latencies_ns = Vec::with_capacity(samples);
    for i in 1..=u64::try_from(samples).unwrap_or(10_000) {
        let intent = if i.is_multiple_of(4) {
            ClientIntent::Reset
        } else {
            ClientIntent::Command(CombatCommand::EndTurn { actor: UnitId(1) })
        };
        let env = ClientEnvelope {
            version: PROTOCOL_VERSION,
            seq: i,
            intent,
        };
        let t0 = Instant::now();
        let (otx, orx) = tokio::sync::oneshot::channel();
        if tx.send((env, otx)).await.is_ok() {
            let _ = black_box(orx.await);
        }
        latencies_ns.push(t0.elapsed().as_nanos());
    }
    latencies_ns.sort_unstable();
    let fmt_us = |ns: u128| format!("{}.{:02} us", ns / 1_000, (ns % 1_000) / 10);
    println!(
        "{label} p50={} | p95={} | p99={} | max={}",
        fmt_us(latencies_ns[samples / 2]),
        fmt_us(latencies_ns[(samples * 95) / 100]),
        fmt_us(latencies_ns[(samples * 99) / 100]),
        fmt_us(latencies_ns[samples - 1])
    );
}
