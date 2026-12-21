//! Headless Valdoria crowd benchmark. Run with
//! `CARGO_TARGET_DIR=/tmp/gaming-fleet-w4 cargo run --release -p server-zone --example world_crowd_bench`.
//!
//! A single writer owns each room. Time input dispatch, navigation, movement and
//! the sorted snapshot together. Measure codec work separately. During replay,
//! compare actual payloads for all viewers without sockets or wall-clock pacing.

use std::hint::black_box;
use std::time::{Duration, Instant};

use bevy_ecs::world::World;
use kernel::{CharId, ClassId};
use proto::{
    SkiffSnapshot, WireError, WorldPeerState as Peer, WorldServerEnvelope as Frame,
    decode_world_server, encode_world_server,
};
use sim_core::{
    FreeWorldClock, FreeWorldMap, SHRINE_DOOR_POS, SPAWN_POS, SkiffState, SpatialIndex,
    WAYSTONE_ARCH_POS, add_free_player, set_player_destination, set_player_steering,
    snapshot_free_world, spawn_valdoria_world, step_free_world,
};

const SEED: u64 = 0x5641_4c44_4f52_4941;
const TICKS: u64 = 600;
const STEP_MS: u16 = 100;
const LIMIT: Duration = Duration::from_millis(16);
const NEARBY: usize = 32;
const ITERATIONS: u32 = 20_000;

// XZ millimeters. Walk back across the bridge from the shrine plaza to spawn.
const TOUR: [(i32, i32); 5] = [
    (250, 750),
    (SHRINE_DOOR_POS.x_mm, SHRINE_DOOR_POS.z_mm),
    (SPAWN_POS.x_mm, SPAWN_POS.z_mm),
    (WAYSTONE_ARCH_POS.x_mm, WAYSTONE_ARCH_POS.z_mm),
    (SPAWN_POS.x_mm, SPAWN_POS.z_mm),
];

struct Xorshift64(u64);

impl Xorshift64 {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

struct Bot {
    next_stop: usize,
    steer_ticks: u64,
    clicks: u64,
    steers: u64,
}

impl Bot {
    fn join(world: &mut World, id: u16) -> Self {
        let (class, next_stop) = if id.is_multiple_of(2) {
            (ClassId::AEGISWARDEN, 0)
        } else {
            (ClassId::RIFTWEAVER, 3)
        };
        add_free_player(world, CharId(u64::from(id)), format!("Bot{id:03}"), class);
        Self {
            next_stop,
            steer_ticks: 0,
            clicks: 0,
            steers: 0,
        }
    }

    fn last_seq(&self) -> u64 {
        1 + self.clicks + self.steers // Join, then one sequence per input.
    }

    fn drive(&mut self, world: &mut World, peer: &Peer, rng: &mut Xorshift64) {
        if self.steer_ticks > 0 {
            self.steer_ticks -= 1;
            if self.steer_ticks == 0 {
                let (x, z) = TOUR[self.next_stop];
                let route = set_player_destination(world, peer.char_id, x, z);
                assert!(!route.is_empty(), "unreachable tour stop ({x}, {z})");
                self.next_stop = (self.next_stop + 1) % TOUR.len();
                self.clicks += 1;
            }
        } else if !peer.moving {
            // Start and interleave each leg with 1 to 5 ticks of WASD.
            if self.clicks > 0 {
                let (x, z) = TOUR[(self.next_stop + TOUR.len() - 1) % TOUR.len()];
                assert_eq!(
                    FreeWorldMap::world_to_cell(
                        kernel::SpaceId::Exterior,
                        peer.pos.x_mm,
                        peer.pos.z_mm
                    ),
                    FreeWorldMap::world_to_cell(kernel::SpaceId::Exterior, x, z),
                    "stopped short of a landmark"
                );
            }
            let (dx, dz) = match rng.next() % 4 {
                0 => (0, -1),
                1 => (-1, 0),
                2 => (0, 1),
                _ => (1, 0),
            };
            set_player_steering(world, peer.char_id, dx, dz);
            self.steer_ticks = 1 + rng.next() % 5;
            self.steers += 1;
        }
    }
}

struct Run {
    samples: Vec<Duration>,
    bots: Vec<Bot>,
    players: Vec<Peer>,
    skiff: SkiffSnapshot,
}

fn simulate(count: u16, mut traffic: Option<&mut Traffic>) -> Result<Run, WireError> {
    let mut world = spawn_valdoria_world();
    let mut rng = Xorshift64(SEED);
    let mut bots: Vec<_> = (1..=count).map(|id| Bot::join(&mut world, id)).collect();
    let mut players = snapshot_free_world(&mut world);
    let mut samples = Vec::new();
    for tick in 1..=TICKS {
        let start = Instant::now();
        for (bot, player) in bots.iter_mut().zip(&players) {
            bot.drive(&mut world, player, &mut rng);
        }
        step_free_world(&mut world, STEP_MS);
        let snapshot = snapshot_free_world(&mut world);
        samples.push(start.elapsed());
        players = snapshot;

        assert_eq!(world.resource::<FreeWorldClock>().tick, tick);
        assert_eq!(players.len(), bots.len());
        if let Some(meter) = traffic.as_mut() {
            meter.record(tick, world.resource::<SkiffState>().into(), &players, &bots)?;
        }
    }
    // Each steering burst after the first certifies arrival at another stop.
    assert!(bots.iter().all(|b| b.steers > TOUR.len() as u64));
    samples.sort_unstable();
    Ok(Run {
        samples,
        bots,
        players,
        skiff: world.resource::<SkiffState>().into(),
    })
}

impl Run {
    fn percentile(&self, percent: usize) -> Duration {
        self.samples[(percent * self.samples.len()).div_ceil(100) - 1]
    }

    fn report(&self) {
        let micros = |p| self.percentile(p).as_secs_f64() * 1e6;
        let clicks: u64 = self.bots.iter().map(|b| b.clicks).sum();
        let steers: u64 = self.bots.iter().map(|b| b.steers).sum();
        println!(
            "{:>5} {clicks:>8} {steers:>8} {:>10.2} {:>10.2} {:>10.2} {:>10.2} {:>9.1}x",
            self.players.len(),
            micros(50),
            micros(95),
            micros(99),
            micros(100),
            LIMIT.as_secs_f64() / self.percentile(99).as_secs_f64(),
        );
    }

    fn full_frame(&self) -> Frame {
        frame(
            TICKS,
            self.skiff,
            &self.bots[0],
            self.players.len(),
            self.players.clone(),
        )
    }
}

fn frame(
    tick: u64,
    skiff: SkiffSnapshot,
    viewer: &Bot,
    online: usize,
    players: Vec<Peer>,
) -> Frame {
    Frame::Snapshot {
        total_online: u16::try_from(online).unwrap_or(u16::MAX),
        server_tick_us: 0,
        satchel: [0; 3],
        harvest_ready_mask: 4095,
        emotes: vec![],
        mobs: sim_core::CombatRoom::default().mobs(),
        last_seq: viewer.last_seq(),
        tick,
        skiff,
        players,
    }
}

#[derive(Default)]
struct Traffic {
    full: u64,
    filtered: u64,
    frames: u64,
}

impl Traffic {
    fn record(
        &mut self,
        tick: u64,
        skiff: SkiffSnapshot,
        players: &[Peer],
        bots: &[Bot],
    ) -> Result<(), WireError> {
        let buckets = SpatialIndex::new(players);
        for (viewer, bot) in players.iter().zip(bots) {
            let local = buckets.snapshot_for_viewer(viewer.char_id);
            assert!(local.len() <= NEARBY && local[0].char_id == viewer.char_id);
            self.full +=
                encode_world_server(&frame(tick, skiff, bot, players.len(), players.to_vec()))?
                    .len() as u64;
            self.filtered +=
                encode_world_server(&frame(tick, skiff, bot, players.len(), local))?.len() as u64;
            self.frames += 1;
        }
        Ok(())
    }

    fn report(&self) {
        let seconds = TICKS * u64::from(STEP_MS) / 1000;
        let saved = ((self.full - self.filtered) * 10_000 + self.full / 2) / self.full;
        println!(
            "\n200 viewers, {} frames per policy, payload only (no slow tier)",
            self.frames
        );
        println!("Policy            total B   mean B/s (room)");
        for (policy, bytes) in [("All 200", self.full), ("Nearby <=32", self.filtered)] {
            let rate = (bytes * 100 + seconds / 2) / seconds;
            println!(
                "{policy:<13}{bytes:>12} {:>14}.{:02}",
                rate / 100,
                rate % 100
            );
        }
        println!("Payload saved: {}.{:02}%", saved / 100, saved % 100);
    }
}

fn rate(start: Instant) -> f64 {
    f64::from(ITERATIONS) / start.elapsed().as_secs_f64()
}

fn codec(snapshot: &Frame, count: usize) -> Result<(), WireError> {
    let bytes = encode_world_server(snapshot)?;
    assert_eq!(decode_world_server(&bytes)?, *snapshot);
    let start = Instant::now();
    for _ in 0..ITERATIONS {
        black_box(encode_world_server(black_box(snapshot))?);
    }
    let encode = rate(start);
    let start = Instant::now();
    for _ in 0..ITERATIONS {
        black_box(decode_world_server(black_box(&bytes))?);
    }
    let decode = rate(start);
    println!(
        "{count:>5} {:>9} {encode:>15.0} {decode:>15.0}",
        bytes.len()
    );
    Ok(())
}

fn main() -> Result<(), WireError> {
    println!("Valdoria | xorshift64 {SEED:#x} | {TICKS} ticks x {STEP_MS} ms | no pacing");
    println!("Inputs + step + snapshot (us), nearest rank; headroom vs 16,000 us p99");
    println!(" Bots   Clicks     WASD        p50        p95        p99        max   Headroom");
    let small = simulate(100, None)?;
    small.report();
    let large = simulate(200, None)?;
    large.report();
    let full = large.full_frame();
    let mut traffic = Traffic::default();
    let replay = simulate(200, Some(&mut traffic))?;
    assert_eq!(
        encode_world_server(&full)?,
        encode_world_server(&replay.full_frame())?
    );
    println!("Replay PASS: two independent 200-bot final snapshots are byte-identical.");

    println!("\nSnapshot at tick {TICKS}, viewer 1 included, {ITERATIONS} iterations per codec");
    println!("Peers     Bytes    Encode (op/s)   Decode (op/s)");
    let buckets = SpatialIndex::new(&large.players);
    for count in [10, NEARBY] {
        let mut local = buckets.snapshot_for_viewer(large.players[0].char_id);
        local.truncate(count);
        assert_eq!(local.len(), count);
        codec(
            &frame(
                TICKS,
                large.skiff,
                &large.bots[0],
                large.players.len(),
                local,
            ),
            count,
        )?;
    }
    codec(&full, large.players.len())?;
    traffic.report();
    assert!(
        small.percentile(99) < LIMIT && large.percentile(99) < LIMIT,
        "p99 over budget"
    );
    Ok(())
}
