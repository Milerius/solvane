//! Public realm directory and atomic roster selection.

use super::{Auth, Failure, bearer, crowd, session, store_error};
use crate::world_room::{Crowd, Mailbox};
use auth::{Account, REALMS, StoreError, find_realm};
use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode},
};
use serde_json::{Value, json};
use std::sync::Arc;

pub(super) async fn directory(
    State((auth, world)): State<(Arc<Auth>, Mailbox)>,
    headers: HeaderMap,
) -> Result<Json<Value>, Failure> {
    let live = crowd(&world, None).await?;
    let deployment = &auth.accounts.deployment;
    let draining = auth
        .accounts
        .runtime
        .draining
        .load(std::sync::atomic::Ordering::Acquire);
    if let Ok(token) = bearer(&headers) {
        Ok(listing(
            deployment,
            draining,
            &live,
            Some(&auth.verify(token).await?),
        ))
    } else {
        Ok(listing(deployment, draining, &live, None))
    }
}

fn listing(
    deployment: &crate::sharding::Deployment,
    draining: bool,
    live: &Crowd,
    account: Option<&Account>,
) -> Json<Value> {
    let selected = account
        .and_then(|a| a.preferred_realm.as_deref())
        .unwrap_or(deployment.region.realm());
    let realms = REALMS.map(|realm| {
        let count = live
            .online_by_realm
            .get(realm.id)
            .copied()
            .unwrap_or_default();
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
    Json(json!({"realms": realms, "selected_realm": selected}))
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
