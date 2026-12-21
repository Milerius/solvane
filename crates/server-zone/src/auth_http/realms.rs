//! Public realm directory and atomic roster selection.

use super::{Auth, Failure, bearer, crowd, session, store_error};
use crate::http_cache::{Cached, Current};
use crate::world_room::Mailbox;
use auth::{Account, REALMS, StoreError, find_realm};
use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
};
use serde_json::{Value, json};
use std::sync::Arc;

type Counts = [u16; REALMS.len()];

pub(super) type Directory = Current<(Counts, bool)>;

pub(super) async fn directory(
    State((auth, world)): State<(Arc<Auth>, Mailbox)>,
    headers: HeaderMap,
) -> Result<Response, Failure> {
    let live = crowd(&world, None).await?;
    let deployment = &auth.accounts.deployment;
    let draining = auth
        .accounts
        .runtime
        .draining
        .load(std::sync::atomic::Ordering::Acquire);
    let counts = REALMS.map(|r| live.online_by_realm.get(r.id).copied().unwrap_or_default());
    if let Ok(token) = bearer(&headers) {
        let account = auth.verify(token).await?;
        return Ok(Json(listing(deployment, draining, counts, Some(&account))).into_response());
    }
    auth.directory
        .get((counts, draining), || {
            listing(deployment, draining, counts, None)
        })
        .map(Cached::anonymous)
        .map_err(|_| super::UNAVAILABLE)
}

fn listing(
    deployment: &crate::sharding::Deployment,
    draining: bool,
    counts: Counts,
    account: Option<&Account>,
) -> Value {
    let selected = account
        .and_then(|a| a.preferred_realm.as_deref())
        .unwrap_or(deployment.region.realm());
    let realms: [Value; REALMS.len()] = std::array::from_fn(|i| {
        let count = counts[i];
        let realm = REALMS[i];
        let population = match count {
            0..=31 => "low",
            32..=79 => "medium",
            _ => "high",
        };
        let owned = account.map_or(0, |a| {
            a.characters
                .iter()
                .filter(|hero| hero.realm_id == realm.id)
                .count()
        });
        let mut row = json!(realm);
        let home = crate::sharding::Region::of(realm.id).unwrap_or_default();
        row["region_label"] = json!(realm.region);
        row["region"] = json!(home.name());
        row["recommended"] = json!(home == deployment.region);
        row["partition_status"] = json!(deployment.status(realm.id, draining));
        row["transport_endpoint"] = json!(deployment.endpoint(realm.id));
        row["ws_fallback"] = json!(deployment.hosts(realm.id).then_some("/ws/world"));
        if draining || !deployment.hosts(realm.id) {
            row["status"] = json!("unavailable");
        }
        row["online_count"] = json!(count);
        row["population"] = json!(population);
        row["your_characters"] = json!(owned);
        row
    });
    json!({"realms": realms, "selected_realm": selected})
}

pub(super) async fn select(
    State(auth): State<Arc<Auth>>,
    headers: HeaderMap,
    payload: Result<Json<Value>, JsonRejection>,
) -> Result<Json<Value>, Failure> {
    let token = bearer(&headers)?;
    let (account, _guard) = auth.write_session(token).await?;
    let invalid = store_error(StoreError::UnknownRealm);
    let Json(body) = payload.map_err(|_| invalid)?;
    let realm = body["realm_id"]
        .as_str()
        .and_then(find_realm)
        .ok_or(invalid)?;
    if !auth.accounts.deployment.hosts(realm.id) {
        return Err((StatusCode::SERVICE_UNAVAILABLE, "world_unavailable"));
    }
    let create_starter = match body.get("create_starter") {
        None => true,
        Some(Value::Bool(value)) => *value,
        Some(_) => return Err((StatusCode::BAD_REQUEST, "invalid_create_starter")),
    };
    auth.accounts
        .write(
            auth.accounts
                .db
                .select_realm(account.id, realm.id.into(), create_starter),
        )
        .await
        .map_err(store_error)?;
    session(State(auth.clone()), headers).await
}
