//! Deliberately hold the real room mailbox at capacity. The WebSocket driver
//! must continue to service the wire without a blocked writer or actor.
use super::*;
use crate::{auth_http::Auth, world_room::Event};
use std::sync::{Arc, atomic::Ordering};
use tokio::{
    sync::mpsc,
    time::{Duration, timeout},
};

async fn closed(socket: &mut WorldSocket) -> TestResult {
    let next = timeout(Duration::from_secs(2), socket.0.next()).await?;
    assert!(matches!(next, Some(Ok(Message::Close(_)))));
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn prejoin_control_heartbeat_preserves_responsive_clients_and_expires_half_open_ones()
-> TestResult {
    let (tx, mut rx) = mpsc::channel(2);
    let mut socket = WorldSocket::open(crate::router(Arc::new(Auth::in_memory()), tx)).await?;
    let Some(Event::Connect(id, out, None)) = rx.recv().await else {
        return Err("missing upgrade".into());
    };
    let start = tokio::time::Instant::now();
    // A real browser automatically returns a Pong for each control Ping.
    for _ in 0..4 {
        let frame = timeout(Duration::from_secs(11), socket.0.next()).await?;
        let Some(Ok(Message::Ping(payload))) = frame else {
            return Err("expected WebSocket heartbeat".into());
        };
        socket.0.send(Message::Pong(payload)).await?;
    }
    socket.send(77, Intent::Ping { client_ms: 2 }).await?;
    let Some(Event::Request(sender, frame, at)) = rx.recv().await else {
        return Err("a responsive socket was evicted".into());
    };
    assert_eq!((sender, frame.seq), (id, 77));
    assert!(at.duration_since(start) >= Duration::from_secs(40));
    // Do not poll the peer. Neither the automatic pong nor any data can
    // arrive at the server until after it has issued Leave.
    let leave = timeout(Duration::from_secs(31), rx.recv()).await?;
    assert!(matches!(leave,Some(Event::Leave(who)) if who==id));
    assert!(at.elapsed() >= Duration::from_secs(30));
    assert!(out.stalled());
    // Read the unmasked control frames directly. A WebSocket client would
    // try to flush an automatic Pong into the already closed server end.
    let mut wire = Vec::new();
    timeout(
        Duration::from_secs(2),
        socket.0.get_mut().read_to_end(&mut wire),
    )
    .await??;
    assert_eq!(wire, [0x89, 0, 0x89, 0, 0x88, 0]);
    Ok(())
}

#[tokio::test]
async fn saturated_upgrade_returns_world_full_and_closes_without_waiting_for_mailbox() -> TestResult
{
    let auth = Arc::new(Auth::in_memory());
    let (tx, mut rx) = mpsc::channel(1);
    tx.try_send(Event::Leave(100))?;
    let mut socket = WorldSocket::open(crate::router(auth.clone(), tx)).await?;
    assert_eq!(
        socket.next().await?,
        crate::world_room::rejected(0, "world_full")
    );
    closed(&mut socket).await?;
    assert_eq!(
        auth.accounts
            .runtime
            .rate_limited_total
            .load(Ordering::Relaxed),
        1
    );
    assert!(matches!(rx.try_recv(), Ok(Event::Leave(100))));
    assert!(rx.try_recv().is_err());
    Ok(())
}

#[tokio::test]
async fn full_mailbox_returns_original_sequence_then_accepts_next_or_closes_on_shutdown()
-> TestResult {
    let auth = Arc::new(Auth::in_memory());
    let (tx, mut rx) = mpsc::channel(1);
    let mut socket = WorldSocket::open(crate::router(auth.clone(), tx.clone())).await?;
    let Some(Event::Connect(id, out, None)) = rx.recv().await else {
        return Err("missing upgrade".into());
    };
    tx.try_send(Event::Leave(100))?;
    socket
        .rejected(17, Intent::Ping { client_ms: 9 }, "rate_limited")
        .await?;
    assert_eq!(
        auth.accounts
            .runtime
            .rate_limited_total
            .load(Ordering::Relaxed),
        1
    );
    assert!(matches!(rx.try_recv(), Ok(Event::Leave(100))));
    socket.send(18, Intent::Ping { client_ms: 15 }).await?;
    let Some(Event::Request(sender, frame, _)) = rx.recv().await else {
        return Err("lost frame after transient pressure".into());
    };
    assert_eq!((sender, frame.seq), (id, 18));
    rx.close();
    socket.send(19, Intent::Ping { client_ms: 18 }).await?;
    closed(&mut socket).await?;
    assert!(out.stalled());
    Ok(())
}

#[tokio::test]
async fn terminal_admission_rejection_survives_sender_drop() -> TestResult {
    let (tx, mut rx) = mpsc::channel(1);
    let mut socket = WorldSocket::open(crate::router(Arc::new(Auth::in_memory()), tx)).await?;
    let Some(Event::Connect(_, out, _)) = rx.recv().await else {
        return Err("missing upgrade".into());
    };
    let frame = crate::world_room::rejected(0, "world_full");
    assert!(out.try_send(frame.clone()).is_ok());
    drop(out);
    assert_eq!(socket.next().await?, frame);
    closed(&mut socket).await
}

#[tokio::test(start_paused = true)]
async fn unresponsive_transport_times_out_during_a_reliable_write_and_releases_the_seat()
-> TestResult {
    let (tx, mut rx) = mpsc::channel(1);
    let _socket = WorldSocket::open(crate::router(Arc::new(Auth::in_memory()), tx)).await?;
    let Some(Event::Connect(id, out, _)) = rx.recv().await else {
        return Err("missing upgrade".into());
    };
    // Drive the duplex socket above its 8 KiB write capacity without polling the reader.
    for seq in 1..=16 {
        assert!(
            out.try_send(crate::world_room::rejected(seq, &"r".repeat(1024)))
                .is_ok()
        );
    }
    let leave = timeout(Duration::from_secs(3), rx.recv()).await?;
    assert!(matches!(leave, Some(Event::Leave(socket)) if socket == id));
    assert!(out.stalled());
    Ok(())
}

#[tokio::test]
async fn invalid_outbound_world_frame_is_never_transmitted() -> TestResult {
    let mut source = WorldSocket::open(routes()).await?;
    source.send(1, join_intent("Mira")).await?;
    let mut invalid = source.next().await?;
    let Reply::Welcome { version, .. } = &mut invalid else {
        return Err("expected welcome".into());
    };
    *version = 0;
    let (tx, mut rx) = mpsc::channel(1);
    let mut socket = WorldSocket::open(crate::router(Arc::new(Auth::in_memory()), tx)).await?;
    let Some(Event::Connect(_, out, _)) = rx.recv().await else {
        return Err("missing upgrade".into());
    };
    assert!(out.try_send(invalid).is_ok());
    closed(&mut socket).await
}
