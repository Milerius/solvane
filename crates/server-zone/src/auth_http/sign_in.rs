//! Guest retries and browser-bound Google authorization requests.

use super::{Auth, Failure, INVALID_SESSION, OAUTH_SECS, now, request_id, store_error};
use auth::{
    GoogleAuthRequest, SessionClaims, SessionSigner, build_google_auth_url,
    crypto::base64url_encode, dye_catalog::default_appearance,
};
use axum::{
    Json,
    body::Bytes,
    extract::{Extension, State},
    http::{HeaderMap, StatusCode, header},
    response::{IntoResponse, Response},
};
use kernel::ClassId;
use serde_json::{Value, json};
use std::sync::Arc;

const RETRY_SECS: u64 = 300;
// Keep the automatic starter outside the browser's safe integer range so
// guest and character creation can both use the same client request number.
const STARTER_REQUEST: u64 = u64::MAX;

// Request IDs are account-scoped counters. A guessable number alone must never
// grant a session. Bind retries to the initiating browser with a short-lived
// cookie that is signed separately and cannot be used as a bearer token.
fn retry_guest(signer: &SessionSigner, headers: &HeaderMap, now: u64) -> Option<SessionClaims> {
    let mut proof = None;
    for header in headers.get_all(header::COOKIE) {
        for part in header.to_str().ok()?.split(';') {
            if let Some(value) = part.trim().strip_prefix("guest_retry=")
                && proof.replace(value).is_some()
            {
                return None;
            }
        }
    }
    signer.verify(proof?, now).ok()
}

pub(super) async fn guest(
    State(auth): State<Arc<Auth>>,
    Extension(peer): Extension<crate::limits::Peer>,
    headers: HeaderMap,
    bytes: Bytes,
) -> Result<Response, Failure> {
    let invalid = (StatusCode::BAD_REQUEST, "invalid_guest_request");
    let body: Value = if bytes.is_empty() {
        json!({})
    } else {
        serde_json::from_slice(&bytes).map_err(|_| invalid)?
    };
    if !body.is_object() {
        return Err(invalid);
    }
    let retry = request_id(&body)?.map(|id| auth.sessions.retry_signer(id));
    let now = now()?;
    let session_token = body.get("session_token").filter(|v| !v.is_null());
    let existing = if let Some(token) = session_token {
        let token = token.as_str().ok_or(INVALID_SESSION)?;
        Some(auth.verify(token).await?)
    } else if let Some(claims) = retry
        .as_ref()
        .and_then(|signer| retry_guest(signer, &headers, now))
    {
        match auth.current_account(claims).await {
            Ok(account) => account.is_guest().then_some(account),
            Err(error) if error == INVALID_SESSION => None,
            Err(error) => return Err(error),
        }
    } else {
        None
    };
    let account = if let Some(account) = existing {
        account
    } else {
        // Only a new durable roster costs anything. A retry never lands here.
        if let Err(delay) = auth.accounts.runtime.guest(peer) {
            return Ok(auth.accounts.runtime.retry(delay));
        }
        let (id, _) = auth
            .accounts
            .write(auth.accounts.db.create_guest_in_realm(
                auth.accounts.deployment.region.realm(),
                STARTER_REQUEST,
                "Guest".into(),
                default_appearance(ClassId::AEGISWARDEN).to_bytes(),
                None,
            ))
            .await
            .map_err(store_error)?;
        auth.accounts
            .db
            .get_account(id)
            .await
            .map_err(store_error)?
    };
    if !account.is_guest() {
        return Err(INVALID_SESSION);
    }
    let response = auth.issue(&account).await?;
    if let (Some(signer), None) = (retry, session_token) {
        let retry = signer.mint_with_epoch(account.id, account.session_epoch, now + RETRY_SECS);
        let cookie = format!(
            "guest_retry={retry}; Path=/api/auth/guest; Secure; HttpOnly; SameSite=Strict; Max-Age={RETRY_SECS}"
        );
        return Ok(([(header::SET_COOKIE, cookie)], response).into_response());
    }
    Ok(response.into_response())
}

pub(super) async fn google_start(State(auth): State<Arc<Auth>>) -> Result<Response, Failure> {
    let Some(google) = &auth.google else {
        return Ok(Json(json!({
            "configured": false,
            "reason": "google_oauth_unconfigured",
        }))
        .into_response());
    };
    let failed = (StatusCode::SERVICE_UNAVAILABLE, "google_oauth_unavailable");
    // Match auth::oauth's OS entropy source. Keep the browser binding out of
    // Google's URL and leave the PKCE verifier in the pending tracker.
    let binding = auth::crypto::random_bytes::<32>().ok_or(failed)?;
    let request = GoogleAuthRequest {
        client_id: &google.client_id,
        redirect_uri: &google.redirect_uri,
        browser_binding: &binding,
        now_secs: now()?,
    };
    let url =
        build_google_auth_url(&mut *google.pending.lock().await, request).map_err(|_| failed)?;
    let cookie = format!(
        "__Host-google_binding={}; Path=/; Secure; HttpOnly; SameSite=Lax; Max-Age={OAUTH_SECS}",
        base64url_encode(&binding),
    );
    Ok((
        [(header::SET_COOKIE, cookie)],
        Json(json!({"configured": true, "auth_url": url})),
    )
        .into_response())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;
    #[test]
    fn guest_retry_ignores_invalid_encoding_and_duplicate_cookies() {
        let signer = SessionSigner::new([65; 32]);
        let valid = format!("guest_retry={}", signer.mint(kernel::AccountId(5), 99));
        let mut headers = HeaderMap::new();
        headers.append(header::COOKIE, HeaderValue::from_static("pref=en"));
        headers.append(header::COOKIE, valid.parse().unwrap());
        assert_eq!(
            retry_guest(&signer, &headers, 1).unwrap().account_id,
            kernel::AccountId(5)
        );
        headers.append(header::COOKIE, valid.parse().unwrap());
        assert!(retry_guest(&signer, &headers, 1).is_none());
        headers.insert(header::COOKIE, format!("{valid}; {valid}").parse().unwrap());
        assert!(retry_guest(&signer, &headers, 1).is_none());
        headers.insert(header::COOKIE, HeaderValue::from_bytes(&[255]).unwrap());
        assert!(retry_guest(&signer, &headers, 1).is_none());
    }
}
