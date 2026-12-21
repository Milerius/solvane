//! Development-only bot controls and a bounded room population query.
use super::{Auth, Crowd, Event, Failure, Mailbox};
use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    http::StatusCode,
    routing::get,
};
use serde_json::{Value, json};
use std::sync::Arc;

pub(super) fn bot_routes(auth: &Auth, room: Mailbox) -> Router<Arc<Auth>> {
    if auth.production() {
        let forbidden = || async { (StatusCode::FORBIDDEN, "bots_disabled") };
        Router::new().route("/api/bots", get(forbidden).post(forbidden))
    } else {
        Router::new().route("/api/bots", get(bots).post(set_bots).with_state(room))
    }
}

pub(super) async fn crowd(room: &Mailbox, count: Option<usize>) -> Result<Crowd, Failure> {
    let unavailable = (StatusCode::SERVICE_UNAVAILABLE, "world_unavailable");
    let (reply, result) = tokio::sync::oneshot::channel();
    room.try_send(Event::Bots(count, reply))
        .map_err(|_| unavailable)?;
    result.await.map_err(|_| unavailable)
}

async fn bots(State(room): State<Mailbox>) -> Result<Json<Value>, Failure> {
    let status = crowd(&room, None).await?;
    Ok(Json(json!({
        "count": status.count,
        "total_online": status.total_online,
        "server_tick_us": status.server_tick_us,
    })))
}

async fn set_bots(
    State(room): State<Mailbox>,
    payload: Result<Json<Value>, JsonRejection>,
) -> Result<Json<Value>, Failure> {
    let invalid = (StatusCode::BAD_REQUEST, "invalid_bot_count");
    let Json(body) = payload.map_err(|_| invalid)?;
    let count = body["count"]
        .as_u64()
        .and_then(|n| usize::try_from(n).ok())
        .filter(|&n| n <= sim_core::MAX_BOTS)
        .ok_or(invalid)?;
    let status = crowd(&room, Some(count)).await?;
    Ok(Json(
        json!({"count": status.count, "total_online": status.total_online}),
    ))
}
