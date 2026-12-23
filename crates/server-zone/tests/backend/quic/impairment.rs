//! A single-client, loopback-only UDP relay with reproducible two-way impairment.
//! It forwards encrypted packets unchanged, including reliable retransmissions.
use super::*;
use std::{collections::BTreeMap, io, net::SocketAddr};
use tokio::{
    net::UdpSocket,
    sync::watch,
    time::{Instant, interval, timeout_at},
};

#[derive(Default)]
struct Counts {
    seen: u64,
    dropped: u64,
}

async fn relay(
    socket: UdpSocket,
    upstream: SocketAddr,
    settings: watch::Receiver<u64>,
) -> io::Result<Counts> {
    let mut buffer = vec![0; 65536];
    let mut client = None;
    let mut pending = BTreeMap::<(Instant, u64), (SocketAddr, Vec<u8>)>::new();
    let mut counts = Counts::default();
    let mut loss = 0;
    loop {
        let now = Instant::now();
        let pct = *settings.borrow();
        if pct == 100 {
            return Ok(counts);
        }
        let deadline = pending
            .first_key_value()
            .map_or_else(|| now + Duration::from_millis(50), |((at, _), _)| *at);
        if deadline <= now {
            if let Some((_, (target, packet))) = pending.pop_first() {
                socket.send_to(&packet, target).await?;
            }
            continue;
        }
        let Ok(next) = timeout_at(deadline, socket.recv_from(&mut buffer)).await else {
            continue;
        };
        let (size, from) = next?;
        let target = if from == upstream {
            let Some(to) = client else { continue };
            to
        } else if from.ip().is_loopback() && *client.get_or_insert(from) == from {
            upstream
        } else {
            continue;
        };
        if pct == 0 {
            socket.send_to(&buffer[..size], target).await?;
            continue;
        }
        counts.seen += 1;
        loss += pct;
        if loss >= 100 {
            counts.dropped += 1;
            loss -= 100;
            continue;
        }
        let delay = Duration::from_millis((counts.seen * 17 + 27) % 21);
        pending.insert(
            (Instant::now() + delay, counts.seen),
            (target, buffer[..size].to_vec()),
        );
        assert!(pending.len() < 128);
    }
}

async fn ordered(conn: &Connection, rx: &mut RecvStream) -> Result {
    let mut n = 0;
    while n < 20 {
        let packet = read(rx).await?;
        match packet[0] {
            129 => {
                let Frame::Pong { client_ms } = proto::decode_world_server(&packet[1..])? else {
                    return Err("unavailable reliable result".into());
                };
                assert_eq!(client_ms, n);
                n += 1;
            }
            0xb0 | 0xb1 if packet[1] + 1 == packet[2] => {
                let mut ack = vec![0xd2];
                ack.extend(&packet[4..12]);
                conn.send_datagram(&ack)?;
            }
            0xb0..=0xb3 => {}
            _ => return Err("unexpected reliable result".into()),
        }
    }
    Ok(())
}

async fn steer(conn: &Connection, tx: &mut SendStream) -> Result<Vec<u128>> {
    let mut pulse = interval(Duration::from_millis(500));
    let mut pings = 0;
    let mut seq = 42u32;
    let mut samples = Vec::new();
    let mut previous = Instant::now();
    let mut applied = 0;
    loop {
        tokio::select! {
            _ = pulse.tick() => {
                if pings == 20 { break; }
                tx.write_all(&message(pings + 3, Intent::Ping { client_ms: pings })?).await?;
                pings += 1;
            }
            result = conn.receive_datagram() => {
                let bytes = result?;
                assert_eq!(bytes[0], 0xd1);
                assert!((20..=740).contains(&bytes.len()));
                samples.push(previous.elapsed().as_millis());
                previous = Instant::now();
                applied = applied.max(word(&bytes, 16)?);
                seq += 1;
                let mut command = vec![0xd3];
                command.extend(&bytes[4..12]);
                command.extend(seq.to_le_bytes());
                command.extend([if seq % 8 < 4 { 1 } else { 255 }, 0]);
                conn.send_datagram(&command)?;
            }
        }
    }
    assert!(applied > 110);
    Ok(samples)
}

async fn exercise(pct: u64) -> Result {
    let fixture = Fixture::new()?;
    let socket = UdpSocket::bind("127.0.0.1:0").await?;
    let upstream = std::net::UdpSocket::bind("127.0.0.1:0")?.local_addr()?;
    let address = socket.local_addr()?.to_string();
    let app = fixture.start_with(
        false,
        &[
            ("SOLVANE_WT_BIND", &upstream.to_string()),
            ("SOLVANE_WT_AUTHORITY", &address),
        ],
    )?;
    let (settings, profile) = watch::channel(0);
    let forward = tokio::spawn(relay(socket, upstream, profile));
    let client = Browser::new(&app).await?;
    let (conn, mut tx, mut rx) = play(&client, &app.guest().await?).await?;
    settings.send(pct)?;
    let ((), mut samples) = tokio::try_join!(ordered(&conn, &mut rx), steer(&conn, &mut tx))?;
    settings.send(100)?;
    let counts = forward.await??;
    assert_eq!(counts.dropped, counts.seen * pct / 100);
    assert!(counts.dropped > 0);
    assert!(samples.len() >= 80);
    samples.sort_unstable();
    let p95 = samples[(samples.len() * 95).div_ceil(100) - 1];
    println!(
        "UDP {pct}% loss and 0..20 ms jitter, dropped {}/{} packets, 20/20 ordered pongs, {} pose frames, p95 interarrival {p95} ms",
        counts.dropped,
        counts.seen,
        samples.len()
    );
    assert!(p95 < 250);
    Ok(())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn real_udp_loss_preserves_ordered_actions_and_pose_progress() -> Result {
    timeout(Duration::from_secs(30), async {
        tokio::try_join!(exercise(1), exercise(2), exercise(3))
    })
    .await??;
    Ok(())
}
