//! Deterministic 10 s downlink replay over a symmetric, lossless WAN.
//! Run with `cargo run --release -p server-zone --example wan_jitter_bench`.

mod metrics;

use kernel::{CharId, ClassId};
use metrics::Summary;
use proto::{
    DeltaTickFrame, PeerIdentity, PeerMotionRecord as Motion, SkiffSnapshot,
    WORLD_PROTOCOL_VERSION, WorldPeerState as Peer, WorldServerEnvelope as FullFrame,
    decode_delta_frame, decode_peer_identities, decode_world_server, diff_moving_peers,
    encode_delta_frame, encode_peer_identities, encode_world_server,
};
use sim_core::{
    ActorIdentity, FreeWorldMap, HARVEST_NODES, SkiffState, SpaceMembership, WorldTransform,
    add_free_player, set_player_destination, set_player_run_mode, snapshot_free_world,
    spawn_valdoria_world, step_free_world,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const SEED: u64 = 0x5741_4e5f_5445_5354;
const WALKERS: u8 = 100;
const COUNT: usize = WALKERS as usize;
const FAST: usize = 32;
const SLOW: usize = COUNT - FAST - 1;
const TICKS: u32 = 100;
const STEP_MS: u16 = 100;
const SECONDS: usize = 10;
const BUDGET: usize = 3200;
const EPOCH: u16 = 1;

struct Xorshift64(u64);

impl Xorshift64 {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn downlink_ms(&mut self) -> f64 {
        // Uniform integer RTT from 90 to 150 ms, split equally between the two legs.
        f64::from(90 + u16::try_from(self.next() % 61).unwrap_or_default()) / 2.0
    }
}

struct Scene {
    players: Vec<Peer>,
    skiff: SkiffSnapshot,
    sequences: [u64; COUNT],
}

fn destination(peer: &Peer, random: &mut Xorshift64) -> (i32, i32) {
    // Every fourth walker can cross regions. The rest tour their local sites.
    let sites = if peer.char_id.0.is_multiple_of(4) {
        &HARVEST_NODES[..]
    } else {
        let start = 4 * peer.region as usize;
        &HARVEST_NODES[start..start + 4]
    };
    loop {
        let index = usize::try_from(random.next() % sites.len() as u64).unwrap_or_default();
        let pos = sites[index].pos;
        if pos != peer.pos {
            return (pos.x_mm, pos.z_mm);
        }
    }
}

fn simulate() -> Vec<Scene> {
    let mut world = spawn_valdoria_world();
    for id in 1..=WALKERS {
        let char_id = CharId(u64::from(id));
        add_free_player(&mut world, char_id, format!("Bot{id:03}"), ClassId(id % 2));
        set_player_run_mode(&mut world, char_id, false);
    }
    // Distribute starting points before the first snapshot, then move exclusively
    // through the production pathfinder and 2.6 m/s walk simulation.
    for (actor, mut zone, mut player) in world
        .query::<(&ActorIdentity, &mut SpaceMembership, &mut WorldTransform)>()
        .iter_mut(&mut world)
    {
        let index = usize::try_from(actor.char_id.0 - 1).unwrap_or_default();
        let site = HARVEST_NODES[index % HARVEST_NODES.len()];
        player.pos = site.pos;
        zone.region = site.region;
        zone.attuned_mask |= site.region.bit();
        player.surface = FreeWorldMap::surface_at_mm(zone.space, site.pos.x_mm, site.pos.z_mm);
    }
    let mut random = Xorshift64(SEED);
    let mut sequences = [2; COUNT]; // Join + walk mode.
    let mut scenes = Vec::new();
    for tick in 0..=TICKS {
        let players = snapshot_free_world(&mut world);
        assert_eq!(players.len(), COUNT);
        scenes.push(Scene {
            players,
            skiff: world.resource::<SkiffState>().into(),
            sequences,
        });
        if tick == TICKS {
            break;
        }
        let index = scenes.len() - 1;
        for (slot, peer) in scenes[index].players.iter().enumerate() {
            // Spend one quiet tick on arrival before choosing the next leg.
            if peer.moving || (index > 0 && scenes[index - 1].players[slot].moving) {
                continue;
            }
            let (x, z) = destination(peer, &mut random);
            let path = set_player_destination(&mut world, peer.char_id, x, z);
            assert_eq!(path.last(), Some(&(x, z)));
            sequences[slot] += 1;
        }
        step_free_world(&mut world, STEP_MS);
    }
    scenes
}

fn remotes(viewer: u8) -> impl Iterator<Item = u8> {
    (0..WALKERS).filter(move |&slot| slot != viewer)
}

fn identities(scene: &Scene, viewer: u8) -> Vec<PeerIdentity> {
    remotes(viewer)
        .map(|slot| {
            let peer = &scene.players[usize::from(slot)];
            PeerIdentity {
                slot,
                char_id: peer.char_id,
                name: peer.name.clone(),
                appearance: peer.appearance,
            }
        })
        .collect()
}

// Re-rank by horizontal distance each tick. Among distant peers rotate the
// oldest checks first, including quiet checks, with exactly 67 per five ticks.
fn scheduled(scene: &Scene, viewer: u8, tick: u32, checked: &mut [u32; COUNT]) -> Vec<Motion> {
    let mut slots: Vec<_> = remotes(viewer).collect();
    let origin = scene.players[usize::from(viewer)].pos;
    if tick != 0 {
        slots.sort_unstable_by_key(|&slot| {
            let pos = scene.players[usize::from(slot)].pos;
            let d2 =
                i64::from(origin.x_mm - pos.x_mm).pow(2) + i64::from(origin.z_mm - pos.z_mm).pow(2);
            (d2, slot)
        });
        slots[FAST..].sort_unstable_by_key(|&slot| (checked[usize::from(slot)], slot));
        let phase = usize::try_from((tick - 1) % 5).unwrap_or_default();
        slots.truncate(FAST + (phase + 1) * SLOW / 5 - phase * SLOW / 5);
    }
    slots
        .into_iter()
        .map(|slot| {
            checked[usize::from(slot)] = tick;
            Motion::from_peer(slot, &scene.players[usize::from(slot)])
        })
        .collect()
}

// One unmasked, uncompressed binary server frame per message.
fn framed(payload: &[u8]) -> usize {
    payload.len()
        + match payload.len() {
            0..=125 => 2,
            126..=65_535 => 4,
            _ => 10,
        }
}

#[derive(Default)]
struct Traffic {
    entry: usize,
    stream: usize,
}

impl Traffic {
    fn charge(&mut self, tick: u32, bytes: &[u8]) {
        if tick == 0 {
            self.entry += framed(bytes);
        } else {
            self.stream += framed(bytes);
        }
    }
}

#[derive(Clone, Copy)]
struct Point {
    x: f64,
    z: f64,
}

impl Point {
    fn new((x, z): (i32, i32)) -> Self {
        Self {
            x: f64::from(x),
            z: f64::from(z),
        }
    }

    fn interpolate(self, to: Self, fraction: f64) -> Self {
        Self {
            x: self.x + (to.x - self.x) * fraction,
            z: self.z + (to.z - self.z) * fraction,
        }
    }
}

#[derive(Clone, Copy)]
struct Sample {
    time: f64,
    arrival: f64,
    pos: Point,
}

struct Stream {
    bytes: Traffic,
    tracks: [Vec<Sample>; COUNT],
    // Classification at each right-hand tick, including omitted quiet poses.
    nearby: Vec<[bool; COUNT]>,
}

impl Stream {
    fn new() -> Self {
        Self {
            bytes: Traffic::default(),
            tracks: std::array::from_fn(|_| Vec::new()),
            nearby: Vec::new(),
        }
    }

    fn receive(&mut self, slot: u8, tick: u32, latency: f64, xz: (i32, i32)) {
        let time = f64::from(tick) * f64::from(STEP_MS);
        self.tracks[usize::from(slot)].push(Sample {
            time,
            arrival: time + latency,
            pos: Point::new(xz),
        });
    }

    fn full(&mut self, scene: &Scene, viewer: u8, tick: u32, latency: f64) -> Result<()> {
        let me = &scene.players[usize::from(viewer)];
        let message = if tick == 0 {
            FullFrame::Welcome {
                total_online: WALKERS.into(),
                battle: None,
                progression: proto::ProgressionSnapshot::default(),
                satchel: [0; 3],
                harvest_ready_mask: 4095,
                emotes: vec![],
                mobs: sim_core::CombatRoom::default().mobs(),
                version: WORLD_PROTOCOL_VERSION,
                char_id: me.char_id,
                equipment: me.equipment,
                region: me.region,
                tick: 0,
                skiff: scene.skiff,
                players: scene.players.clone(),
            }
        } else {
            FullFrame::Snapshot {
                total_online: WALKERS.into(),
                server_tick_us: 0,
                satchel: [0; 3],
                harvest_ready_mask: 4095,
                emotes: vec![],
                mobs: sim_core::CombatRoom::default().mobs(),
                last_seq: scene.sequences[usize::from(viewer)],
                tick: u64::from(tick),
                skiff: scene.skiff,
                players: scene.players.clone(),
            }
        };
        let bytes = encode_world_server(&message)?;
        self.bytes.charge(tick, &bytes);
        let (FullFrame::Welcome { players, .. } | FullFrame::Snapshot { players, .. }) =
            decode_world_server(&bytes)?
        else {
            return Err("unexpected v8 message".into());
        };
        for slot in remotes(viewer) {
            let pos = players[usize::from(slot)].pos;
            self.receive(slot, tick, latency, (pos.x_mm, pos.z_mm));
        }
        Ok(())
    }
}

struct Sender {
    last_sent: Vec<Motion>,
    checked: [u32; COUNT],
    omitted: usize,
}

impl Sender {
    fn new() -> Self {
        Self {
            last_sent: Vec::new(),
            checked: [0; COUNT],
            omitted: 0,
        }
    }

    fn delta(
        &mut self,
        stream: &mut Stream,
        scene: &Scene,
        viewer: u8,
        tick: u32,
        latency: f64,
    ) -> Result<()> {
        if tick == 0 {
            let peers = identities(scene, viewer);
            let bindings = encode_peer_identities(EPOCH, &peers)?;
            stream.bytes.charge(0, &bindings);
            assert_eq!(decode_peer_identities(&bindings)?, (EPOCH, peers));
        }
        let due = scheduled(scene, viewer, tick, &mut self.checked);
        if tick > 0 {
            let mut nearby = [false; COUNT];
            for record in &due[..FAST] {
                nearby[usize::from(record.slot)] = true;
            }
            stream.nearby.push(nearby);
        }
        let records = diff_moving_peers(&self.last_sent, &due);
        self.omitted += due.len() - records.len();
        let frame = DeltaTickFrame {
            epoch: EPOCH,
            tick,
            last_seq: scene.sequences[usize::from(viewer)],
            records,
        };
        let bytes = encode_delta_frame(&frame)?;
        stream.bytes.charge(tick, &bytes);
        let decoded = decode_delta_frame(&bytes)?;
        assert_eq!(decoded, frame);
        if tick == 0 {
            // Reserve the viewer's unused index so updates are O(1) by wire slot.
            self.last_sent = vec![Motion::from_bytes([viewer; 6]); COUNT];
        }
        for record in decoded.records {
            self.last_sent[usize::from(record.slot)] = record;
            stream.receive(record.slot, decoded.tick, latency, record.xz_mm());
        }
        Ok(())
    }
}

fn main() -> Result<()> {
    let scenes = simulate();
    let mut full = Summary::default();
    let mut delta = Summary::default();
    let mut omitted = 0;
    let mut wan = Xorshift64(SEED.rotate_left(17));
    for viewer in 0..WALKERS {
        let mut sender = Sender::new();
        let mut baseline = Stream::new();
        let mut compact = Stream::new();
        for (tick, scene) in (0..=TICKS).zip(&scenes) {
            let latency = wan.downlink_ms();
            baseline.full(scene, viewer, tick, latency)?;
            sender.delta(&mut compact, scene, viewer, tick, latency)?;
        }
        omitted += sender.omitted;
        full.add(&baseline, &baseline, viewer);
        delta.add(&compact, &baseline, viewer);
    }
    println!(
        "xorshift64 {SEED:#x} | 100 walkers | 100 ticks x 100 ms | 120 +/- 30 ms RTT, symmetric"
    );
    println!("32 nearest at 10 Hz + 67 rotated at 2 Hz | {omitted} unchanged records omitted");
    println!("60 Hz playout, linear XZ interpolation, hold last pose on underrun");
    println!("WebSocket downlink per player, target < {BUDGET} B/s | totals across all viewers");
    println!(
        "Entry = v8 welcome or delta bindings + initial poses. Stream = 100 movement messages."
    );
    full.report("v8 full");
    delta.report("delta");
    println!(
        "Delta target including entry (worst viewer): {}",
        if delta.worst_inclusive < BUDGET * SECONDS {
            "PASS"
        } else {
            "MISS"
        }
    );
    assert!(
        delta.worst_inclusive < BUDGET * SECONDS,
        "downlink budget exceeded"
    );
    Ok(())
}
