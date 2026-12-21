//! The development encounter socket also participates in the shutdown barrier.
use super::*;
use crate::{auth_http::Auth, room::Event};
use std::sync::Arc;
use tokio::{
    sync::mpsc,
    time::{Duration, timeout},
};

fn app(tx: mpsc::Sender<Event>) -> Router {
    Router::new()
        .route("/ws", axum::routing::get(crate::upgrade))
        .with_state((tx, Arc::new(Auth::in_memory())))
}

type Client = WebSocketStream<DuplexStream>;
type Connected = (
    Client,
    mpsc::Receiver<Event>,
    u64,
    mpsc::Sender<ServerEnvelope>,
);

async fn connect() -> Result<Connected, Box<dyn std::error::Error>> {
    let (tx, mut rx) = mpsc::channel(2);
    let (socket, _) = client_async("ws://localhost/ws", client_for(app(tx))).await?;
    let Some(Event::Connect(id, out)) = timeout(Duration::from_secs(2), rx.recv()).await? else {
        return Err("missing legacy connection".into());
    };
    Ok((socket, rx, id, out))
}

async fn released(mut rx: mpsc::Receiver<Event>, id: u64) -> TestResult {
    let leave = timeout(Duration::from_secs(2), rx.recv()).await?;
    assert!(matches!(leave, Some(Event::Leave(who)) if who == id));
    // The test listener still owns a router with its own mailbox handle.
    rx.close();
    assert!(rx.recv().await.is_none());
    Ok(())
}

#[tokio::test]
async fn closing_a_legacy_socket_releases_exactly_one_room_seat() -> TestResult {
    let (mut client, rx, id, out) = connect().await?;
    client.close(None).await?;
    released(rx, id).await?;
    assert!(out.is_closed());
    let room = crate::room::spawn();
    let (out, mut replies) = mpsc::channel(1);
    room.send(Event::Connect(99, out)).await?;
    room.send(Event::Leave(99)).await?;
    assert!(
        timeout(Duration::from_secs(2), replies.recv())
            .await?
            .is_none()
    );
    Ok(())
}

#[tokio::test]
async fn unavailable_room_closes_an_upgrade_and_a_pending_request() -> TestResult {
    let (tx, rx) = mpsc::channel(1);
    drop(rx);
    let (mut socket, _) = client_async("ws://localhost/ws", client_for(app(tx))).await?;
    let closed = timeout(Duration::from_secs(2), socket.next()).await?;
    assert_eq!(closed.ok_or("no close frame")??, Message::Close(None));
    let (mut socket, mut rx, _, out) = connect().await?;
    rx.close();
    let request = ClientEnvelope {
        version: PROTOCOL_VERSION,
        seq: 1,
        intent: ClientIntent::Ping { client_ms: 4 },
    };
    socket
        .send(Message::Binary(encode_client(&request)?.into()))
        .await?;
    timeout(Duration::from_secs(2), out.closed()).await?;
    Ok(())
}

#[tokio::test]
async fn malformed_welcome_and_interrupted_transport_write_release_legacy_seats() -> TestResult {
    let (_client, rx, id, out) = connect().await?;
    out.send(ServerEnvelope::Welcome {
        version: 0,
        unit_id: kernel::UnitId(1),
        snapshot: sim_core::snapshot_world(&mut sim_core::spawn_starter_world()),
    })
    .await?;
    released(rx, id).await?;
    let (mut client, rx, id, out) = connect().await?;
    out.send(ServerEnvelope::Rejected {
        seq: 13,
        reason: "x".repeat(32_768),
    })
    .await?;
    // The transport can only buffer 8192 bytes. Drop the peer in mid-write.
    let header = timeout(Duration::from_secs(2), client.get_mut().read_u8()).await??;
    assert_eq!(header, 0x82);
    drop(client);
    released(rx, id).await
}
