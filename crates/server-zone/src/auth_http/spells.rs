//! Text stays on the server. All costs and actions come from the simulation.
use super::{
    Account, Arc, Auth, Event, Failure, HeaderMap, Json, Mailbox, State, StatusCode, UNAVAILABLE,
    Value, bearer, json, store_error, summary_json,
};
const PASSIVES: [(u8, u8, &str, &str); 12] = [
    (
        128,
        4,
        "Banked Heat",
        "First Burned application to an enemy each turn grants self 6 neutral shield.",
    ),
    (
        129,
        12,
        "Counterweight",
        "First time own shield absorbs damage per round, gain Hasted. If the living attacker is adjacent, push it 1 away immediately.",
    ),
    (
        130,
        4,
        "Phase Shelter",
        "First successful T each turn grants 8 neutral shield to self.",
    ),
    (
        131,
        12,
        "Afterimage",
        "First Wet consumed on an enemy by this hero each turn gives self 1 MP immediately, capped at 7.",
    ),
    (
        132,
        4,
        "Nursery",
        "First effective heal on another hero each turn heals the caster for 6 flat HP.",
    ),
    (
        133,
        12,
        "Seed Coat",
        "First removal of Burned or Poisoned from an ally each turn gives that patient 10 neutral shield.",
    ),
    (
        134,
        4,
        "Iron Chorus",
        "First time own cairn triggers per round give the smith 10 neutral shield.",
    ),
    (
        135,
        12,
        "Hot Rivet",
        "First direct hit each turn within Manhattan 2 of own live cairn applies Burned to its surviving enemy recipient.",
    ),
    (
        136,
        4,
        "Green Debt",
        "First time this hero applies Poisoned each turn gain 5 neutral shield.",
    ),
    (
        137,
        12,
        "Cinder Tax",
        "First damaging cast each turn consuming two flags on the same enemy restores 1 LP after payment, capped at 6.",
    ),
    (
        138,
        4,
        "Footwork",
        "First flank or rear direct hit each turn grants 1 MP immediately, capped at 7.",
    ),
    (
        139,
        12,
        "Cold Steel",
        "First rear direct hit each turn grants self 12 neutral shield after impact.",
    ),
];

use crate::world_room::{BuildEdit, ask};
use kernel::{CharId, ClassId, deck::Deck};

pub(super) async fn catalog(State(auth): State<Arc<Auth>>) -> impl axum::response::IntoResponse {
    auth.accounts.content.current().spells()
}

pub(crate) fn spell_passives() -> Value {
    let passives=PASSIVES.map(|(id,lv,name,summary)|json!({"id":id,"unlock_level":lv,"order":ClassId::PLAYABLE[usize::from((id-128)/2)].0,"name":name,"summary":summary}));
    json!(passives)
}

pub(super) fn build_json(b: &server_db::Build) -> Value {
    let mut v = summary_json(&b.sheet);
    v["active_title"] = json!(b.active_title);
    v["active_ornament_id"] = json!(b.active_ornament_id);
    v["active_trivet_hat_id"] = json!(b.active_trivet_hat_id);
    v["deck"] = json!(b.deck);
    v["worn"] = json!(b.slots);
    v["legacy_access"] = json!(b.legacy_access);
    v["offhand_locked"] = json!(
        server_db::GEAR
            .iter()
            .any(|g| g.two_handed && b.slots[2] == Some(g.id))
    );
    v["slots"] = json!(b.slots);
    v["equipment_items"] = json!(b.slots);
    v["version"] = json!(b.version);
    v["mount_stalls"] = json!(b.stalls());
    v["stats"]["initiative"] = json!(b.initiative);
    v["stats"]["resist"] = json!(b.grants.resist);
    v["gear_bonus"] = json!(b.grants);
    v["equipment_sets"] =
        json!(
        b.counts
            .iter()
            .zip(&server_db::PANOPLIES)
            .filter(|(n, _)| **n > 0)
            .map(|(n, set)| json!({"id":set.id,"count":n,"required_count":set.pieces.len().min(5),
                "next_count":(usize::from(*n)<set.pieces.len().min(5)).then_some(n+1)}))
            .collect::<Vec<_>>()
    );
    v
}

pub(super) async fn change(
    world: &Mailbox,
    owner: &Account,
    id: CharId,
    edit: BuildEdit,
) -> Result<Json<Value>, Failure> {
    let request = match &edit {
        BuildEdit::Equip(order) => order.request.map(|n| n.to_string()),
        _ => None,
    };
    let b = ask(world, |reply| {
        Event::Build(owner.id, owner.session_epoch, id, edit, reply)
    })
    .await
    .ok_or(UNAVAILABLE)?
    .map_err(|error| match error {
        auth::StoreError::InvalidTransaction => (StatusCode::CONFLICT, "build_conflict"),
        other => store_error(other),
    })?;
    Ok(Json(
        json!({"character":build_json(&b),"deck":b.deck,"catalog_rev":super::equipment::REV,
        "request_id":request,"auto_removed":b.auto_removed}),
    ))
}

pub(super) async fn deck(
    State((auth, world)): State<(Arc<Auth>, Mailbox)>,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Result<Json<Value>, Failure> {
    let (account, _guard) = auth.write_session(bearer(&headers)?).await?;
    let invalid = (StatusCode::BAD_REQUEST, "invalid_deck");
    let id = CharId(body["character_id"].as_u64().ok_or(invalid)?);
    let next: Deck = serde_json::from_value(body).map_err(|_| invalid)?;
    change(&world, &account, id, BuildEdit::Deck(next)).await
}
