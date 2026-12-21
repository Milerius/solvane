//! Browser hints may select signed facts. They never create new identity facts.

use super::{Auth, Failure, INVALID_SESSION, bearer, store_error};
use auth::privy::{PROVIDERS, VerifiedPrivy, wallet};
use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{sync::Arc, time::SystemTime};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Exchange {
    access_token: String,
    identity_token: Option<String>,
    provider: Option<String>,
    wallet_address: Option<String>,
    guest_upgrade: Option<bool>,
}

pub(super) fn linked_wallet(identities: &[server_db::Identity]) -> Option<&str> {
    identities.iter().find_map(|i| i.wallet_address.as_deref())
}

pub(super) async fn providers(
    State(auth): State<Arc<Auth>>,
    headers: HeaderMap,
) -> Result<Response, Failure> {
    if !headers.contains_key(header::AUTHORIZATION) {
        return auth
            .providers
            .get(|| provider_data(&auth, &[]))
            .map(crate::http_cache::Cached::anonymous)
            .map_err(|status| (status, "invalid_providers"));
    }
    let account = auth.verify(bearer(&headers)?).await?;
    let identities = auth
        .accounts
        .db
        .identities(account.id)
        .await
        .map_err(store_error)?;
    Ok(Json(provider_data(&auth, &identities)).into_response())
}

fn provider_data(auth: &Auth, identities: &[server_db::Identity]) -> Value {
    let enabled = auth.privy.is_some();
    let mut meta = json!({
        "providers": PROVIDERS,
        "password": true, "guest": true, "privy": enabled, "wallet": enabled,
        "privy_enabled": enabled, "privy_app_id": auth.privy.as_ref().map(|p| &p.app),
        "dev_mode": !auth.production(), "identities": identities,
        "wallet_address": linked_wallet(identities),
    });
    for name in PROVIDERS {
        meta[name] = json!(enabled);
    }
    meta
}

impl Exchange {
    fn check_hints(&self, verified: &VerifiedPrivy) -> Result<(), Failure> {
        if let Some(hint) = self.provider.as_deref()
            && hint != "privy"
            && !verified.social().iter().any(|(name, _)| *name == hint)
        {
            return Err((StatusCode::BAD_REQUEST, "unverified_provider"));
        }
        if let Some(hint) = &self.wallet_address {
            let canonical = wallet(hint).ok_or((StatusCode::BAD_REQUEST, "invalid_wallet"))?;
            if verified.wallet() != Some(&canonical) {
                return Err((StatusCode::BAD_REQUEST, "unverified_wallet"));
            }
        }
        Ok(())
    }
}

pub(super) async fn login(
    State(auth): State<Arc<Auth>>,
    headers: HeaderMap,
    payload: Result<Json<Exchange>, JsonRejection>,
) -> Result<Response, Failure> {
    exchange(auth, &headers, payload, false).await
}

pub(super) async fn link(
    State(auth): State<Arc<Auth>>,
    headers: HeaderMap,
    payload: Result<Json<Exchange>, JsonRejection>,
) -> Result<Response, Failure> {
    exchange(auth, &headers, payload, true).await
}

async fn exchange(
    auth: Arc<Auth>,
    headers: &HeaderMap,
    payload: Result<Json<Exchange>, JsonRejection>,
    link: bool,
) -> Result<Response, Failure> {
    let Json(input) = payload.map_err(|_| (StatusCode::BAD_REQUEST, "invalid_privy_request"))?;
    let authenticated =
        link || input.guest_upgrade == Some(true) || headers.contains_key(header::AUTHORIZATION);
    let token = authenticated.then(|| bearer(headers)).transpose()?;
    if let Some(token) = token {
        auth.verify(token).await?;
    }
    let verifier = auth
        .privy
        .as_ref()
        .ok_or((StatusCode::SERVICE_UNAVAILABLE, "privy_disabled"))?;
    let proof = verifier
        .verify(&input.access_token, input.identity_token.as_deref())
        .await?;
    if let Err(delay) = auth.accounts.runtime.privy(&proof) {
        return Ok(auth.accounts.runtime.retry(delay));
    }
    input.check_hints(&proof)?;
    // Acquire the stripe after network I/O and recheck in the writer savepoint.
    let session = if let Some(token) = token {
        Some(auth.write_session(token).await?)
    } else {
        None
    };
    let target = match &session {
        Some((a, _)) if link || a.is_guest() && input.guest_upgrade != Some(false) => {
            Some((a.id, a.session_epoch))
        }
        _ if input.guest_upgrade == Some(true) => return Err(INVALID_SESSION),
        _ => None,
    };
    let now_ms = super::timestamp_ms(SystemTime::now())?;
    let owner = auth
        .accounts
        .write(auth.accounts.db.privy_account(proof, target, now_ms))
        .await
        .map_err(store_error)?;
    auth.issue_for(owner).await.map(IntoResponse::into_response)
}
