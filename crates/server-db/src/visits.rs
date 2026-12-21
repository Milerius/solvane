//! Pending ceremonies have no right to settle or recalculate rewards.
use crate::sql::CachedSql;
use crate::{Chest, DbReactor, DropTerms, drops::Plan, repository::character};
use auth::StoreError;
use kernel::{AccountId, CharId};
use rusqlite::OptionalExtension;
use std::collections::BTreeMap;

/// One writer read of a paid run, its outstanding seats and its original terms.
pub struct SavedDescent {
    /// Persistent run key, independent of the current simulation lease.
    pub run: u64,
    /// Last committed run revision.
    pub revision: u64,
    /// Dungeon entrance.
    pub mob: u8,
    /// Resonance tier at admission.
    pub tier: u8,
    /// Portable simulation checkpoint.
    pub checkpoint: String,
    /// Pose and timer supplement for this exact revision, if a tick saved one.
    pub progress: Option<String>,
    /// A cleared run can only restore the chest ceremony.
    pub settled: bool,
    /// Remaining characters, their owners and private reveal bits.
    pub seats: BTreeMap<CharId, (AccountId, bool)>,
    /// Runs admitted before content generations have no draw plan.
    pub terms: Option<DropTerms>,
}

impl SavedDescent {
    fn read(db: &rusqlite::Connection, id: CharId) -> crate::DbResult<Option<Self>> {
        let mut query = db.prepare_cached(
            "SELECT run_id,revision,mob,tier,checkpoint,result,
              (SELECT progress FROM dungeon_progress p WHERE p.run_id=dungeon_runs.run_id
                 AND p.revision=dungeon_runs.revision)
             FROM dungeon_runs
             JOIN dungeon_seats USING(run_id) LEFT JOIN dungeon_visits USING(run_id,char_id)
             WHERE char_id=? AND (active=1 OR opened IS NOT NULL)",
        )?;
        let mut rows = query.query([id.0])?;
        let Some(row) = rows.next()? else {
            return Ok(None);
        };
        let run = row.get(0)?;
        let result: u8 = row.get(5)?;
        let saved = Self {
            run,
            revision: row.get(1)?,
            mob: row.get(2)?,
            tier: row.get(3)?,
            checkpoint: row.get(4)?,
            progress: row.get(6)?,
            settled: result == 1,
            seats: BTreeMap::new(),
            terms: Plan::dungeon(db, run)?.map(|p| p.terms),
        };
        if result > 1 || rows.next()?.is_some() {
            return Err(StoreError::InvalidTransaction.into());
        }
        Ok(Some(saved))
    }

    fn roster(&mut self, db: &rusqlite::Connection, realm: &str) -> crate::DbResult<()> {
        let mut query = db.prepare_cached(
            "SELECT char_id,account_id,realm_id,active,opened FROM dungeon_seats
             LEFT JOIN characters USING(char_id) LEFT JOIN dungeon_visits USING(run_id,char_id)
             WHERE run_id=?",
        )?;
        let mut rows = query.query([self.run])?;
        while let Some(row) = rows.next()? {
            let opened: Option<bool> = row.get(4)?;
            if row.get::<_, bool>(3)? == self.settled || (!self.settled && opened.is_some()) {
                return Err(StoreError::InvalidTransaction.into());
            }
            if self.settled && opened.is_none() {
                continue;
            }
            if row.get::<_, String>(2)? != realm || self.seats.len() >= 4 {
                return Err(StoreError::InvalidTransaction.into());
            }
            let seat = (AccountId(row.get(1)?), opened.unwrap_or(false));
            if self.seats.values().any(|&(owner, _)| owner == seat.0) {
                return Err(StoreError::InvalidTransaction.into());
            }
            self.seats.insert(CharId(row.get(0)?), seat);
        }
        Ok(())
    }
}

impl DbReactor {
    /// Recover only a run owned by this character. Never mix a cleared visit
    /// and an active checkpoint from two different writer commands.
    pub async fn saved_descent(
        &self,
        owner: AccountId,
        id: CharId,
    ) -> Result<Option<SavedDescent>, StoreError> {
        self.read(move |db| {
            let hero = character(db, owner, id, false)?;
            let Some(mut saved) = SavedDescent::read(db, id)? else {
                return Ok(None);
            };
            saved.roster(db, &hero.realm_id)?;
            if !saved.seats.contains_key(&id) {
                return Err(StoreError::InvalidTransaction.into());
            }
            Ok(Some(saved))
        })
        .await
    }
    /// Recover the exact checkpoint, remaining visits and private reveal bits.
    pub async fn visit(
        &self,
        owner: AccountId,
        id: CharId,
    ) -> Result<Option<(String, Vec<(CharId, bool)>)>, StoreError> {
        self.read(move |db| {
            character(db, owner, id, false)?;
            let row = db
                .row_cached(
                    "SELECT run_id,checkpoint FROM dungeon_visits JOIN dungeon_runs USING(run_id)
                 WHERE char_id=? ORDER BY run_id DESC LIMIT 1",
                    [id.0],
                    crate::sql::pair::<u64, _>,
                )
                .optional()?;
            let Some((run, checkpoint)) = row else {
                return Ok(None);
            };
            let members = db
                .prepare_cached("SELECT char_id,opened FROM dungeon_visits WHERE run_id=?")?
                .query_map([run], |r| Ok((CharId(r.get(0)?), r.get(1)?)))?
                .collect::<Result<Vec<_>, _>>()?;
            Ok(Some((checkpoint, members)))
        })
        .await
    }
    /// Reveal once, replay read-only thereafter, or end just this seat's visit.
    pub async fn visit_chest(
        &self,
        owner: AccountId,
        id: CharId,
        run: u64,
        leave: bool,
    ) -> Result<(Chest, bool), StoreError> {
        self.write(move |db| {
            character(db, owner, id, false)?;
            let seat = [run, id.0];
            let (json, opened) = db.row_cached(
                "SELECT receipt,opened FROM dungeon_visits JOIN dungeon_seats USING(run_id,char_id)
                 WHERE run_id=? AND char_id=? AND active=0",
                seat, crate::sql::pair::<String, bool>,
            ).optional()?.ok_or(StoreError::InvalidTransaction)?;
            if leave {
                crate::travel::release(db, run, id)?;
                db.execute_cached(
                    "DELETE FROM dungeon_visits WHERE run_id=? AND char_id=?",
                    seat,
                )?;
                db.execute_cached(
                    "DELETE FROM dungeon_progress WHERE run_id=?1 AND NOT EXISTS
                     (SELECT 1 FROM dungeon_visits WHERE run_id=?1)",
                    [run],
                )?;
            } else if !opened {
                db.execute_cached(
                    "UPDATE dungeon_visits SET opened=1 WHERE run_id=? AND char_id=?",
                    seat,
                )?;
            }
            Ok((serde_json::from_str(&json)?, !opened))
        })
        .await
    }
}
