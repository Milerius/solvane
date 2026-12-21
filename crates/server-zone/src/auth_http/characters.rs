//! Roster, equipment, progression and crafting endpoints.

use super::{Auth, Failure, bearer, request_id, session, store_error};
use crate::{
    accounts::DROP_PREFIX,
    world_room::{Event, Mailbox},
};
use auth::{CharacterSummary, StoreError};
use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, Method, StatusCode},
};
use kernel::{CharId, CharacterAppearance, EquipmentLoadout};
use serde_json::{Value, json};
use std::sync::Arc;

fn positive(value: &Value) -> Option<u64> {
    let n = value
        .as_u64()
        .or_else(|| value.as_str()?.parse::<u64>().ok())?;
    (n > 0 && value.as_str().is_none_or(|s| s == n.to_string())).then_some(n)
}
fn parse_char_id(value: &Value) -> Result<CharId, Failure> {
    value
        .as_u64()
        .map(CharId)
        .ok_or((StatusCode::BAD_REQUEST, "invalid_char_id"))
}

pub(super) async fn select_character(
    State(auth): State<Arc<Auth>>,
    headers: HeaderMap,
    payload: Result<Json<Value>, JsonRejection>,
) -> Result<Json<Value>, Failure> {
    let token = bearer(&headers)?;
    let (account, _guard) = auth.write_session(token).await?;
    let Json(body) = payload.map_err(|error| (error.status(), "invalid_character_request"))?;
    let id = parse_char_id(&body["char_id"])?;
    auth.accounts
        .write(auth.accounts.db.select_character(account.id, id))
        .await
        .map_err(store_error)?;
    session(State(auth.clone()), headers).await
}

pub(super) async fn delete_character(
    State(auth): State<Arc<Auth>>,
    headers: HeaderMap,
    payload: Result<Json<Value>, JsonRejection>,
) -> Result<Json<Value>, Failure> {
    let token = bearer(&headers)?;
    let (account, _guard) = auth.write_session(token).await?;
    let Json(body) = payload.map_err(|error| (error.status(), "invalid_character_request"))?;
    let id = parse_char_id(&body["char_id"])?;
    let name = body["confirm_name"]
        .as_str()
        .ok_or(store_error(StoreError::NameMismatch))?
        .to_owned();
    auth.accounts
        .write(auth.accounts.db.delete_character(account.id, id, name))
        .await
        .map_err(store_error)?;
    session(State(auth.clone()), headers).await
}

pub(super) async fn character(
    State(auth): State<Arc<Auth>>,
    headers: HeaderMap,
    method: Method,
    payload: Result<Json<Value>, JsonRejection>,
) -> Result<Json<Value>, Failure> {
    let (account, _guard) = auth.write_session(bearer(&headers)?).await?;
    let owner = account.id;
    let Json(mut body) = payload.map_err(|error| (error.status(), "invalid_character_request"))?;
    let request_id = request_id(&body)?;
    let name = body
        .get("name")
        .and_then(Value::as_str)
        .filter(|s| {
            !s.trim().is_empty()
                && s.chars().take(21).count() <= 20
                && !s.contains(char::is_control)
        })
        .ok_or(store_error(StoreError::InvalidName))?
        .to_owned();
    let appearance = body
        .get_mut("appearance_bytes")
        .and_then(|v| serde_json::from_value::<[u8; 12]>(v.take()).ok())
        .and_then(CharacterAppearance::from_bytes)
        .ok_or(store_error(StoreError::InvalidAppearance))?;
    let equipment = body
        .get_mut("equipment_bytes")
        .map(|value| {
            serde_json::from_value::<EquipmentLoadout>(value.take())
                .map_err(|_| store_error(StoreError::InvalidAppearance))
        })
        .transpose()?;
    let target = body.get("char_id").map(parse_char_id).transpose()?;

    let db = &auth.accounts.db;
    let result = if method == Method::POST {
        let key = request_id.ok_or((StatusCode::BAD_REQUEST, "missing_request_id"))?;
        let requested = body
            .get("realm_id")
            .map(|value| {
                value
                    .as_str()
                    .map(str::to_owned)
                    .ok_or(store_error(StoreError::UnknownRealm))
            })
            .transpose()?;
        let realm = requested
            .or(account.preferred_realm)
            .unwrap_or_else(|| auth.accounts.deployment.region.realm().into());
        if !auth.accounts.deployment.hosts(&realm) {
            return Err(store_error(StoreError::UnknownRealm));
        }
        let id = auth
            .accounts
            .write(db.create_character_in_realm(
                owner,
                key,
                realm,
                name,
                appearance.to_bytes(),
                equipment.map(Into::into),
            ))
            .await
            .map_err(store_error)?;
        db.character_sheet(owner, id).await.map_err(store_error)?
    } else {
        let id = target
            .or_else(|| account.active_character().map(|hero| hero.id))
            .ok_or(store_error(StoreError::UnknownCharacter))?;
        auth.accounts
            .write(db.update_character(
                owner,
                id,
                name,
                appearance.to_bytes(),
                equipment.map(Into::into),
            ))
            .await
            .map_err(store_error)?
    };
    Ok(Json(auth.sheet(owner, &result).await?))
}

impl Auth {
    pub(super) async fn sheet(
        &self,
        owner: kernel::AccountId,
        sheet: &CharacterSummary,
    ) -> Result<Value, Failure> {
        let mut b = self
            .accounts
            .db
            .build(owner, sheet.char_id)
            .await
            .map_err(store_error)?;
        if b.sheet.processed_txs != sheet.processed_txs {
            b.sheet = sheet.clone();
        }
        Ok(super::spells::build_json(&b))
    }
}

fn equipment_slot(slot: &Value) -> Result<usize, Failure> {
    let index = match slot.as_str() {
        Some("weapon") => Some(2),
        Some(name) => super::equipment::KEYS.iter().position(|&s| s == name),
        None => slot.as_u64().and_then(|n| usize::try_from(n).ok()),
    };
    index.ok_or(store_error(StoreError::InvalidItem))
}

pub(super) async fn equip(
    uri: axum::http::Uri,
    State((auth, world)): State<(Arc<Auth>, Mailbox)>,
    headers: HeaderMap,
    payload: Result<Json<Value>, JsonRejection>,
) -> Result<Json<Value>, Failure> {
    let (account, _guard) = auth.write_session(bearer(&headers)?).await?;
    let invalid = store_error(StoreError::InvalidItem);
    let Json(body) = payload.map_err(|_| invalid)?;
    if body.get("character_id").is_some() && body.get("char_id").is_some() {
        return Err(invalid);
    }
    let id = CharId(positive(body.get("character_id").unwrap_or(&body["char_id"])).ok_or(invalid)?);
    let slot = equipment_slot(&body["slot"])?;
    if body.get("item_id").is_none() {
        return Err(invalid);
    }
    let item = match &body["item_id"] {
        Value::String(key) => Some(key.clone()),
        Value::Null => None,
        _ => return Err(invalid),
    };
    let preview = uri.path().ends_with("/preview");
    let expected = body
        .get("expected_version")
        .map(|v| {
            positive(v)
                .filter(|&n| i64::try_from(n).is_ok())
                .ok_or(invalid)
        })
        .transpose()?;
    let request = body
        .get("request_id")
        .map(|v| positive(v).ok_or(invalid))
        .transpose()?;
    if preview && request.is_some() {
        return Err(invalid);
    }
    if (preview || request.is_some() || body.get("catalog_rev").is_some())
        && (body["catalog_rev"] != super::equipment::REV
            || expected.is_none()
            || (!preview && request.is_none()))
    {
        return Err((StatusCode::CONFLICT, "upgrade_required"));
    }
    if body.as_object().is_none_or(|o| {
        o.keys().any(|k| {
            !matches!(
                k.as_str(),
                "item_id"
                    | "char_id"
                    | "character_id"
                    | "expected_version"
                    | "catalog_rev"
                    | "slot"
                    | "request_id"
            )
        })
    }) {
        return Err(invalid);
    }
    let order = server_db::EquipmentOrder {
        preview,
        slot,
        key: item,
        request,
        expected,
    };
    super::spells::change(
        &world,
        &account,
        id,
        crate::world_room::BuildEdit::Equip(order),
    )
    .await
}

pub(super) async fn allocate(
    State((auth, world)): State<(Arc<Auth>, Mailbox)>,
    headers: HeaderMap,
    payload: Result<Json<Value>, JsonRejection>,
) -> Result<Json<Value>, Failure> {
    let (account, _guard) = auth.write_session(bearer(&headers)?).await?;
    let invalid = store_error(StoreError::InvalidStatKind);
    let Json(body) = payload.map_err(|_| invalid)?;
    let id = parse_char_id(body.get("character_id").unwrap_or(&body["char_id"]))?;
    let kind = body["stat"].as_str().ok_or(invalid)?.to_owned();
    let points = body["points"]
        .as_u64()
        .and_then(|n| u16::try_from(n).ok())
        .filter(|&n| n > 0)
        .ok_or(invalid)?;
    super::spells::change(
        &world,
        &account,
        id,
        crate::world_room::BuildEdit::Points(kind, points),
    )
    .await
}

pub(super) async fn milestone(
    State(auth): State<Arc<Auth>>,
    headers: HeaderMap,
    payload: Result<Json<Value>, JsonRejection>,
) -> Result<Json<Value>, Failure> {
    let (account, _guard) = auth.write_session(bearer(&headers)?).await?;
    let invalid = (StatusCode::BAD_REQUEST, "invalid_milestone");
    let Json(body) = payload.map_err(|_| invalid)?;
    let id = parse_char_id(&body["char_id"])?;
    let key = body["milestone_id"].as_str().ok_or(invalid)?;
    // These counters are advanced only by authoritative gameplay commands.
    if crate::quests::reserved(key)
        || key.starts_with(DROP_PREFIX)
        || matches!(key, "battle_wins" | "harvest_total" | "charm_forged")
    {
        return Err(invalid);
    }
    let progress = body["progress"]
        .as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .ok_or(invalid)?;
    let sheet = auth
        .accounts
        .write(
            auth.accounts
                .db
                .record_milestone(account.id, id, key.into(), progress),
        )
        .await
        .map_err(|error| match error {
            StoreError::InvalidTransaction => invalid,
            _ => store_error(error),
        })?;
    Ok(Json(
        json!({"character":auth.sheet(account.id,&sheet).await?}),
    ))
}

pub(super) async fn complete_quest(
    State((auth, world)): State<(Arc<Auth>, Mailbox)>,
    headers: HeaderMap,
    payload: Result<Json<Value>, JsonRejection>,
) -> Result<Json<Value>, Failure> {
    let (account, _guard) = auth.write_session(bearer(&headers)?).await?;
    let invalid = (StatusCode::BAD_REQUEST, "invalid_quest_request");
    let Json(body) = payload.map_err(|_| invalid)?;
    let id = parse_char_id(&body["char_id"])?;
    let quest = crate::quests::find(body["quest_id"].as_str().ok_or(invalid)?)
        .ok_or((StatusCode::NOT_FOUND, "unknown_quest"))?;
    let answer = match body["answer"].as_str() {
        Some("knock" | "quest_q3_1_knock") => Some(1),
        Some("lift" | "quest_q3_1_lift") => Some(2),
        _ => None,
    };
    let request = auth
        .accounts
        .db
        .complete_quest(account.id, id, quest.grant, move |hero| {
            quest.settle(hero, answer)
        });
    let (sheet, newly_completed) =
        auth.accounts
            .write(request)
            .await
            .map_err(|error| match error {
                StoreError::InvalidTransaction => (StatusCode::CONFLICT, "quest_prerequisite"),
                StoreError::ItemNotOwned => (StatusCode::CONFLICT, "quest_objective"),
                _ => store_error(error),
            })?;
    if newly_completed && quest.grant.id == "Q0.4" {
        let _ = world.send(Event::RefreshSatchel(account.id, id)).await;
    }
    Ok(Json(
        json!({"character":auth.sheet(account.id,&sheet).await?,"quest_id":quest.grant.id,"newly_completed":newly_completed}),
    ))
}

pub(super) async fn craft(
    State(auth): State<Arc<Auth>>,
    headers: HeaderMap,
    payload: Result<Json<Value>, JsonRejection>,
) -> Result<Json<Value>, Failure> {
    let (account, _guard) = auth.write_session(bearer(&headers)?).await?;
    let invalid = (StatusCode::BAD_REQUEST, "invalid_craft_request");
    let Json(body) = payload.map_err(|_| invalid)?;
    let id = CharId(body["char_id"].as_u64().ok_or(invalid)?);
    let recipe = body["recipe_id"].as_str().ok_or(invalid)?.to_owned();
    let tx = body["tx_id"].as_str().ok_or(invalid)?.to_owned();
    let summary = auth
        .accounts
        .write(auth.accounts.db.craft_charm(account.id, id, recipe, tx))
        .await
        .map_err(store_error)
        .map_err(|error| {
            if error.0 == StatusCode::NOT_FOUND {
                invalid
            } else {
                error
            }
        })?;
    Ok(Json(auth.sheet(account.id, &summary).await?))
}
