//! Local shortcut past the stall milestones. Production always refuses it.
use super::{Auth, Failure, spells::build_json, store_error};
use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode},
};
use kernel::CharId;
use serde_json::{Value, json};
use std::sync::Arc;

pub(super) async fn unlock(
    State(auth): State<Arc<Auth>>,
    headers: HeaderMap,
    payload: Result<Json<Value>, JsonRejection>,
) -> Result<Json<Value>, Failure> {
    if auth.production() {
        return Err((StatusCode::FORBIDDEN, "mounts_disabled"));
    }
    let invalid = (StatusCode::BAD_REQUEST, "invalid_char_id");
    let (account, _guard, body) = auth.edit(&headers, payload, invalid).await?;
    let id = CharId(body["char_id"].as_u64().ok_or(invalid)?);
    let db = &auth.accounts.db;
    auth.accounts
        .write(db.unlock_mounts(account.id, id))
        .await
        .map_err(store_error)?;
    let hero = db.build(account.id, id).await.map_err(store_error)?;
    Ok(Json(json!({ "character": build_json(&hero) })))
}
