//! WebTransport commands reuse the same authenticated HTTP reducers and quotas.
use super::{Auth, characters, chat, workshop};
use crate::{
    webtransport::wire::{CHAT, CRAFT, HISTORY, QUEST},
    world_room::Mailbox,
};
use axum::{
    Json,
    extract::State,
    http::{HeaderMap, header::AUTHORIZATION},
};
use std::sync::Arc;

pub(crate) async fn dispatch(
    auth: &Arc<Auth>,
    world: &Mailbox,
    token: &str,
    tag: u8,
    data: &[u8],
) -> Result<(u16, Vec<u8>), ()> {
    let mut headers = HeaderMap::new();
    headers.insert(
        AUTHORIZATION,
        format!("Bearer {token}").parse().map_err(|_| ())?,
    );
    let account = auth.claims(token).map_err(|_| ())?.account_id;
    if !auth
        .accounts
        .runtime
        .ordered(account, tag == CHAT, tag == HISTORY)
    {
        return Ok((429, b"rate_limited".to_vec()));
    }
    let state = State((auth.clone(), world.clone()));
    let body = || serde_json::from_slice(data).map(Json).map_err(|_| ());
    let result = match tag {
        CHAT => chat::send_chat(state, headers, Ok(body()?)).await,
        CRAFT => workshop::order(state, headers, Ok(body()?)).await,
        QUEST => characters::complete_quest(state, headers, Ok(body()?)).await,
        HISTORY if data.is_empty() => chat::read_chat(state, headers)
            .await
            .map(|Json(rows)| Json(serde_json::Value::Array(rows.into()))),
        _ => return Err(()),
    };
    match result {
        Ok(Json(value)) => Ok((200, serde_json::to_vec(&value).map_err(|_| ())?)),
        Err((code, reason)) => Ok((code.as_u16(), reason.as_bytes().to_vec())),
    }
}
