//! Success chest, Prestige Wardrobe and the on-demand lore pack (ADR-0040).
use super::{Auth, Failure, UNAVAILABLE, bearer, store_error, workshop::selected_id};
use crate::http_cache::{Cached, JsonCache};
use crate::world_room::{Event, Mailbox, ask};
use axum::{
    Json, Router,
    extract::{Path, Query, State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode},
    routing::{get, post},
};
use kernel::{CharId, SpaceId};
use serde_json::{Value, json};
use server_db::{ClaimOrder, Prestige, PrestigeSlot};
use std::{collections::BTreeMap, sync::Arc};

pub(super) fn routes(auth: &Arc<Auth>, world: &Mailbox) -> Router<Arc<Auth>> {
    Router::new()
        .route("/api/successes", get(successes))
        .route("/api/successes/claim", post(claim))
        .route(
            "/api/prestige/equip",
            post(equip).with_state((auth.clone(), world.clone())),
        )
        .route(
            "/api/lore/discover",
            post(discover).with_state((auth.clone(), world.clone())),
        )
        .route("/api/lore/pack/{locale}", get(pack))
}

const DAWNBREAK: SpaceId = SpaceId::Dawnbreak;
const HALL: SpaceId = SpaceId::ShrineInterior;

type Site = (&'static str, SpaceId, (i32, i32), &'static [&'static str]);

/// Where a hero can touch each page. A leaf missed in the field waits in its
/// Library case on the same evidence. Every stand is a walkable cell outside
/// the Map Table circuit. The scoreboard is read in place and files nothing.
#[rustfmt::skip]
pub(super) const SITES: [Site; 16] = [
    ("ring_rail",DAWNBREAK,(1250,-13250),&["L01"]),
    ("forge_lid",DAWNBREAK,(46750,-42250),&["L02"]),
    ("sky_pier",DAWNBREAK,(59750,59250),&["notice_1"]),
    ("bridge_yard",SpaceId::Exterior,sim_core::continent_map::story::ARCH,&["L03","notice_3"]),
    ("map_table",HALL,(0,0),&["notice_2"]),
    ("case_a",HALL,(-11250,-4750),&["L01","L02","L03"]),
    ("case_b",HALL,(-8250,-4750),&["L04","L05","L06"]),
    ("case_c",HALL,(-11250,-2250),&["L07","L08","L09"]),
    ("case_d",HALL,(-11250,250),&["L10","L11","L12"]),
    ("case_e",HALL,(-11250,6750),&["L13","L14","L15"]),
    ("lectern",HALL,(-7750,1250),&["era_1","era_2","era_3","era_4"]),
    ("order_alcove",HALL,(-9750,-4750),&["codex_aegiswarden","codex_riftweaver","codex_hearthdruid","codex_golemsmith",
        "codex_briarhex","codex_galeblade","codex_chronoseer","codex_oathbroker"]),
    ("expedition_table",HALL,(-8250,7250),&["frontier_frostspire","frontier_four_lantern","frontier_cinderreach","frontier_mistveil"]),
    ("wax_case",HALL,(-7750,-1250),&["dossier_trivet","dossier_comfort"]),
    ("notices_drawer",HALL,(-5250,7750),&["notice_1","notice_2","notice_3","notice_4","notice_5","notice_6","notice_7","notice_8","notice_9"]),
    ("kitchen_hatch",HALL,(-3250,8250),&[]),
];

const PACKS: [&str; 5] = [
    include_str!("../../../../data/lore/locales/en.json"),
    include_str!("../../../../data/lore/locales/fr.json"),
    include_str!("../../../../data/lore/locales/es.json"),
    include_str!("../../../../data/lore/locales/pt.json"),
    include_str!("../../../../data/lore/locales/ja.json"),
];

/// Lay a translation over the English pack. Lists are single leaves.
pub(super) fn overlay(base: &mut Value, words: Value) {
    match (base, words) {
        (Value::Object(base), Value::Object(words)) => {
            for (key, value) in words {
                if let Some(slot) = base.get_mut(&key) {
                    overlay(slot, value);
                } else {
                    base.insert(key, value);
                }
            }
        }
        (base, words) => *base = words,
    }
}

fn compose(index: usize) -> serde_json::Result<Value> {
    let mut book: Value = serde_json::from_str(PACKS[0])?;
    let words: Value = serde_json::from_str(PACKS[index])?;
    // Readers mark an English page as such for screen readers and the eye.
    let missing: Vec<_> = book["docs"]
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(id, _)| index > 0 && words["docs"][id.as_str()].get("pages").is_none())
        .map(|(id, _)| id.clone())
        .collect();
    overlay(&mut book, words);
    book["untranslated"] = json!(missing);
    // Peers send a catalog position. These rows turn it back into an ID.
    book["title_ids"] = json!(server_db::TITLES.map(|t| t.0));
    book["ornament_ids"] = json!(server_db::ORNAMENTS.map(|o| o.0));
    book["sites"] = json!(
        SITES
            .iter()
            .map(|&(id, space, (x, z), docs)| json!({
                "id":id,"space":space,"x":f64::from(x)/1000.0,"z":f64::from(z)/1000.0,
                "reach":f64::from(sim_core::zone_registry::story_reach_mm(space))/1000.0,"docs":docs
            }))
            .collect::<Vec<_>>()
    );
    Ok(book)
}

async fn pack(Path(code): Path<String>) -> Result<Cached, Failure> {
    static BOOKS: [JsonCache; 5] = [const { JsonCache::new() }; 5];
    let index = ["en", "fr", "es", "pt", "ja"]
        .iter()
        .position(|known| *known == code)
        .ok_or((StatusCode::NOT_FOUND, "unknown_locale"))?;
    BOOKS[index]
        .get(|| compose(index).unwrap_or_default())
        .map_err(|status| (status, "invalid_lore_pack"))
}

async fn successes(
    State(auth): State<Arc<Auth>>,
    headers: HeaderMap,
    Query(params): Query<BTreeMap<String, u64>>,
) -> Result<Json<Prestige>, Failure> {
    let account = auth.verify(bearer(&headers)?).await?;
    let id = selected_id(&account, &params)?;
    let request = auth.accounts.db.prestige(account.id, id);
    Ok(Json(request.await.map_err(store_error)?))
}

fn hero(body: &Value, invalid: Failure) -> Result<CharId, Failure> {
    body["character_id"].as_u64().map(CharId).ok_or(invalid)
}

async fn claim(
    State(auth): State<Arc<Auth>>,
    headers: HeaderMap,
    payload: Result<Json<Value>, JsonRejection>,
) -> Result<Json<Value>, Failure> {
    let invalid = (StatusCode::BAD_REQUEST, "invalid_claim");
    let (account, _guard, body) = auth.edit(&headers, payload, invalid).await?;
    let id = hero(&body, invalid)?;
    let order = match (body.get("id"), body.get("claim_all")) {
        (Some(Value::String(key)), None | Some(Value::Bool(false))) => ClaimOrder::One(key.clone()),
        (None | Some(Value::Null), Some(Value::Bool(true))) => ClaimOrder::All,
        _ => return Err(invalid),
    };
    let db = auth
        .accounts
        .db
        .for_session(account.id, account.session_epoch);
    let paid = auth
        .accounts
        .write(db.claim_successes(account.id, id, order))
        .await
        .map_err(|error| match error {
            auth::StoreError::InvalidItem => (StatusCode::BAD_REQUEST, "unknown_success"),
            auth::StoreError::InvalidTransaction => (StatusCode::CONFLICT, "success_locked"),
            other => store_error(other),
        })?;
    let mut reply = json!(paid.prestige);
    reply["newly_claimed"] = json!(paid.newly_claimed);
    reply["granted"] = json!(paid.granted);
    reply["character"] = auth.sheet(account.id, &paid.sheet).await?;
    Ok(Json(reply))
}

async fn equip(
    State((auth, world)): State<(Arc<Auth>, Mailbox)>,
    headers: HeaderMap,
    payload: Result<Json<Value>, JsonRejection>,
) -> Result<Json<Prestige>, Failure> {
    let invalid = (StatusCode::BAD_REQUEST, "invalid_prestige_request");
    let (account, _guard, body) = auth.edit(&headers, payload, invalid).await?;
    let id = hero(&body, invalid)?;
    let slot = match body["slot"].as_str() {
        Some("title") => PrestigeSlot::Title,
        Some("ornament") => PrestigeSlot::Ornament,
        Some("trivet_hat") => PrestigeSlot::TrivetHat,
        _ => return Err(invalid),
    };
    // Only explicit null clears a socket.
    let item = match body.get("id") {
        Some(Value::String(key)) => Some(key.clone()),
        Some(Value::Null) => None,
        _ => return Err(invalid),
    };
    let db = auth
        .accounts
        .db
        .for_session(account.id, account.session_epoch);
    let state = auth
        .accounts
        .write(db.equip_prestige(account.id, id, slot, item))
        .await
        .map_err(|error| match error {
            auth::StoreError::InvalidItem => (StatusCode::BAD_REQUEST, "unknown_cosmetic"),
            auth::StoreError::InvalidTransaction => (StatusCode::FORBIDDEN, "cosmetic_locked"),
            other => store_error(other),
        })?;
    // Trivet's hat is not on the wire. Peers see the ornament and the title.
    if slot != PrestigeSlot::TrivetHat {
        let _ = world.send(Event::RefreshRegalia(account.id, id)).await;
    }
    Ok(Json(state))
}

async fn discover(
    State((auth, world)): State<(Arc<Auth>, Mailbox)>,
    headers: HeaderMap,
    payload: Result<Json<Value>, JsonRejection>,
) -> Result<Json<Value>, Failure> {
    let invalid = (StatusCode::BAD_REQUEST, "invalid_lore_request");
    let unknown = (StatusCode::BAD_REQUEST, "unknown_lore");
    let (account, _guard, body) = auth.edit(&headers, payload, invalid).await?;
    let id = hero(&body, invalid)?;
    let page = body["id"].as_str().ok_or(invalid)?;
    if !account.characters.iter().any(|c| c.id == id) {
        return Err(store_error(auth::StoreError::UnknownCharacter));
    }
    let sites: Vec<_> = SITES
        .iter()
        .filter(|s| s.3.contains(&page))
        .map(|s| (s.1, s.2))
        .collect();
    if sites.is_empty() {
        return Err(unknown);
    }
    // The room owns the pose. A client cannot file a page from across the sea.
    let near = ask(&world, |reply| Event::Reach {
        owner: account.id,
        epoch: account.session_epoch,
        saved: id,
        sites,
        reply,
    })
    .await
    .ok_or(UNAVAILABLE)?;
    if !near {
        return Err((StatusCode::CONFLICT, "lore_too_far"));
    }
    let db = auth
        .accounts
        .db
        .for_session(account.id, account.session_epoch);
    let (state, fresh) = auth
        .accounts
        .write(db.discover_lore(account.id, id, page.into()))
        .await
        .map_err(|error| match error {
            auth::StoreError::InvalidItem => unknown,
            auth::StoreError::InvalidTransaction => (StatusCode::FORBIDDEN, "lore_locked"),
            other => store_error(other),
        })?;
    let mut reply = json!(state);
    reply["newly_discovered"] = json!(fresh);
    Ok(Json(reply))
}
