//! Release-mode micro and actor performance benchmark (`just bench`).
//!
//! Measures exact ns/op, wire byte sizes, and p50/p95/p99 room actor latency.

use std::hint::black_box;
use std::time::Instant;

use kernel::{CellCoord, SpellId, UnitId};
use proto::{
    ClientEnvelope, ClientIntent, PROTOCOL_VERSION, ServerEnvelope, decode_client, decode_server,
    encode_client, encode_server,
};
use sim_core::{
    CombatCommand, TacticalBoard, apply_command, run_enemy_turns, snapshot_world,
    spawn_starter_world,
};
use sim_math::{apply_damage, transfer_kamas};

fn main() {
    println!("=== Gaming M0 Performance Benchmark (--release) ===");
    bench_sim_math();
    bench_sim_core();
    bench_wire_codec();
    bench_room_actor_latency();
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

fn bench_room_actor_latency() {
    let Ok(rt) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    else {
        return;
    };
    rt.block_on(run_actor_samples());
}

async fn run_actor_samples() {
    let (tx, mut rx) =
        tokio::sync::mpsc::channel::<(ClientEnvelope, tokio::sync::oneshot::Sender<Vec<u8>>)>(128);
    tokio::spawn(async move {
        let mut world = spawn_starter_world();
        let mut last_seq = 0u64;
        while let Some((env, reply)) = rx.recv().await {
            if env.seq > last_seq {
                last_seq = env.seq;
                match env.intent {
                    ClientIntent::Command(c) => {
                        let _ = apply_command(&mut world, c);
                    }
                    ClientIntent::Reset => {
                        world = spawn_starter_world();
                    }
                    ClientIntent::Join { .. } | ClientIntent::Ping { .. } => {}
                }
                let snap = snapshot_world(&mut world);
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
        "room actor (10k cmds):      p50={} | p95={} | p99={} | max={}",
        fmt_us(latencies_ns[samples / 2]),
        fmt_us(latencies_ns[(samples * 95) / 100]),
        fmt_us(latencies_ns[(samples * 99) / 100]),
        fmt_us(latencies_ns[samples - 1])
    );
}
