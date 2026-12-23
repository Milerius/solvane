//! Revalidate public data by its exact bytes. Private and failed responses never
//! enter the public cache, even when the caller supplied a matching validator.

mod assets;
pub(crate) use assets::assets;

use auth::crypto::{base64url_encode, sha256};
use axum::{
    body::{Body, Bytes},
    extract::Request,
    http::{HeaderValue, Method, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use std::sync::{Mutex, OnceLock};

const REVALIDATE: HeaderValue = HeaderValue::from_static("no-cache");
const VERSIONED: HeaderValue = HeaderValue::from_static("public, max-age=31536000, immutable");

fn validator(bytes: &[u8]) -> Option<HeaderValue> {
    // The digest alphabet is always valid inside a quoted entity-tag.
    let quoted = format!("\"{}\"", base64url_encode(&sha256(bytes)));
    HeaderValue::try_from(quoted).ok()
}

#[derive(Clone)]
pub(crate) struct Cached {
    bytes: Bytes,
    tag: Option<HeaderValue>,
    mime: HeaderValue,
    lifetime: HeaderValue,
}

impl Cached {
    pub(crate) fn new(bytes: Bytes, mime: &'static str) -> Self {
        Self {
            tag: validator(&bytes),
            bytes,
            mime: HeaderValue::from_static(mime),
            lifetime: REVALIDATE,
        }
    }

    /// Only for a URL that names this exact content.
    pub(crate) fn immutable(self) -> Self {
        Self {
            lifetime: VERSIONED,
            ..self
        }
    }

    pub(crate) fn json(bytes: Bytes) -> Self {
        Self::new(bytes, "application/json")
    }

    pub(crate) fn serialize(value: &impl Serialize) -> serde_json::Result<Self> {
        serde_json::to_vec(value).map(|body| Self::json(body.into()))
    }

    pub(crate) fn private(self) -> Response {
        (
            [
                (header::CONTENT_TYPE, self.mime),
                (header::CACHE_CONTROL, HeaderValue::from_static("no-store")),
            ],
            self.bytes,
        )
            .into_response()
    }

    pub(crate) fn anonymous(self) -> Response {
        ([(header::VARY, "Authorization")], self).into_response()
    }
}

impl std::ops::Deref for Cached {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        &self.bytes
    }
}

impl IntoResponse for Cached {
    fn into_response(self) -> Response {
        let mut response = (
            [
                (header::CONTENT_TYPE, self.mime),
                (header::CACHE_CONTROL, self.lifetime),
            ],
            self.bytes,
        )
            .into_response();
        if let Some(tag) = self.tag {
            response.headers_mut().insert(header::ETAG, tag);
        }
        response
    }
}

#[derive(Default)]
pub(crate) struct JsonCache(OnceLock<serde_json::Result<Cached>>);

impl JsonCache {
    pub(crate) const fn new() -> Self {
        Self(OnceLock::new())
    }

    pub(crate) fn get<T: Serialize>(
        &self,
        build: impl FnOnce() -> T,
    ) -> Result<Cached, StatusCode> {
        self.0
            .get_or_init(|| Cached::serialize(&build()))
            .as_ref()
            .cloned()
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)
    }
}

/// Keep one serialized version per slot. Callers must still read and validate
/// the complete key from the authoritative source on every request.
pub(crate) struct Current<K>(Mutex<Option<(K, Cached)>>);

impl<K: Eq> Current<K> {
    pub(crate) const fn new() -> Self {
        Self(Mutex::new(None))
    }

    pub(crate) fn get<T: Serialize>(
        &self,
        key: K,
        build: impl FnOnce() -> T,
    ) -> Result<Cached, StatusCode> {
        let mut slot = self.0.lock().map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
        if let Some((previous, data)) = &*slot
            && previous == &key
        {
            return Ok(data.clone());
        }
        let data = Cached::serialize(&build()).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
        *slot = Some((key, data.clone()));
        Ok(data)
    }
}

fn matches_tag(condition: &HeaderValue, current: &HeaderValue) -> bool {
    condition.to_str().is_ok_and(|list| {
        list.trim() == "*"
            || list.split(',').any(|item| {
                let item = item.trim();
                item.strip_prefix("W/").unwrap_or(item) == current
            })
    })
}

pub(crate) async fn policy(mut req: Request, next: Next) -> Response {
    let mut conditions = Vec::new();
    if matches!(*req.method(), Method::GET | Method::HEAD) {
        conditions.extend(req.headers().get_all(header::IF_NONE_MATCH).iter().cloned());
        if !conditions.is_empty() {
            // The entity-tag condition takes precedence over ServeDir's date check.
            req.headers_mut().remove(header::IF_MODIFIED_SINCE);
        }
    }
    let mut response = next.run(req).await;
    response
        .headers_mut()
        .entry(header::CACHE_CONTROL)
        .or_insert(HeaderValue::from_static("no-store"));
    if matches!(
        response.status(),
        StatusCode::OK | StatusCode::PARTIAL_CONTENT
    ) && let Some(tag) = response.headers().get(header::ETAG)
        && conditions
            .iter()
            .any(|condition| matches_tag(condition, tag))
    {
        *response.status_mut() = StatusCode::NOT_MODIFIED;
        *response.body_mut() = Body::empty();
        for field in [
            header::CONTENT_LENGTH,
            header::CONTENT_RANGE,
            header::TRANSFER_ENCODING,
        ] {
            response.headers_mut().remove(field);
        }
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unchanged_keys_and_immutable_data_share_the_same_body_allocation() -> Result<(), StatusCode>
    {
        let key = Current::new();
        let first = key.get(1, || "value")?;
        let same = key.get(1, || "must not run")?;
        assert_eq!(first.as_ptr(), same.as_ptr());
        let next = key.get(2, || "replacement")?;
        assert_ne!(first.tag, next.tag);
        assert_ne!(first.as_ptr(), next.as_ptr());
        let static_data = JsonCache::new();
        let once = static_data.get(|| "value")?;
        let second = static_data.get(|| "must not run")?;
        assert_eq!(once.as_ptr(), second.as_ptr());
        assert_eq!(once.tag, first.tag);
        Ok(())
    }
}
