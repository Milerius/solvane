//! One canonical candidate for preview, compare-and-swap and replay.
use super::{
    Build, DbReactor, DbResult, INVALID, Slots, character, item, project, project_slots,
    require_idle, save, validate,
};
use crate::sql::CachedSql;
use auth::StoreError;
use kernel::{AccountId, CharId, mount::Mount};
use rusqlite::{Connection, OptionalExtension, params};
use serde::Deserialize;

/// Pre-normalized HTTP request. Legacy local callers omit the request key.
#[derive(serde::Serialize)]
pub struct EquipmentOrder {
    /// Canonical paperdoll position.
    pub slot: usize,
    /// Owned inventory identity or clear.
    pub key: Option<String>,
    /// Optimistic character revision.
    pub expected: Option<u64>,
    /// Unique per character.
    pub request: Option<u64>,
    /// Validate and project only.
    pub preview: bool,
}

pub(super) fn decode_slots<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Slots, D::Error> {
    let mut gear = [None; 12];
    for (out, key) in gear.iter_mut().zip(<[Option<String>; 12]>::deserialize(d)?) {
        if let Some(key) = key {
            *out = Some(
                item(&key)
                    .map_err(|_| serde::de::Error::custom("unknown equipped item"))?
                    .id,
            );
        }
    }
    Ok(gear)
}

impl EquipmentOrder {
    fn replay(&self, db: &Connection, id: CharId, request: u64) -> DbResult<Option<Build>> {
        let row = db
            .row_cached(
                "SELECT terms,receipt FROM equipment_orders WHERE char_id=? AND request_id=?",
                params![id.0, request.cast_signed()],
                crate::sql::pair::<String, String>,
            )
            .optional()?;
        let Some((terms, data)) = row else {
            return Ok(None);
        };
        if terms != serde_json::to_string(self)? {
            return Err(StoreError::InvalidTransaction.into());
        }
        let mut b: Build = serde_json::from_str(&data)?;
        b.read_only = true;
        Ok(Some(b))
    }
}
impl DbReactor {
    /// Validate under the character lease and publish a single immutable receipt.
    pub async fn equipment_order(
        &self,
        owner: AccountId,
        id: CharId,
        order: EquipmentOrder,
        busy: bool,
    ) -> Result<Build, StoreError> {
        self.write(move |db| {
            let mut h = character(db, owner, id, false)?;
            if let Some(request) = order.request
                && let Some(b) = order.replay(db, id, request)?
            {
                return Ok(b);
            }
            if busy {
                return Err(StoreError::InvalidTransaction.into());
            }
            require_idle(db, id)?;
            let build = project(db, &h)?;
            if order.expected.is_some_and(|n| n != build.version) {
                return Err(StoreError::InvalidTransaction.into());
            }
            let mut gear = build.slots;
            let next = order.key.as_deref().map(item).transpose()?;
            if let Some(mount) = next.and_then(|g| Mount::from_key(g.id)) {
                super::mounts::stable(db, &mut h, mount, order.preview)?;
            }
            *gear.get_mut(order.slot).ok_or(INVALID)? = next.map(|g| g.id);
            let mut displaced = None;
            if order.slot == 2 && next.is_some_and(|g| g.two_handed) {
                displaced = gear[3].take().map(str::to_owned);
            }
            if order.preview {
                validate(db, &h, gear)?;
                let mut projection = project_slots(db, &h, gear)?;
                projection.auto_removed = displaced;
                projection.read_only = true;
                return Ok(projection);
            }
            let mut result = if gear == build.slots {
                build
            } else {
                save(db, &h, gear)?;
                if db.execute_cached(
                    "UPDATE characters SET version=version+1 WHERE char_id=? AND account_id=?
                    AND version=? AND version<9223372036854775807",
                    params![id.0, owner.0, build.version],
                )? != 1
                {
                    return Err(StoreError::InvalidTransaction.into());
                }
                project_slots(db, &h, gear)?
            };
            result.auto_removed = displaced;
            if let Some(req) = order.request {
                db.execute_cached(
                    "INSERT INTO equipment_orders VALUES(?,?,?,?)",
                    params![
                        id.0,
                        req.cast_signed(),
                        serde_json::to_string(&order)?,
                        serde_json::to_string(&result)?
                    ],
                )?;
            }
            Ok(result)
        })
        .await
    }
}
