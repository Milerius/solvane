//! Baked terrain and the mainland chart document. Both are compiled in, so a
//! missing or replaced file cannot separate the server from its public maps.

use crate::http_cache::Cached;
use axum::{
    body::Bytes,
    extract::{Path, RawQuery},
    http::StatusCode,
};
use sim_core::zone_registry::{all_zones, terrain_key, terrain_stream};
use std::sync::OnceLock;

pub(in crate::auth_http) async fn mainland() -> Cached {
    static META: OnceLock<Cached> = OnceLock::new();
    META.get_or_init(|| {
        Cached::json(Bytes::from_static(include_bytes!(
            "../../../../../assets/runtime/continent_meta.json"
        )))
    })
    .clone()
}

/// `?v=` names the checksum the page was built with. A page from another build
/// still gets the bytes, but its browser must not keep them under that URL.
pub(in crate::auth_http) async fn terrain(
    Path(map): Path<String>,
    RawQuery(query): RawQuery,
) -> Result<Cached, StatusCode> {
    static MAPS: [OnceLock<Cached>; 3] = [const { OnceLock::new() }; 3];
    let (space, bytes) = terrain_stream(&map).ok_or(StatusCode::NOT_FOUND)?;
    let slot = all_zones().iter().position(|zone| zone.space == space);
    let data = slot
        .and_then(|i| MAPS.get(i))
        .ok_or(StatusCode::NOT_FOUND)?
        .get_or_init(|| Cached::new(Bytes::from_static(bytes), "application/octet-stream"))
        .clone();
    Ok(if query == Some(format!("v={:08x}", terrain_key(space))) {
        data.immutable()
    } else {
        data
    })
}
