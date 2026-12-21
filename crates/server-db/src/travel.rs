//! The writer is the sole authority for seat ownership. Prepare and accept
//! share one savepoint because both actors are local to this regional writer.
//! There is no externally visible prepared seat to abandon after a crash.

use crate::{DbReactor, DbResult, SavedPosition, identities, position, repository};
use auth::StoreError;
use kernel::{AccountId, CharId, MatchId};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};

const INVALID: StoreError = StoreError::InvalidTransaction;
pub(super) const RESERVATION: std::time::Duration = std::time::Duration::from_secs(5);
/// Canonical satchel indices shared by handoffs and room hydration.
pub const SATCHEL_ITEMS: [&str; 3] = ["mat_ley_herb", "mat_tide_pearl", "mat_amber_shard"];

pub(super) const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS regional_partition(
 singleton INTEGER PRIMARY KEY CHECK(singleton=1),realm_id TEXT NOT NULL);
CREATE TRIGGER IF NOT EXISTS regional_character_insert BEFORE INSERT ON characters
 WHEN EXISTS(SELECT 1 FROM regional_partition WHERE realm_id<>NEW.realm_id)
 BEGIN SELECT RAISE(ABORT,'foreign realm'); END;
CREATE TRIGGER IF NOT EXISTS regional_character_move BEFORE UPDATE OF realm_id ON characters
 WHEN EXISTS(SELECT 1 FROM regional_partition WHERE realm_id<>NEW.realm_id)
 BEGIN SELECT RAISE(ABORT,'foreign realm'); END;
CREATE TABLE IF NOT EXISTS character_lease(
 realm_id TEXT NOT NULL, char_id INTEGER NOT NULL UNIQUE, account_id INTEGER NOT NULL,
 epoch INTEGER NOT NULL, lease INTEGER NOT NULL CHECK(lease>0),
 shard INTEGER NOT NULL, home INTEGER NOT NULL CHECK(home BETWEEN 0 AND 262143),
 prepared INTEGER NOT NULL DEFAULT 0 CHECK(prepared IN(0,1)),
 PRIMARY KEY(realm_id,char_id),
 FOREIGN KEY(account_id,realm_id,char_id) REFERENCES characters(account_id,realm_id,char_id)
 ON DELETE CASCADE);
CREATE TABLE IF NOT EXISTS travel_receipt(
 realm_id TEXT NOT NULL, char_id INTEGER NOT NULL, source_lease INTEGER NOT NULL,
 digest BLOB NOT NULL CHECK(length(digest)=32), destination INTEGER NOT NULL,
 version INTEGER NOT NULL, receipt TEXT NOT NULL, committed_at INTEGER NOT NULL,
 PRIMARY KEY(realm_id,char_id,source_lease));
CREATE INDEX IF NOT EXISTS active_shards ON character_lease(shard,char_id);
";

/// One regional owner. Nonnegative shard codes identify a field and its
/// copy. Negative codes identify a single paid, monotone dungeon run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShardLease {
    /// Roster owner.
    pub owner: AccountId,
    /// Saved character, never the transient bot-adjusted actor ID.
    pub saved: CharId,
    /// Exact authenticated session epoch.
    pub epoch: u64,
    /// Monotone socket and movement fence.
    pub generation: u64,
    /// Current authority.
    pub shard: i64,
    /// Return field retained during a private visit.
    pub home: i64,
}

/// Immutable source state validated at the writer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TravelOrder {
    /// Expected generation and owner.
    pub source: ShardLease,
    /// Ground pose, including facing and attunement.
    pub position: SavedPosition,
    /// Encounter reservation, if transferring a party.
    pub combat: Option<MatchId>,
    /// Discovery bits pending in the source actor.
    pub visits: u32,
}

/// A committed writer response. The canonical request key is the realm,
/// saved ID and prior generation, unique even across a lost response.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TravelReceipt {
    /// Destination writer fence.
    pub lease: ShardLease,
    /// Committed safe pose.
    pub position: SavedPosition,
    /// Rehydrated from inventory, never used to credit the database.
    pub satchel: [u16; 3],
    /// Collected island samples.
    pub samples: u32,
    /// Tactical reservation moved intact.
    pub combat: Option<MatchId>,
    /// Roster revision committed with the pose.
    pub version: u64,
}

pub(super) fn current(db: &Connection, saved: CharId) -> DbResult<Option<ShardLease>> {
    Ok(db
        .prepare_cached(
            "SELECT account_id,epoch,lease,shard,home FROM character_lease
       WHERE char_id=? AND prepared=0",
        )?
        .query_row([saved.0], |r| {
            Ok(ShardLease {
                owner: AccountId(r.get(0)?),
                saved,
                epoch: r.get(1)?,
                generation: r.get(2)?,
                shard: r.get(3)?,
                home: r.get(4)?,
            })
        })
        .optional()?)
}

impl ShardLease {
    pub(super) fn verify(self, db: &Connection) -> DbResult<()> {
        if current(db, self.saved)? != Some(self) {
            return Err(INVALID.into());
        }
        Ok(())
    }
}

impl DbReactor {
    /// Once placed, a dedicated ledger cannot silently reopen elsewhere or
    /// return to the unrestricted local development profile.
    pub async fn bind_partition(&self, realm: Option<&'static str>) -> Result<(), StoreError> {
        self.write(move |db| {
            let assigned: Option<String> = db
                .query_row("SELECT realm_id FROM regional_partition", [], |r| r.get(0))
                .optional()?;
            if assigned.is_some() && assigned.as_deref() != realm {
                return Err(INVALID.into());
            }
            if let Some(realm) = realm {
                if auth::find_realm(realm).is_none()
                    || db
                        .prepare("SELECT 1 FROM characters WHERE realm_id<>? LIMIT 1")?
                        .exists([realm])?
                {
                    return Err(INVALID.into());
                }
                db.execute(
                    "INSERT OR IGNORE INTO regional_partition VALUES(1,?)",
                    [realm],
                )?;
            }
            Ok(())
        })
        .await
    }

    /// Find a committed owner after restart or an uncertain publication.
    pub async fn shard_lease(&self, id: CharId) -> Result<Option<ShardLease>, StoreError> {
        self.read(move |db| current(db, id)).await
    }

    /// Advance the socket generation on the current owner. The only legal
    /// way to change the shard of an existing character is a transfer.
    pub async fn claim_shard(
        &self,
        owner: AccountId,
        id: CharId,
        epoch: u64,
        shard: i64,
        home: i64,
    ) -> Result<ShardLease, StoreError> {
        self.write(move |db| {
            if identities::epoch(db, owner)? != epoch
                || !(0..=262_143).contains(&home)
                || shard >= 0 && shard != home
                || shard == i64::MIN
            {
                return Err(INVALID.into());
            }
            if current(db, id)?.is_some_and(|p| p.owner != owner || p.shard != shard || p.home != home) {
                return Err(INVALID.into());
            }
            let run: Option<u64> = db
                .query_row(
                    "SELECT run_id FROM dungeon_seats WHERE char_id=?1 AND active=1
                     UNION SELECT run_id FROM dungeon_visits WHERE char_id=?1 LIMIT 1",
                    [id.0],
                    |r| r.get(0),
                )
                .optional()?;
            if run != (shard < 0).then(|| shard.unsigned_abs()) {
                return Err(INVALID.into());
            }
            let n = db.execute(
                "INSERT INTO character_lease(realm_id,char_id,account_id,epoch,lease,shard,home)
                 SELECT realm_id,char_id,account_id,?,1,?,? FROM characters WHERE char_id=? AND account_id=?
                 ON CONFLICT(char_id) DO UPDATE SET lease=lease+1,epoch=excluded.epoch
                 WHERE prepared=0 AND lease<9223372036854775807",
                params![epoch, shard, home, id.0, owner.0],
            )?;
            if n != 1 {
                return Err(INVALID.into());
            }
            Ok(current(db, id)?.ok_or(INVALID)?)
        })
        .await
    }

    /// Field movement, retriable with exactly the same order. Private runs
    /// are entered and released only inside the dungeon writer operations.
    pub async fn handoff(
        &self,
        order: TravelOrder,
        destination: i64,
    ) -> Result<TravelReceipt, StoreError> {
        let submitted = std::time::Instant::now();
        self.write(move |db| {
            if submitted.elapsed() >= RESERVATION
                || !(0..=262_143).contains(&destination)
                || order.source.shard < 0
                || order.combat.is_some()
            {
                return Err(INVALID.into());
            }
            transfer(db, order, destination, false)
        })
        .await
    }

    /// Recheck both the socket epoch and the current destination generation
    /// at publication. A stale seat cannot become live after a concurrent rejoin.
    pub async fn active_shard_leases(
        &self,
        seats: Vec<ShardLease>,
    ) -> Result<std::collections::BTreeSet<CharId>, StoreError> {
        self.read(move |db| {
            if seats.len() > 4 {
                return Err(INVALID.into());
            }
            let mut active = std::collections::BTreeSet::new();
            for lease in seats {
                if current(db, lease.saved)? == Some(lease)
                    && identities::epoch(db, lease.owner)? == lease.epoch
                {
                    active.insert(lease.saved);
                }
            }
            Ok(active)
        })
        .await
    }

    /// Retrieve the receipt that advanced a particular generation.
    pub async fn travel_receipt(&self, source: ShardLease) -> Result<TravelReceipt, StoreError> {
        self.read(move |db| {
            let data: String = db
                .query_row(
                    "SELECT receipt FROM travel_receipt WHERE realm_id=(
                         SELECT realm_id FROM characters WHERE char_id=?1 AND account_id=?2
                     ) AND char_id=?1 AND source_lease=?3",
                    params![source.saved.0, source.owner.0, source.generation],
                    |r| r.get(0),
                )
                .optional()?
                .ok_or(INVALID)?;
            let receipt: TravelReceipt = serde_json::from_str(&data)?;
            if receipt.lease.owner != source.owner
                || receipt.lease.saved != source.saved
                || receipt.lease.epoch != source.epoch
                || source.generation.checked_add(1) != Some(receipt.lease.generation)
            {
                return Err(INVALID.into());
            }
            Ok(receipt)
        })
        .await
    }
}

fn transfer(
    db: &Connection,
    order: TravelOrder,
    destination: i64,
    release: bool,
) -> DbResult<TravelReceipt> {
    let s = order.source;
    if destination == s.shard || !release && identities::epoch(db, s.owner)? != s.epoch {
        return Err(INVALID.into());
    }
    let id = s.saved.0;
    let digest = auth::crypto::sha256(&serde_json::to_vec(&(order, destination))?);
    let hero = repository::character(db, s.owner, s.saved, false)?;
    let realm = hero.realm_id;
    let previous = db
        .prepare_cached(
            "SELECT digest,receipt FROM travel_receipt
        WHERE realm_id=? AND char_id=? AND source_lease=?",
        )?
        .query_row(params![realm, id, s.generation], |r| {
            Ok((r.get::<_, Vec<u8>>(0)?, r.get::<_, String>(1)?))
        })
        .optional()?;
    if let Some((hash, data)) = previous {
        if hash != digest {
            return Err(INVALID.into());
        }
        return Ok(serde_json::from_str(&data)?);
    }
    let generation = s.generation.checked_add(1).ok_or(INVALID)?;
    let home = if destination < 0 { s.home } else { destination };
    let lease = ShardLease {
        generation,
        shard: destination,
        home,
        ..s
    };
    let n = db.execute(
        "UPDATE character_lease SET prepared=1 WHERE realm_id=? AND char_id=? AND account_id=?
        AND epoch=? AND lease=? AND shard=? AND home=? AND prepared=0",
        params![realm, id, s.owner.0, s.epoch, s.generation, s.shard, s.home],
    )?;
    if n != 1 {
        return Err(INVALID.into());
    }
    position::save(db, vec![(s.owner, s.saved, order.position, order.visits)])?;
    let version = db.query_row(
        "UPDATE characters SET version=version+1 WHERE char_id=? AND account_id=?
        AND version<9223372036854775807 RETURNING version",
        params![id, s.owner.0],
        |r| r.get::<_, u64>(0),
    )?;
    let receipt = TravelReceipt {
        lease,
        position: order.position,
        combat: order.combat,
        version,
        satchel: SATCHEL_ITEMS.map(|key| {
            u16::try_from(hero.inventory.get(key).copied().unwrap_or_default()).unwrap_or(u16::MAX)
        }),
        samples: hero
            .milestones
            .get("dawnbreak_sample_mask")
            .copied()
            .unwrap_or_default(),
    };
    record(db, &realm, s.generation, digest, &receipt)?;
    Ok(receipt)
}

fn record(
    db: &Connection,
    realm: &str,
    prior: u64,
    digest: [u8; 32],
    receipt: &TravelReceipt,
) -> DbResult<()> {
    let lease = receipt.lease;
    let n = db.execute(
        "UPDATE character_lease SET prepared=0,lease=?,shard=?,home=?
         WHERE char_id=? AND lease=? AND prepared=1",
        params![
            lease.generation,
            lease.shard,
            lease.home,
            lease.saved.0,
            prior
        ],
    )?;
    if n != 1 {
        return Err(INVALID.into());
    }
    db.execute(
        "INSERT INTO travel_receipt VALUES(?,?,?,?,?,?,?,unixepoch())",
        params![
            realm,
            lease.saved.0,
            prior,
            digest,
            lease.shard,
            receipt.version,
            serde_json::to_string(receipt)?
        ],
    )?;
    Ok(())
}

pub(super) fn enter(
    db: &Connection,
    run: u64,
    seats: &[(CharId, AccountId)],
    mut orders: Vec<TravelOrder>,
) -> DbResult<Vec<TravelReceipt>> {
    if orders.is_empty()
        && seats
            .iter()
            .all(|&(id, _)| matches!(current(db, id), Ok(None)))
    {
        return Ok(vec![]);
    }
    if orders.is_empty() || orders.len() != seats.len() || orders.len() > 4 {
        return Err(INVALID.into());
    }
    orders.sort_unstable_by_key(|o| o.source.saved);
    if orders
        .windows(2)
        .any(|p| p[0].source.saved == p[1].source.saved)
    {
        return Err(INVALID.into());
    }
    let code = -i64::try_from(run).map_err(|_| INVALID)?;
    let first = orders[0];
    orders
        .into_iter()
        .map(|order| {
            if order.combat.is_none()
                || order.combat != first.combat
                || order.source.shard < 0
                || order.source.shard != first.source.shard
                || !seats.contains(&(order.source.saved, order.source.owner))
            {
                return Err(INVALID.into());
            }
            transfer(db, order, code, false)
        })
        .collect()
}

// Release may be the result of a server timeout after an account logout.
// It never admits a socket or grants an item. Rejoin still checks the epoch.
pub(super) fn release(db: &Connection, run: u64, id: CharId) -> DbResult<()> {
    if let Some(source) = current(db, id)? {
        if source.shard >= 0 || source.shard.unsigned_abs() != run {
            return Err(INVALID.into());
        }
        let position = position::read(db, source.owner, id)?.ok_or(INVALID)?;
        transfer(
            db,
            TravelOrder {
                source,
                position,
                combat: None,
                visits: 0,
            },
            source.home,
            true,
        )?;
    }
    Ok(())
}

pub(super) fn abandon(db: &Connection, run: u64) -> DbResult<()> {
    let seats = db
        .prepare_cached(
            "SELECT char_id FROM dungeon_seats WHERE run_id=? AND active=1 ORDER BY char_id",
        )?
        .query_map([run], |r| r.get::<_, u64>(0).map(CharId))?
        .collect::<Result<Vec<_>, _>>()?;
    for id in seats {
        release(db, run, id)?;
    }
    Ok(())
}
