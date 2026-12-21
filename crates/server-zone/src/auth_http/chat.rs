//! Authenticated world chat with bounded message history.

mod shield;

use super::{Auth, Failure, UNAVAILABLE, bearer, store_error};
use crate::world_room::{Event, Mailbox};
use auth::StoreError;
use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode},
};
use kernel::{AccountId, CharId, RegionId};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, VecDeque},
    sync::{Arc, atomic::Ordering},
};
use tokio::time::Instant;

const CHAT_CAPACITY: usize = 50;
const CHAT_CHARS: usize = 140;

#[derive(Default)]
struct Feed {
    total: u64,
    rows: VecDeque<(u64, Value)>,
}

impl Feed {
    fn push(&mut self, order: u64, message: Value) {
        if self.rows.len() == CHAT_CAPACITY {
            self.rows.pop_front();
        }
        self.total += 1;
        self.rows.push_back((order, message));
    }
}

struct Sender {
    shield: shield::Shield,
    last: Instant,
    echoes: BTreeMap<String, Feed>,
}

#[derive(Default)]
pub(crate) struct WorldChat {
    order: u64,
    public: BTreeMap<String, Feed>,
    senders: BTreeMap<AccountId, Sender>,
    sweep: Option<Instant>,
}

impl WorldChat {
    fn sender(&mut self, owner: AccountId, now: Instant) -> Result<&mut Sender, Failure> {
        if self
            .sweep
            .is_none_or(|t| now.duration_since(t) >= shield::COOLDOWN)
        {
            self.senders
                .retain(|_, s| now.duration_since(s.last) < shield::COOLDOWN);
            self.sweep = Some(now);
        }
        if self.senders.len() >= 4096 && !self.senders.contains_key(&owner) {
            return Err(UNAVAILABLE);
        }
        let sender = self.senders.entry(owner).or_insert_with(|| Sender {
            shield: shield::Shield::default(),
            last: now,
            echoes: BTreeMap::new(),
        });
        sender.last = now;
        Ok(sender)
    }

    pub(crate) fn emote(&mut self, owner: AccountId, kind: sim_core::EmoteKind) -> (bool, bool) {
        let now = Instant::now();
        self.sender(owner, now).map_or((true, false), |s| {
            s.shield.observe(&format!("emote:{}", kind as u8), now)
        })
    }

    fn post(
        &mut self,
        owner: AccountId,
        realm: &str,
        text: &str,
        mut message: Value,
        silent: bool,
    ) -> Result<(Value, bool), Failure> {
        let now = Instant::now();
        let (private, new_mute) = self.sender(owner, now)?.shield.observe(text, now);
        self.order = self.order.checked_add(1).ok_or(UNAVAILABLE)?;
        let feed = self.public.entry(realm.to_owned()).or_default();
        let echoes = self
            .senders
            .get_mut(&owner)
            .ok_or(UNAVAILABLE)?
            .echoes
            .entry(realm.to_owned())
            .or_default();
        // Allocate IDs in each viewer's own history. Echoes never consume
        // public IDs or displace a public row from another player's feed.
        message["id"] = json!(feed.total + echoes.total + 1);
        let target = if private || silent { echoes } else { feed };
        target.push(self.order, message.clone());
        Ok((message, new_mute))
    }

    fn history(&self, owner: AccountId, realm: &str) -> VecDeque<Value> {
        let public = self.public.get(realm);
        let echoes = self.senders.get(&owner).and_then(|s| s.echoes.get(realm));
        let feeds = [public, echoes].into_iter().flatten();
        let mut id = feeds.clone().map(|f| f.total).sum::<u64>();
        let mut rows: Vec<_> = feeds.flat_map(|f| f.rows.iter()).collect();
        rows.sort_unstable_by_key(|r| r.0);
        let mut visible = VecDeque::new();
        for (_, message) in rows.into_iter().rev().take(CHAT_CAPACITY) {
            let mut row = message.clone();
            row["id"] = json!(id);
            id -= 1;
            visible.push_front(row);
        }
        visible
    }
}

pub(super) async fn read_chat(
    State((auth, _)): State<(Arc<Auth>, Mailbox)>,
    headers: HeaderMap,
) -> Result<Json<VecDeque<Value>>, Failure> {
    let account = auth.verify(bearer(&headers)?).await?;
    let realm = account
        .preferred_realm
        .as_deref()
        .unwrap_or(auth.accounts.deployment.region.realm());
    Ok(Json(
        auth.accounts.chat.lock().await.history(account.id, realm),
    ))
}

// The account snapshot has no world position. Region is a display tag only.
fn chat_region(value: Option<&Value>) -> Result<RegionId, Failure> {
    let invalid = (StatusCode::BAD_REQUEST, "invalid_region");
    match value {
        None => Ok(RegionId::Valdoria),
        Some(value @ Value::String(_)) => {
            serde_json::from_value(value.clone()).map_err(|_| invalid)
        }
        Some(value) => match value.as_u64() {
            Some(0) => Ok(RegionId::Valdoria),
            Some(1) => Ok(RegionId::Solmere),
            Some(2) => Ok(RegionId::Aethelwood),
            _ => Err(invalid),
        },
    }
}

async fn permission(
    world: &Mailbox,
    account: &auth::Account,
    hero: &auth::Character,
) -> Result<(), Failure> {
    let denied = (StatusCode::FORBIDDEN, "world_chat_locked");
    if hero.level < 5 && hero.milestones.get("quest_done:Q0.5") != Some(&1) {
        return Err(denied);
    }
    let realm = account.preferred_realm.as_deref().unwrap_or(&hero.realm_id);
    if hero.realm_id != realm {
        return Err(denied);
    }
    let (reply, result) = tokio::sync::oneshot::channel();
    world
        .try_send(Event::ChatPermission {
            owner: account.id,
            epoch: account.session_epoch,
            saved: hero.id,
            realm: auth::find_realm(realm).ok_or(denied)?.id,
            reply,
        })
        .map_err(|_| UNAVAILABLE)?;
    result
        .await
        .map_err(|_| UNAVAILABLE)?
        .then_some(())
        .ok_or(denied)
}

pub(super) async fn send_chat(
    State((auth, world)): State<(Arc<Auth>, Mailbox)>,
    headers: HeaderMap,
    payload: Result<Json<Value>, JsonRejection>,
) -> Result<Json<Value>, Failure> {
    let (account, _guard) = auth.write_session(bearer(&headers)?).await?;
    let invalid = (StatusCode::BAD_REQUEST, "invalid_chat_message");
    let Json(body) = payload.map_err(|_| invalid)?;
    let text: String = body["text"]
        .as_str()
        .ok_or(invalid)?
        .chars()
        .filter(|c| !c.is_control())
        .skip_while(|c| c.is_whitespace())
        .take(CHAT_CHARS)
        .collect();
    let text = text.trim_end();
    if text.is_empty() {
        return Err(invalid);
    }
    let region = chat_region(body.get("region"))?;
    let (char_id, name, class, realm) = {
        let hero = match body.get("char_id") {
            Some(id) => {
                let id = CharId(id.as_u64().ok_or(invalid)?);
                account.characters.iter().find(|hero| hero.id == id)
            }
            None => account.active_character(),
        }
        .ok_or(store_error(StoreError::UnknownCharacter))?;
        if auth.production() {
            permission(&world, &account, hero).await?;
        }
        (hero.id, &hero.name, hero.appearance.class, &hero.realm_id)
    };

    let message = json!({
        "char_id": char_id, "name": name, "class": class,
        "region": region, "text": text,
    });
    let (visible, new_mute) = auth.accounts.chat.lock().await.post(
        account.id,
        realm,
        text,
        message,
        auth.accounts.muted(account.id),
    )?;
    if new_mute {
        auth.accounts
            .runtime
            .shadow_muted_total
            .fetch_add(1, Ordering::Relaxed);
    }
    Ok(Json(visible))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn numeric_region_compatibility_is_limited_to_public_tags() {
        for (index, tag) in [RegionId::Valdoria, RegionId::Solmere, RegionId::Aethelwood]
            .into_iter()
            .enumerate()
        {
            assert_eq!(chat_region(Some(&json!(index))), Ok(tag));
        }
        assert!(chat_region(Some(&json!(3))).is_err());
        assert!(chat_region(Some(&json!(-1))).is_err());
    }

    #[test]
    fn sender_limit_fails_closed_then_reclaims_expired_accounts() {
        let mut chat = WorldChat::default();
        let t = Instant::now();
        for n in 1..=4096 {
            assert!(chat.sender(AccountId(n), t).is_ok());
        }
        assert!(matches!(chat.sender(AccountId(4097), t), Err(UNAVAILABLE)));
        assert!(
            chat.sender(AccountId(1), t + Duration::from_secs(10))
                .is_ok()
        );
        assert!(chat.sender(AccountId(4097), t + shield::COOLDOWN).is_ok());
        assert_eq!(chat.senders.len(), 2);
    }
}
