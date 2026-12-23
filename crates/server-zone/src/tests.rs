//! Exercise the production HTTP router, upgrade and WebSocket codec without binding a port.

mod legacy;
mod tactics;
mod transport;
mod travel;
mod world;
pub(crate) use tactics::{choose, public_units};

use super::routes;
use axum::{Router, serve::Listener};
use futures_util::{SinkExt, StreamExt};
use i18n::Locale;
use kernel::{CharId, ClassId, RegionId, SurfaceKind};
use proto::{
    ClientEnvelope, ClientIntent, PROTOCOL_VERSION, ServerEnvelope, WORLD_PROTOCOL_VERSION,
    WorldClientEnvelope, WorldClientIntent as Intent, WorldServerEnvelope as Reply, decode_server,
    decode_world_server, encode_client, encode_world_client,
};
use sim_core::{SPAWN_POS, WorldPeerState};
use tokio::io::{AsyncReadExt, AsyncWriteExt, DuplexStream, duplex};
use tokio_tungstenite::{WebSocketStream, client_async, tungstenite::Message};

type TestResult = Result<(), Box<dyn std::error::Error>>;

struct Loopback(Option<DuplexStream>);

impl Listener for Loopback {
    type Io = DuplexStream;
    type Addr = ();

    async fn accept(&mut self) -> (Self::Io, ()) {
        match self.0.take() {
            Some(io) => (io, ()),
            None => std::future::pending().await,
        }
    }

    fn local_addr(&self) -> std::io::Result<()> {
        Ok(())
    }
}

fn client() -> DuplexStream {
    client_for(routes())
}

pub(super) fn client_for(app: Router) -> DuplexStream {
    let (client, server) = duplex(8192);
    tokio::spawn(async move { axum::serve(Loopback(Some(server)), app).await });
    client
}

#[tokio::test]
async fn health_reports_wire_version() -> TestResult {
    let mut stream = client();
    stream
        .write_all(b"GET /health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
        .await?;
    let mut response = String::new();
    stream.read_to_string(&mut response).await?;
    assert!(response.starts_with("HTTP/1.1 200"));
    let (_, body) = response.split_once("\r\n\r\n").ok_or("missing body")?;
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(body)?,
        serde_json::json!({
            "status": "ok",
            "protocol": PROTOCOL_VERSION,
            "region": "eu-west",
            "partition_status": "active",
            "transport_endpoint": "/ws/world",
            "protocol_version": 16,
            "draining": false,
            "content_version": 1,
            "field_shards": 0,
            "dungeon_shards": 0,
            "shard_handoffs": 0,
            "luau_enabled": false,
            "luau_watchdog_us": 0,
            "luau_calls": 0,
            "luau_last_us": 0,
            "luau_p50_us": null,
            "luau_faults": 0,
            "rate_limited_total": 0,
            "shadow_muted_total": 0,
            "bot_score": 0,
            "antibot_audited": 0,
            "antibot_throttled": 0,
            "db": {"queued_writes": 0, "batches_committed": 0, "last_commit_us": 0}
        })
    );
    Ok(())
}

#[tokio::test]
async fn binary_upgrade_rejects_malformed_frames_and_accepts_join() -> TestResult {
    let (mut socket, _) = client_async("ws://localhost/ws", client()).await?;
    socket.send(Message::Pong(vec![0].into())).await?;
    socket.send(Message::Ping(vec![1].into())).await?;
    assert_eq!(
        socket.next().await.ok_or("no pong")??,
        Message::Pong(vec![1].into())
    );
    socket.send(Message::Text("bad".into())).await?;
    let first = socket.next().await.ok_or("no rejection")??;
    assert!(
        matches!(decode_server(&first.into_data())?, ServerEnvelope::Rejected{seq:0,reason} if reason=="bad_frame")
    );
    socket.send(Message::Binary(vec![0xff].into())).await?;
    let Some(Ok(Message::Binary(bytes))) = socket.next().await else {
        panic!("expected rejection")
    };
    assert!(matches!(
        decode_server(&bytes)?,
        ServerEnvelope::Rejected { seq: 0, .. }
    ));
    let bytes = encode_client(&ClientEnvelope {
        version: PROTOCOL_VERSION,
        seq: 1,
        intent: ClientIntent::Join {
            hero_name: "Mira".into(),
            locale: Locale::Fr,
        },
    })?;
    socket.send(Message::Binary(bytes.into())).await?;
    let Some(Ok(Message::Binary(bytes))) = socket.next().await else {
        panic!("expected binary reply")
    };
    let ServerEnvelope::Welcome { snapshot, .. } = decode_server(&bytes)? else {
        panic!("expected welcome")
    };
    assert_eq!(snapshot.units[0].name, "Mira");
    socket.close(None).await?;
    Ok(())
}

struct WorldSocket(WebSocketStream<DuplexStream>);

// Browser runtimes process control frames outside the game's binary decoder.
// Flush Tungstenite's automatic pong while keeping the original read deadline.
pub(crate) async fn world_reply(
    socket: &mut WebSocketStream<DuplexStream>,
    seconds: u64,
) -> Result<Reply, Box<dyn std::error::Error>> {
    tokio::time::timeout(std::time::Duration::from_secs(seconds), async {
        loop {
            match socket.next().await.ok_or("socket closed")?? {
                Message::Ping(_) => socket.flush().await?,
                Message::Binary(bytes) => return Ok(decode_world_server(&bytes)?),
                _ => return Err("expected binary reply".into()),
            }
        }
    })
    .await?
}

impl WorldSocket {
    async fn open(app: Router) -> Result<Self, Box<dyn std::error::Error>> {
        let (socket, _) = client_async("ws://localhost/ws/world", client_for(app)).await?;
        Ok(Self(socket))
    }

    async fn send(&mut self, seq: u64, intent: Intent) -> TestResult {
        let frame = WorldClientEnvelope {
            version: WORLD_PROTOCOL_VERSION,
            seq,
            intent,
        };
        let bytes = encode_world_client(&frame)?;
        self.0.send(Message::Binary(bytes.into())).await?;
        Ok(())
    }

    async fn next(&mut self) -> Result<Reply, Box<dyn std::error::Error>> {
        world_reply(&mut self.0, 2).await
    }

    async fn join(
        &mut self,
        name: &str,
    ) -> Result<(CharId, Vec<WorldPeerState>), Box<dyn std::error::Error>> {
        self.send(1, join_intent(name)).await?;
        let Reply::Welcome {
            version: WORLD_PROTOCOL_VERSION,
            region: RegionId::Valdoria,
            equipment,
            char_id,
            players,
            ..
        } = self.next().await?
        else {
            return Err("expected welcome".into());
        };
        let me = players
            .iter()
            .find(|p| p.char_id == char_id)
            .ok_or("missing character")?;
        assert_eq!(me.pos, SPAWN_POS);
        assert_eq!(equipment, [1, 1, 0, 0]);
        assert_eq!(me.equipment, equipment);
        assert_eq!(me.name, name.trim());
        Ok((char_id, players))
    }

    async fn snapshot(
        &mut self,
        seq: u64,
    ) -> Result<(u64, Vec<WorldPeerState>), Box<dyn std::error::Error>> {
        let Reply::Snapshot {
            last_seq,
            tick,
            players,
            ..
        } = self.next().await?
        else {
            return Err("expected snapshot".into());
        };
        assert_eq!(last_seq, seq);
        Ok((tick, players))
    }
}

/// Where the first mainland pack starts its patrol.
pub(crate) fn first_pack() -> kernel::WorldPos {
    sim_core::CombatRoom::default().mobs()[0].pos
}

/// Ready mask of a hero who has gathered nothing on the mainland.
pub(crate) fn mainland_sites() -> u64 {
    sim_core::HARVEST_NODES
        .iter()
        .fold(0, |mask, n| mask | 1 << n.id)
}

fn join_intent(name: &str) -> Intent {
    Intent::Join {
        name: name.into(),
        class: ClassId::AEGISWARDEN,
        appearance: [0; 12],
        equipment: None,
        locale: Locale::Ja,
    }
}

impl WorldSocket {
    async fn move_to(&mut self, seq: u64, pos: kernel::WorldPos) -> TestResult {
        self.send(
            seq,
            Intent::MoveTo {
                x_mm: pos.x_mm,
                z_mm: pos.z_mm,
            },
        )
        .await
    }

    /// Walk there and return the snapshot in which the hero stands still.
    async fn arrive(
        &mut self,
        seq: u64,
        pos: kernel::WorldPos,
    ) -> Result<Vec<WorldPeerState>, Box<dyn std::error::Error>> {
        self.move_to(seq, pos).await?;
        for _ in 0..3000 {
            let (_, players) = self.snapshot(seq).await?;
            if !players[0].moving {
                return Ok(players);
            }
        }
        Err("still walking".into())
    }

    async fn rejected(&mut self, seq: u64, intent: Intent, key: &str) -> TestResult {
        self.send(seq, intent).await?;
        assert_eq!(
            self.next().await?,
            Reply::Rejected {
                seq,
                reason: key.into()
            }
        );
        Ok(())
    }

    async fn ride_snapshot(
        &mut self,
        seq: u64,
    ) -> Result<(WorldPeerState, proto::SkiffSnapshot), Box<dyn std::error::Error>> {
        let Reply::Snapshot {
            last_seq,
            mut players,
            skiff,
            ..
        } = self.next().await?
        else {
            return Err("missing skiff snapshot".into());
        };
        assert_eq!(last_seq, seq);
        assert_eq!(players.len(), 1);
        Ok((players.remove(0), skiff))
    }
}
