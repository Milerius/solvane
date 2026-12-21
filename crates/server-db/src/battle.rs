//! Durable, single-writer snapshots. Entity handles never cross this boundary.
//! The caller owns the versioned payload. SQLite owns the reservation and seats.

use crate::sql::CachedSql;
use crate::{DbReactor, DbResult, dungeon::require_idle};
use auth::StoreError;
use kernel::{AccountId, CharId, MatchId};
use rusqlite::{Connection, params};

const INVALID: StoreError = StoreError::InvalidTransaction;

/// Receipt identity, stable even when a zone restarts.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct BattleKey {
    /// Allocated by the persistent room sequence.
    pub room_id: i64,
    /// Zone-local combat ID.
    pub battle_id: MatchId,
}

/// One complete ordinary encounter or unpaid dungeon placement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BattleWrite {
    /// Settlement identity.
    pub key: BattleKey,
    /// Saved character IDs with their account owners, in readiness order.
    pub seats: Vec<(CharId, AccountId)>,
    /// Versioned deterministic state and patrol clocks.
    pub checkpoint: String,
}

/// Recovery also reads the authoritative realm, outside the opaque checkpoint.
pub type SavedBattle = (BattleWrite, String);

/// A paid floor's mutable walk cells and clocks between command revisions.
#[derive(Clone, Debug)]
pub struct DescentWrite {
    /// Persistent run key.
    pub run: u64,
    /// Last committed action, never an increment.
    pub revision: u64,
    /// Opaque versioned simulation supplement.
    pub progress: String,
}

impl DescentWrite {
    fn save(self, db: &Connection) -> DbResult<()> {
        if !(1..=4096).contains(&self.progress.len()) {
            return Err(INVALID.into());
        }
        let changed = db.execute_cached(
            "INSERT INTO dungeon_progress(run_id,revision,progress)
             SELECT run_id,revision,? FROM dungeon_runs AS r
              WHERE run_id=? AND revision=? AND (
                (result=0 AND EXISTS(SELECT 1 FROM dungeon_seats WHERE run_id=r.run_id AND active=1))
                OR (result=1 AND EXISTS(SELECT 1 FROM dungeon_visits WHERE run_id=r.run_id)))
             ON CONFLICT(run_id) DO UPDATE SET revision=excluded.revision,progress=excluded.progress",
            params![self.progress, self.run,self.revision],
        )?;
        if changed != 1 {
            return Err(INVALID.into());
        }
        Ok(())
    }
}

impl BattleKey {
    pub(super) fn remove(self, db: &Connection) -> DbResult<()> {
        db.execute_cached(
            "DELETE FROM active_battles WHERE room_id=? AND battle_id=?",
            params![self.room_id, self.battle_id.0],
        )?;
        Ok(())
    }

    fn seats(self, db: &Connection) -> DbResult<(Vec<(CharId, AccountId)>, String)> {
        let mut stmt = db.prepare_cached(
            "SELECT char_id,account_id,realm_id FROM active_battle_seats
             JOIN characters USING(char_id) WHERE room_id=? AND battle_id=? ORDER BY seat",
        )?;
        let mut rows = stmt.query(params![self.room_id, self.battle_id.0])?;
        let mut seats = Vec::new();
        let mut realm = None;
        while let Some(row) = rows.next()? {
            let name: String = row.get(2)?;
            if realm.as_ref().is_some_and(|s| s != &name) {
                return Err(INVALID.into());
            }
            realm = Some(name);
            let owner = AccountId(row.get(1)?);
            if seats.iter().any(|&(_, account)| account == owner) {
                return Err(INVALID.into());
            }
            seats.push((CharId(row.get(0)?), owner));
        }
        Ok((seats, realm.ok_or(INVALID)?))
    }

    pub(super) fn transfer(self, db: &Connection, members: &[(CharId, AccountId)]) -> DbResult<()> {
        if self.seats(db)?.0 != members {
            return Err(INVALID.into());
        }
        self.remove(db)
    }
}

impl BattleWrite {
    pub(super) fn save(&self, db: &Connection) -> DbResult<()> {
        let BattleKey { room_id, battle_id } = self.key;
        if room_id <= 0
            || battle_id.0 == 0
            || !(1..=4).contains(&self.seats.len())
            || !(1..=262_144).contains(&self.checkpoint.len())
            || db
                .prepare_cached("SELECT 1 FROM party_results WHERE room_id=? AND battle_id=?")?
                .exists(params![room_id, battle_id.0])?
        {
            return Err(INVALID.into());
        }
        // Replace the entire roster in this command's savepoint. Failure restores
        // both the previous state and every old seat, even on a partial join.
        db.execute_cached(
            "INSERT INTO active_battles(room_id,battle_id,checkpoint) VALUES(?,?,?)
             ON CONFLICT(room_id,battle_id) DO UPDATE SET checkpoint=excluded.checkpoint",
            params![room_id, battle_id.0, self.checkpoint],
        )?;
        db.execute_cached(
            "DELETE FROM active_battle_seats WHERE room_id=? AND battle_id=?",
            params![room_id, battle_id.0],
        )?;
        for (seat, &(hero, owner)) in self.seats.iter().enumerate() {
            if self.seats[..seat].iter().any(|&(_, a)| a == owner) {
                return Err(INVALID.into());
            }
            require_idle(db, hero)?;
            let changed = db.execute_cached(
                "INSERT INTO active_battle_seats(room_id,battle_id,seat,char_id)
                 SELECT ?,?,?,char_id FROM characters WHERE char_id=? AND account_id=?",
                params![room_id, battle_id.0, seat, hero.0, owner.0],
            )?;
            if changed != 1 {
                return Err(INVALID.into());
            }
        }
        self.key.seats(db)?;
        Ok(())
    }
}

impl DbReactor {
    /// Commit all checkpoints and expired reservations or none.
    pub async fn checkpoint_battles(
        &self,
        writes: Vec<BattleWrite>,
        retired: Vec<BattleKey>,
    ) -> Result<(), StoreError> {
        self.checkpoint_world(writes, retired, vec![]).await
    }

    /// Commit all ordinary reservations and paid progress at one tick barrier.
    pub async fn checkpoint_world(
        &self,
        writes: Vec<BattleWrite>,
        retired: Vec<BattleKey>,
        descents: Vec<DescentWrite>,
    ) -> Result<(), StoreError> {
        self.write(move |db| {
            for key in retired {
                key.remove(db)?;
            }
            for write in writes {
                write.save(db)?;
            }
            for floor in descents {
                floor.save(db)?;
            }
            Ok(())
        })
        .await
    }

    /// Restore in match order before the first admission.
    pub async fn active_battles(&self) -> Result<Vec<SavedBattle>, StoreError> {
        self.read(|db| {
            let mut statement = db.prepare_cached(
                "SELECT room_id,battle_id,checkpoint FROM active_battles ORDER BY battle_id",
            )?;
            let mut rows = statement.query([])?;
            let mut battles = Vec::new();
            while let Some(row) = rows.next()? {
                let key = BattleKey {
                    room_id: row.get(0)?,
                    battle_id: MatchId(row.get(1)?),
                };
                let (seats, realm) = key.seats(db)?;
                battles.push((
                    BattleWrite {
                        key,
                        seats,
                        checkpoint: row.get(2)?,
                    },
                    realm,
                ));
            }
            Ok(battles)
        })
        .await
    }
}
