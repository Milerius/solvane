//! Headless authoritative starter zone and binary WebSocket transport.

mod accounts;
mod antibot;
mod aoi;
mod auth_http;
mod content_reload;
mod delivery;
mod delta;
mod http_cache;
mod limits;
mod luau_host;
mod quests;
mod quota;
mod room;
mod sharding;
mod shutdown;
mod webtransport;
mod world_room;
mod world_ws;

use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};

use axum::{
    Json, Router,
    extract::{
        State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    middleware,
    response::Response,
    routing::get,
};
use proto::{PROTOCOL_VERSION, ServerEnvelope, decode_client, encode_server};
use room::{Event, Mailbox};
use serde_json::{Value, json};
use tokio::{net::TcpListener, sync::mpsc};

fn main() -> std::io::Result<()> {
    if std::env::args_os()
        .nth(1)
        .is_some_and(|s| s == "--luau-worker")
    {
        return luau_host::child();
    }
    serve()
}

#[tokio::main]
async fn serve() -> std::io::Result<()> {
    // Validate the same bind address that will be handed to the listener.
    let bind = std::env::var("BIND_ADDR");
    let addr = match &bind {
        Ok(addr) => addr.as_str(),
        Err(std::env::VarError::NotPresent) => "127.0.0.1:4200",
        Err(std::env::VarError::NotUnicode(_)) => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "invalid BIND_ADDR",
            ));
        }
    };
    let mut auth = auth_http::Auth::from_env(addr).await?;
    let listener = TcpListener::bind(addr).await?;
    let wt = webtransport::Listener::bind(&mut auth, listener.local_addr()?).await?;
    let auth = Arc::new(auth);
    if !auth.production() {
        auth.accounts.content.watch(
            auth.accounts.db.clone(),
            auth.accounts.runtime.sockets.register(),
        );
    }
    let room = world_room::recover(auth.accounts.clone(), !auth.production()).await?;
    if let Some(server) = wt {
        server.spawn(auth.clone(), room.clone());
    }
    shutdown::serve(listener, auth, room).await
}

#[cfg(test)]
fn routes() -> Router {
    routes_with_auth(Arc::new(auth_http::Auth::in_memory()))
}

#[cfg(test)]
fn routes_with_auth(auth: Arc<auth_http::Auth>) -> Router {
    let world = world_room::spawn(auth.accounts.clone(), !auth.production());
    router(auth, world)
}

fn router(auth: Arc<auth_http::Auth>, world: world_room::Mailbox) -> Router {
    Router::new()
        .route("/health", get(health).with_state(auth.accounts.clone()))
        .route(
            "/api/transport",
            get(webtransport::discovery).with_state(auth.accounts.clone()),
        )
        .route("/ws", get(upgrade))
        .route(
            "/ws/world",
            get(world_ws::upgrade).with_state((world.clone(), auth.clone())),
        )
        .with_state((room::spawn(), auth.clone()))
        .merge(auth_http::routes(auth.clone(), world))
        .fallback_service(http_cache::assets("dist"))
        .layer(middleware::from_fn_with_state(auth, limits::admit))
        .layer(middleware::from_fn(http_cache::policy))
}

async fn health(State(accounts): State<accounts::Accounts>) -> Json<Value> {
    let metrics = accounts.db.metrics();
    let state = &accounts.runtime;
    let draining = state.draining.load(Ordering::Acquire);
    // A public counter that moves with a detector is an oracle for tuning a
    // bot. Production keeps the fields and logs the values for its operators.
    let private = |value: u64| {
        if accounts.deployment.production {
            0
        } else {
            value
        }
    };
    Json(json!({
        "status": if draining {"draining"} else {"ok"}, "protocol": PROTOCOL_VERSION,
        "draining": draining,
        "region": accounts.deployment.region.name(),
        "partition_status": accounts.deployment.status(accounts.deployment.region.realm(),draining),
        "transport_endpoint": accounts.deployment.endpoint(accounts.deployment.region.realm()),
        "protocol_version":proto::WORLD_PROTOCOL_VERSION,
        "content_version":accounts.content.current().rules.version(),
        "field_shards": accounts.runtime.field_shards.load(Ordering::Relaxed),
        "dungeon_shards": accounts.runtime.dungeon_shards.load(Ordering::Relaxed),
        "shard_handoffs": accounts.runtime.shard_handoffs.load(Ordering::Relaxed),
        "luau_enabled": accounts.content.host.metrics.enabled.load(Ordering::Acquire),
        "luau_watchdog_us": accounts.content.host.metrics.watchdog_us.load(Ordering::Relaxed),
        "luau_last_us": accounts.content.host.metrics.last_us.load(Ordering::Relaxed),
        "luau_p50_us": accounts.content.host.metrics.median_us(),
        "luau_calls": accounts.content.host.metrics.calls.load(Ordering::Relaxed),
        "luau_faults": accounts.content.host.metrics.faults.load(Ordering::Relaxed),
        "rate_limited_total": state.rate_limited_total.load(Ordering::Relaxed),
        "shadow_muted_total": private(state.shadow_muted_total.load(Ordering::Relaxed)),
        "bot_score": private(state.antibot.highest().into()),
        "antibot_audited": private(state.antibot.audited.load(Ordering::Relaxed)),
        "antibot_throttled": private(state.antibot.throttled.load(Ordering::Relaxed)),
        "db": {
            "queued_writes": accounts.queued_writes(),
            "batches_committed": metrics.total_batches,
            "last_commit_us": metrics.last_commit_us,
        }
    }))
}

async fn upgrade(
    State((room, auth)): State<(Mailbox, Arc<auth_http::Auth>)>,
    ws: WebSocketUpgrade,
) -> Response {
    use axum::response::IntoResponse;
    if auth.production() {
        return axum::http::StatusCode::FORBIDDEN.into_response();
    }
    let mut stop = auth.accounts.runtime.sockets.register();
    ws.max_message_size(4096)
        .max_frame_size(4096)
        .on_upgrade(move |mut socket| async move {
            tokio::select! {
                _ = stop.wait_for(|done| *done) => {},
                () = connection(&mut socket,room) => {},
            }
            let _ = tokio::time::timeout(delivery::STALL, socket.send(Message::Close(None))).await;
        })
}

async fn connection(socket: &mut WebSocket, room: Mailbox) {
    static NEXT_ID: AtomicU64 = AtomicU64::new(1);
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let (tx, mut replies) = mpsc::channel(32);
    if room.send(Event::Connect(id, tx)).await.is_err() {
        return;
    }

    loop {
        let reply = tokio::select! {
            reply = replies.recv() => match reply { Some(frame) => frame, None => break },
            incoming = socket.recv() => {
                let Some(Ok(message)) = incoming else { break };
                match message {
                    Message::Binary(bytes) => match decode_client(&bytes) {
                        Ok(request) => {
                            if room.send(Event::Request(id, request)).await.is_err() {
                                break;
                            }
                            continue;
                        }
                        Err(_) => invalid_frame(),
                    },
                    Message::Text(_) => invalid_frame(),
                    Message::Ping(_) | Message::Pong(_) => continue,
                    Message::Close(_) => break,
                }
            }
        };
        let Ok(bytes) = encode_server(&reply) else {
            break;
        };
        if !matches!(
            tokio::time::timeout(delivery::STALL, socket.send(Message::Binary(bytes.into()))).await,
            Ok(Ok(()))
        ) {
            break;
        }
    }
    let _ = room.send(Event::Leave(id)).await;
}

fn invalid_frame() -> ServerEnvelope {
    ServerEnvelope::Rejected {
        seq: 0,
        reason: "bad_frame".into(),
    }
}

#[cfg(test)]
mod tests;
