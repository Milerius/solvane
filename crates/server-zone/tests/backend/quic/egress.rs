//! Opt-in WAN budget measurement on IPv4 loopback. The real listener,
//! authentication, admission limits and 10 Hz actor are unchanged.
use super::{
    Browser, Connection, Fixture, Frame, Intent, RecvStream, Result, SendStream, message, read,
    word,
};
use kernel::SpaceId;
use server_db::{DbReactor, SavedPosition};
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::{sync::watch, task::JoinSet, time::interval};

const CLIENTS: usize = 200;
const SECONDS: u64 = 60;
const TEST_SECRET: &str = "plaza-local-integration-fixture-27c";

async fn seed(fixture: &Fixture) -> Result<Vec<String>> {
    let db = DbReactor::open(fixture.0.join("test.db"), None)?;
    let key = auth::crypto::sha256(TEST_SECRET.as_bytes());
    let signer = auth::SessionSigner::new(auth::crypto::hmac_sha256(
        &key,
        b"solvane/region/v1/eu-west",
    ));
    let expiry = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs() + 600;
    let mut tokens = Vec::new();
    let mut positions = Vec::new();
    for i in 0..CLIENTS {
        let letter = |k: usize| u8::try_from(k).map(|n| char::from(b'a' + n));
        let name = format!("Hazel{}{}", letter(i / 26)?, letter(i % 26)?);
        let (owner, id) = db.create_guest(5, name, [0; 12], None).await?;
        db.story_action(owner, id, |hero| {
            hero.milestones.insert("dawnbreak_board_skiff".into(), 1);
            Ok(())
        })
        .await?;
        positions.push((
            owner,
            id,
            SavedPosition {
                space: SpaceId::Exterior,
                pos: sim_core::BELFRY_GATE_POS,
                yaw_mrad: 0,
                attuned: 1,
                mounted: false,
            },
            0,
        ));
        tokens.push(signer.mint_with_epoch(owner, 0, expiry));
    }
    db.save_positions(positions).await?;
    db.close().await?;
    Ok(tokens)
}

struct Meter {
    conn: Connection,
    frames: Arc<AtomicU64>,
    movement: Arc<AtomicU64>,
    before: (u64, u64, u64),
}

impl Meter {
    fn sample(&self) -> (u64, u64, u64) {
        // Quinn counts UDP payload bytes including QUIC framing and TLS tags.
        // Add IPv4 and UDP headers for each received datagram.
        let stats = self.conn.quic_connection().stats().udp_rx;
        (
            stats.bytes + 28 * stats.datagrams,
            self.frames.load(Ordering::Relaxed),
            self.movement.load(Ordering::Relaxed),
        )
    }
}

type Activity = std::result::Result<(), String>;

async fn reliable(conn: &Connection, mut rx: RecvStream) -> Activity {
    loop {
        let record = read(&mut rx).await.map_err(|e| e.to_string())?;
        match record[0] {
            0xb0 | 0xb1 if record[1] + 1 == record[2] => {
                let mut ack = vec![0xd2];
                ack.extend(&record[4..12]);
                conn.send_datagram(&ack).map_err(|e| e.to_string())?;
            }
            0xb0..=0xb3 => {}
            _ => return Err(format!("unexpected reliable record {}", record[0])),
        }
    }
}

async fn motion(
    conn: &Connection,
    frames: &AtomicU64,
    moved: &AtomicU64,
    active: &watch::Receiver<bool>,
) -> Activity {
    loop {
        let bytes = conn.receive_datagram().await.map_err(|e| e.to_string())?;
        if bytes[0] != 0xd1 || bytes.len() > 740 {
            return Err("invalid motion".into());
        }
        let tick = word(&bytes, 8).map_err(|e| e.to_string())?;
        let mut reply = vec![0xd2];
        reply.extend(&bytes[4..12]);
        if *active.borrow() {
            reply[0] = 0xd3;
            reply.extend(tick.to_le_bytes());
            let side = if tick % 8 < 4 { 1 } else { 255 };
            reply.extend([side, 0]);
        }
        conn.send_datagram(&reply).map_err(|e| e.to_string())?;
        frames.fetch_add(1, Ordering::Relaxed);
        if bytes[2] > 0 {
            moved.fetch_add(1, Ordering::Relaxed);
        }
    }
}

async fn drive(
    conn: Connection,
    tx: SendStream,
    rx: RecvStream,
    frames: Arc<AtomicU64>,
    moved: Arc<AtomicU64>,
    active: watch::Receiver<bool>,
) -> Activity {
    let _stream = tx;
    tokio::select! {
        result = reliable(&conn, rx) => result,
        result = motion(&conn, &frames, &moved, &active) => result,
    }
}

async fn start(
    browser: &Browser,
    token: &str,
    tasks: &mut JoinSet<Activity>,
    active: watch::Receiver<bool>,
) -> Result<Meter> {
    let (conn, mut tx, mut rx) = browser.open(token).await?;
    assert_eq!(read(&mut rx).await?, [128, 16, 0]);
    tx.write_all(&message(
        1,
        Intent::Join {
            name: "Mira".into(),
            class: kernel::ClassId::AEGISWARDEN,
            appearance: [0; 12],
            equipment: None,
            locale: i18n::Locale::En,
        },
    )?)
    .await?;
    let welcome = read(&mut rx).await?;
    assert_eq!(welcome[0], 129);
    let Frame::Welcome { players, .. } = proto::decode_world_server(&welcome[1..])? else {
        return Err("no welcome".into());
    };
    assert_eq!(players.len(), (tasks.len() + 1).min(49));
    let meter = Meter {
        conn,
        frames: Arc::default(),
        movement: Arc::default(),
        before: (0, 0, 0),
    };
    tasks.spawn(drive(
        meter.conn.clone(),
        tx,
        rx,
        meter.frames.clone(),
        meter.movement.clone(),
        active,
    ));
    Ok(meter)
}

fn healthy(tasks: &mut JoinSet<Activity>) -> Result {
    if let Some(result) = tasks.try_join_next() {
        return Err(format!("client disconnected {result:?}").into());
    }
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn measured_plaza_200_live_connections() -> Result {
    let fixture = Fixture::new()?;
    let tokens = seed(&fixture).await?;
    let app = fixture.start_with(
        false,
        &[
            ("SOLVANE_REGION", "eu-west"),
            ("SESSION_SECRET", TEST_SECRET),
        ],
    )?;
    app.json("/api/bots", "", Some(serde_json::json!({"count":0})))
        .await?;
    let browser = Browser::new(&app).await?;
    let (go, signal) = watch::channel(false);
    let mut meters = vec![];
    let mut tasks = JoinSet::new();
    // Respect the same per-source upgrade quota as a real browser.
    let mut arrive = interval(Duration::from_millis(255));
    for token in &tokens {
        arrive.tick().await;
        healthy(&mut tasks)?;
        meters.push(start(&browser, token, &mut tasks, signal.clone()).await?);
    }
    let directory = app.json("/api/realms", "", None).await?;
    assert!(
        directory["realms"]
            .as_array()
            .is_some_and(|r| r.iter().any(|entry| entry["online_count"] == CLIENTS))
    );
    go.send(true)?;
    let mut ticks = interval(Duration::from_millis(100));
    for _ in 0..=20 {
        ticks.tick().await;
    }
    healthy(&mut tasks)?;
    for m in &mut meters {
        m.before = m.sample();
    }
    let now = Instant::now();
    for _ in 0..SECONDS * 10 {
        ticks.tick().await;
    }
    let micros = now.elapsed().as_micros().max(1);
    let elapsed = micros / 1_000;
    healthy(&mut tasks)?;
    let mut rates = vec![];
    let mut frames = vec![];
    let mut moved = vec![];
    for m in meters {
        let (bytes, updates, changing) = m.sample();
        rates.push((u128::from(bytes - m.before.0) * 1_000_000).div_ceil(micros));
        frames.push(updates - m.before.1);
        moved.push(changing - m.before.2);
    }
    rates.sort_unstable();
    frames.sort_unstable();
    moved.sort_unstable();
    println!(
        "Plaza 200 active QUIC sessions, {elapsed} ms, IPv4 + UDP + QUIC/H3 received B/s p50 {} p95 {} max {}, pose frames min {} median {} max {}, frames with changes min {}",
        rates[99], rates[189], rates[199], frames[0], frames[99], frames[199], moved[0]
    );
    assert!(rates[199] < 15_000);
    assert!(frames[0] >= SECONDS * 95 / 10 && moved[0] >= SECONDS * 9);
    tasks.shutdown().await;
    Ok(())
}
