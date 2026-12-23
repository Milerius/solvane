//! HTTP uses the same ordered room mailbox as movement and gathering.
use super::{Auth, Failure, UNAVAILABLE, bearer, characters, store_error};
use crate::http_cache::{Cached, Current, JsonCache};
use crate::world_room::{Event, Mailbox, ask};
use axum::{
    Json,
    extract::{Query, State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode},
};
use kernel::CharId;
use serde_json::{Value, json};
use std::{collections::BTreeMap, sync::Arc};

/// Counter labels, verbatim from Volume 03 of the lore canon.
#[rustfmt::skip]
const LABELS: [(&str, &str); 15] = [
    ("Meadow Down", "The mother bird wants it back. She has been very clear about this."),
    ("Bridge Bell", "Fitted to a seed cart so the farmer could count his rows from bed."),
    ("Dew Filament", "Wind it round your finger. By lunch it has gone, and your finger is clean."),
    ("Echo Shell", "Hold it to your ear. Be polite. It is doing the same to you."),
    ("Tally Brass", "Off a retired Warden. One family used it as a doorbell for a hundred years."),
    ("Muted Bronze", "Strike it as hard as you like. Somebody finally told it to rest."),
    ("Reef Thread", "Hang it wet between two fingers. The sag will tell you where to step."),
    ("Sap Braid", "Still sticky. The branch it came from has sent someone to ask how it's doing."),
    ("Resonant Pearl", "It remembers the sound of the chest lid closing, and jumps a little every time."),
    ("Chiming Amber", "There is an ant inside, mid-step. When it chimes, you would swear the foot moves."),
    ("Silent Crypt Key", "Smells of old tool oil. Turns without a sound, which is frankly showing off."),
    ("Bell Belfry Key", "Whichever pocket you put it in, that was the wrong pocket. Try your boot."),
    ("Sun-Dew Field Tonic", "Stains the cork amber, then your tongue, then your reputation for sensible drinking."),
    ("Saltleaf Tonic", "Leaves a tide line in the bottle. High water was about when you made that face."),
    ("Boss Relic Token", "The notch is deep enough to count in mittens. Somebody counted in mittens."),
];

fn label(name: &str) -> &'static str {
    LABELS.iter().find(|l| l.0 == name).map_or("", |l| l.1)
}

fn catalog_items() -> Vec<Value> {
    let mut items: Vec<_> = auth::ITEM_CATALOG.iter().map(|item| json!(item)).collect();
    items.extend(server_db::WORKSHOP_ITEMS.map(|(id, name, kind)| {
        json!({
            "id":id,"name":name,"kind":kind,"slot":null,"piece_index":0,"rarity":"common",
            "stats":auth::StatBlock::default(),"drop_region":null,"desc":label(name)
        })
    }));
    items.extend(server_db::CHEST_MATERIALS.map(|(id,name,rarity,substitute)| {
        json!({"id":id,"name":name,"kind":"material","slot":null,"piece_index":0,"rarity":rarity,
            "stats":auth::StatBlock::default(),"drop_region":null,"desc":label(name),"substitute_for":substitute})
    }));
    items.retain(|v| v["kind"] != "gear");
    items.extend(super::equipment::gear());
    for (id, name) in [
        ("meadow_down", "Meadow Down"),
        ("bridge_bell", "Bridge Bell"),
        ("dew_filament", "Dew Filament"),
        ("echo_shell", "Echo Shell"),
        ("tally_brass", "Tally Brass"),
        ("muted_bronze", "Muted Bronze"),
        ("reef_thread", "Reef Thread"),
        ("sap_braid", "Sap Braid"),
    ] {
        items.push(
            json!({"id":format!("mat_{id}"),"name":name,"kind":"material","rarity":"common","desc":label(name)}),
        );
    }
    items
}
pub(super) async fn catalog(State(auth): State<Arc<Auth>>) -> impl axum::response::IntoResponse {
    auth.accounts.content.current().catalog()
}

pub(super) fn catalog_view() -> Value {
    let items = catalog_items();
    let recipes = server_db::WORKSHOP_RECIPES
        .iter()
        .chain(&server_db::FAMILY_RECIPES)
        .map(|r| {
            let mut row = json!(r);
            let gear = server_db::GEAR
                .iter()
                .find(|g| g.id == r.output && r.recipe_id.contains('/'));
            row["hero_level"] = json!(gear.map_or(1, |g| g.level));
            row["requires_belfry_clear"] = json!(gear.is_some_and(|g| matches!(g.code, 35 | 36)));
            row["ingredients"] = json!(
                r.ingredients
                    .iter()
                    .filter(|(_, n)| *n > 0)
                    .collect::<Vec<_>>()
            );
            row
        })
        .collect::<Vec<_>>();
    let mut workshops: Vec<_> = sim_core::dawnbreak_map::WORKSHOPS
        .iter()
        .enumerate()
        .map(|(id, stand)| json!({"station_id":id,"key":stand.key}))
        .collect();
    workshops.extend(sim_core::zone_registry::MAINLAND_STATIONS.iter().enumerate().map(|(i,s)|json!({
        "station_id":i+7,"key":s.key,"families":server_db::FAMILIES[i],"x_mm":s.pos.x_mm,"z_mm":s.pos.z_mm,
        "y_mm":sim_core::FreeWorldMap::sample_height_mm(kernel::SpaceId::Exterior,s.pos.x_mm,s.pos.z_mm),"radius_mm":1500
    })));
    let mut data = json!({"schema_version":2,"spells_url":"/api/spells","locales":["en","fr","es","pt","ja"],"locale_url":"/api/locales/{locale}.json",
        "dungeons":super::discovery::dungeons(),
        "items":items,"recipes":auth::CRAFT_RECIPES,
        "workshop_recipes":recipes,"workshops":workshops,
        "professions":server_db::PROFESSION_NAMES});
    super::equipment::extend(&mut data);
    data
}

pub(super) async fn recipes() -> Result<Cached, StatusCode> {
    static RECIPES: JsonCache = JsonCache::new();
    RECIPES.get(|| auth::CRAFT_RECIPES)
}

pub(super) fn selected_id(
    account: &auth::Account,
    params: &BTreeMap<String, u64>,
) -> Result<CharId, Failure> {
    params
        .get("character_id")
        .copied()
        .map(CharId)
        .or_else(|| account.active_character().map(|c| c.id))
        .ok_or(store_error(auth::StoreError::UnknownCharacter))
}

#[derive(Clone, Copy, Eq, PartialEq, serde::Serialize)]
pub(super) struct Professions {
    character_id: CharId,
    professions: [server_db::Profession; 4],
}

// Bounded by shard count, independent of how many characters have ever logged in.
pub(super) type Progress = Current<(kernel::AccountId, Professions)>;

pub(super) async fn professions(
    State(auth): State<Arc<Auth>>,
    headers: HeaderMap,
    Query(params): Query<BTreeMap<String, u64>>,
) -> Result<axum::response::Response, Failure> {
    let account = auth.verify(bearer(&headers)?).await?;
    let id = selected_id(&account, &params)?;
    let levels = auth
        .accounts
        .db
        .professions(account.id, id)
        .await
        .map_err(store_error)?;
    let body = Professions {
        character_id: id,
        professions: levels,
    };
    let slot = usize::from(id.0.to_le_bytes()[0]) % auth.progress.len();
    auth.progress[slot]
        .get((account.id, body), || body)
        .map(Cached::private)
        .map_err(|_| UNAVAILABLE)
}

pub(super) async fn order(
    State((auth, world)): State<(Arc<Auth>, Mailbox)>,
    headers: HeaderMap,
    payload: Result<Json<Value>, JsonRejection>,
) -> Result<Json<Value>, Failure> {
    let invalid = (StatusCode::BAD_REQUEST, "invalid_craft_request");
    let Json(body) = payload.map_err(|_| invalid)?;
    if body.get("character_id").is_none() && body.get("station_id").is_none() {
        return characters::craft(State(auth), headers, Ok(Json(body))).await;
    }
    let (account, _guard) = auth.write_session(bearer(&headers)?).await?;
    let saved = CharId(body["character_id"].as_u64().ok_or(invalid)?);
    if !account.characters.iter().any(|c| c.id == saved) {
        return Err(store_error(auth::StoreError::UnknownCharacter));
    }
    let recipe = body["recipe_id"].as_str().ok_or(invalid)?;
    let station = body["station_id"]
        .as_u64()
        .and_then(|n| u8::try_from(n).ok())
        .ok_or(invalid)?;
    if !server_db::WORKSHOP_RECIPES
        .iter()
        .chain(&server_db::FAMILY_RECIPES)
        .any(|r| r.recipe_id == recipe && r.accepts(station))
    {
        return Err(store_error(auth::StoreError::UnknownRecipe));
    }
    let request = body
        .get("request_id")
        .map(|v| {
            v.as_str()
                .and_then(|s| s.parse::<u64>().ok())
                .filter(|n| *n > 0)
                .ok_or(invalid)
        })
        .transpose()?;
    if recipe.contains('/') && (request.is_none() || body["catalog_rev"] != super::equipment::REV) {
        return Err((StatusCode::CONFLICT, "upgrade_required"));
    }
    if let Some(req) = request
        && let Some((sheet, job)) = auth
            .accounts
            .db
            .order_receipt(account.id, saved, recipe.into(), station, req)
            .await
            .map_err(store_error)?
    {
        return Ok(Json(
            json!({"character":auth.sheet(account.id,&sheet).await?,"inventory":sheet.inventory,"profession":job}),
        ));
    }
    auth.accounts.runtime.antibot.crafted(account.id, station);
    let (sheet, profession) = ask(&world, |reply| Event::Craft {
        owner: account.id,
        epoch: account.session_epoch,
        saved,
        recipe: recipe.into(),
        request,
        station,
        reply,
    })
    .await
    .ok_or(UNAVAILABLE)?
    .map_err(|key| match key {
        "accounts_unavailable" => UNAVAILABLE,
        "invalid_session" => super::INVALID_SESSION,
        "item_not_owned" => (StatusCode::CONFLICT, "insufficient_materials"),
        _ => (StatusCode::CONFLICT, key),
    })?;
    Ok(Json(
        json!({"character":auth.sheet(account.id,&sheet).await?,"inventory":sheet.inventory,"profession":profession}),
    ))
}

pub(super) async fn belfry() -> Cached {
    static META: std::sync::OnceLock<Cached> = std::sync::OnceLock::new();
    META.get_or_init(|| {
        Cached::json(axum::body::Bytes::from_static(include_bytes!(
            "../../../../assets/runtime/dungeon_belfry_meta.json"
        )))
    })
    .clone()
}

pub(super) async fn crypt() -> Cached {
    static META: std::sync::OnceLock<Cached> = std::sync::OnceLock::new();
    META.get_or_init(|| {
        Cached::json(axum::body::Bytes::from_static(include_bytes!(
            "../../../../assets/runtime/dungeon_crypt_meta.json"
        )))
    })
    .clone()
}

pub(super) async fn dungeons(
    State(auth): State<Arc<Auth>>,
    headers: HeaderMap,
    Query(params): Query<BTreeMap<String, u64>>,
) -> Result<Json<Value>, Failure> {
    let account = auth.verify(bearer(&headers)?).await?;
    let id = selected_id(&account, &params)?;
    let db = &auth.accounts.db;
    let hero = db
        .character_sheet(account.id, id)
        .await
        .map_err(store_error)?;
    let access = [sim_core::SILENT_CRYPT, sim_core::BELFRY_DUNGEON]
        .map(|mob| server_db::dungeon_access(&hero, mob));
    let tiers = [(1, "Resonant"), (2, "Harmonic"), (3, "Ascendant")].map(|(tier, name)| {
        json!({"tier":tier,"name":name,"enemy_percent":sim_core::enemy_percent(tier),
            "reward_percent":server_db::track_percent(tier,false)})
    });
    let tonics=kernel::dungeon::TONICS.map(|(code,item,heal)|json!({
        "code":code,"item":item,"heal":heal,"stock":hero.inventory.get(item).copied().unwrap_or_default()
    }));
    let chest = db.last_chest(account.id, id).await.map_err(store_error)?;
    Ok(Json(
        json!({"policy_version":12,"character_id":id,"dungeons":access,"tiers":tiers,"tonics":tonics,"last_chest":chest}),
    ))
}
