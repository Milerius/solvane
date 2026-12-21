//! Password sign-in, guest upgrades and durable logout.

use super::{Auth, Failure, INVALID_SESSION, UNAVAILABLE, bearer, store_error};
use auth::StoreError;
use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
};
use serde_json::{Value, json};
use std::sync::Arc;

pub(super) async fn register(
    State(auth): State<Arc<Auth>>,
    headers: HeaderMap,
    payload: Result<Json<Value>, JsonRejection>,
) -> Result<Json<Value>, Failure> {
    let invalid = (StatusCode::BAD_REQUEST, "invalid_registration");
    let Json(body) = payload.map_err(|_| invalid)?;
    // Registration is public. Only a verified guest may attach an existing roster.
    let guest = if headers.contains_key(axum::http::header::AUTHORIZATION) {
        let token = bearer(&headers)?;
        match auth.write_session(token).await {
            Ok((account, guard)) if account.is_guest() => {
                Some((account.id, account.session_epoch, guard))
            }
            Ok(_) => None,
            Err(error)
                if error == INVALID_SESSION
                    && !auth.production()
                    && auth.claims(token).is_err() =>
            {
                None
            }
            Err(error) => return Err(error),
        }
    } else {
        None
    };
    let username = body["username"]
        .as_str()
        .ok_or(store_error(StoreError::InvalidUsername))?
        .to_owned();
    let password = body["password"]
        .as_str()
        .ok_or(store_error(StoreError::WeakPassword))?
        .to_owned();
    let email = match &body["email"] {
        Value::Null => None,
        Value::String(email) => Some(email.clone()),
        _ => return Err(store_error(StoreError::InvalidEmail)),
    };
    let salt = auth::crypto::random_bytes().ok_or(UNAVAILABLE)?;
    let db = &auth.accounts.db;
    let owner = if let Some(&(id, epoch, _)) = guest.as_ref() {
        auth.accounts
            .write(
                db.for_session(id, epoch)
                    .upgrade_guest(id, username, email, password, salt),
            )
            .await
    } else {
        auth.accounts
            .write(db.register_account(username, email, password, salt))
            .await
    }
    .map_err(store_error)?;
    // Keep the account stripe through issuance so a concurrent logout cannot
    // advance the epoch between the upgrade and the replacement token.
    let response = auth.issue_for(owner).await;
    drop(guest);
    response
}

pub(super) async fn login(
    State(auth): State<Arc<Auth>>,
    payload: Result<Json<Value>, JsonRejection>,
) -> Result<Response, Failure> {
    let invalid = (StatusCode::BAD_REQUEST, "invalid_login");
    let Json(body) = payload.map_err(|_| invalid)?;
    let identifier = body["identifier"].as_str().ok_or(invalid)?;
    let password = body["password"].as_str().ok_or(invalid)?.to_owned();
    if let Err(seconds) = auth.accounts.runtime.login(identifier) {
        return Ok(auth.accounts.runtime.retry(seconds));
    }
    let (id, epoch) = auth
        .accounts
        .db
        .authenticate_session(identifier.into(), password)
        .await
        .map_err(store_error)?;
    // Login is fenced by the epoch read with the password hash, including
    // time spent waiting for a worker or computing the password proof.
    let account = auth.account_at(id, epoch).await?;
    auth.issue(&account).await.map(IntoResponse::into_response)
}

pub(super) async fn logout(
    State(auth): State<Arc<Auth>>,
    headers: HeaderMap,
) -> Result<Json<Value>, Failure> {
    let (account, _guard) = auth.write_session(bearer(&headers)?).await?;
    auth.accounts
        .write(
            auth.accounts
                .db
                .for_session(account.id, account.session_epoch)
                .revoke_sessions(account.id),
        )
        .await
        .map_err(store_error)?;
    Ok(Json(json!({"logged_out": true})))
}

pub(super) async fn reset_password(
    State(auth): State<Arc<Auth>>,
    headers: HeaderMap,
    payload: Result<Json<Value>, JsonRejection>,
) -> Result<Json<Value>, Failure> {
    let (account, _guard) = auth.write_session(bearer(&headers)?).await?;
    let invalid = (StatusCode::BAD_REQUEST, "invalid_password_change");
    let Json(body) = payload.map_err(|_| invalid)?;
    let old = body["current_password"].as_str().ok_or(invalid)?.to_owned();
    let new = body["new_password"].as_str().ok_or(invalid)?.to_owned();
    let salt = auth::crypto::random_bytes().ok_or(UNAVAILABLE)?;
    auth.accounts
        .write(
            auth.accounts
                .db
                .reset_password(account.id, account.session_epoch, old, new, salt),
        )
        .await
        .map_err(store_error)?;
    auth.issue_for(account.id).await
}
