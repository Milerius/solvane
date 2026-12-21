//! Durable run boundary. The room stages a full deterministic checkpoint and
//! the single writer commits it together with any charges or personal chests.
use crate::{DbReactor, DbResult, drops::Plan, gameplay::edit, repository::character};
use auth::{Character, CharacterSummary, StoreError};
use kernel::{
    AccountId, CharId,
    dungeon::{SILENT_CRYPT, TONICS, key},
};
use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;

const INVALID: StoreError = StoreError::InvalidTransaction;
mod chest;
pub use chest::{Chest, rare_pool, reward_percent, track_percent};

/// Access independent of the current location. Keys are checked again at entry.
#[derive(Serialize, Debug)]
pub struct DungeonAccess {
    /// Encounter ID.
    pub mob: u8,
    /// Free first descent is available.
    pub story: bool,
    /// Highest unlocked replay difficulty, zero if locked.
    pub max_tier: u8,
    /// Bound inventory ID.
    pub key: &'static str,
    /// Remaining stock.
    pub keys: u32,
}

fn progress(mob: u8) -> &'static str {
    if mob == SILENT_CRYPT {
        "dawnbreak_crypt_tier"
    } else {
        "belfry_tier"
    }
}

/// One policy for HTTP, room admission and the writer's final check.
pub fn dungeon_access(sheet: &CharacterSummary, mob: u8) -> Option<DungeonAccess> {
    let key = key(mob)?;
    let done = |k: &str| sheet.milestones.get(k) == Some(&1);
    let (eligible, clear, replay) = if mob == SILENT_CRYPT {
        let won = done("dawnbreak_crypt_clear") || done("quest_done:dawnbreak_crypt_clear");
        (sheet.level >= 4, won, won)
    } else {
        (
            ["quest_done:Q1.3", "quest_done:Q2.2", "quest_done:Q2.4"]
                .iter()
                .all(|k| done(k)),
            done("belfry_cleared"),
            done("quest_done:Q3.1"),
        )
    };
    let tier = sheet
        .milestones
        .get(progress(mob))
        .copied()
        .unwrap_or_default();
    let max_tier = if eligible && clear && replay {
        u8::try_from(tier.min(2) + 1).ok()?
    } else {
        0
    };
    Some(DungeonAccess {
        mob,
        story: eligible && !clear,
        max_tier,
        key,
        keys: sheet.inventory.get(key).copied().unwrap_or_default(),
    })
}

impl DungeonAccess {
    /// Reject a missing key separately from a locked mode.
    pub fn check(&self, tier: u8) -> Result<(), StoreError> {
        if tier > self.max_tier || (tier == 0 && !self.story) {
            return Err(INVALID);
        }
        if tier > 0 && self.keys == 0 {
            return Err(StoreError::ItemNotOwned);
        }
        Ok(())
    }
}

/// Server-generated effects. No reward amount or inventory name comes from a client.
#[derive(Serialize)]
pub enum RunEvent {
    /// Verified saved seats in initiative order.
    Enter(Vec<(CharId, AccountId)>),
    /// Action without inventory effects.
    Advance,
    /// Saved actor ID and tonic recipe.
    Drink(CharId, u8),
    /// Legacy victory with the original multiplier.
    Victory,
    /// Version 12 terminal evidence. Owners are saved character IDs.
    Clear {
        /// Heroes who struck from the rear.
        rear: Vec<CharId>,
        /// The encounter objective succeeded.
        challenge: bool,
        /// Material or experience track.
        loot: bool,
    },
    /// Release all seats without a refund.
    Abandon,
}

/// Next committed state. The room owns the versioned contents of the board.
pub struct DungeonWrite {
    /// Writer-issued unique ID.
    pub run: u64,
    /// First Ready is one, consecutive thereafter.
    pub revision: u64,
    /// Encounter ID.
    pub mob: u8,
    /// Locked difficulty.
    pub tier: u8,
    /// Current chamber.
    pub room: u8,
    /// Serialized native combat state.
    pub checkpoint: String,
    /// Effect correlated to this exact revision.
    pub event: RunEvent,
}

pub(super) fn debit(hero: &mut Character, item: &str, qty: u32) -> Result<(), StoreError> {
    let count = hero
        .inventory
        .get_mut(item)
        .ok_or(StoreError::ItemNotOwned)?;
    *count = count.checked_sub(qty).ok_or(StoreError::ItemNotOwned)?;
    if *count == 0 {
        hero.inventory.remove(item);
    }
    Ok(())
}

impl DungeonWrite {
    fn enter(
        &self,
        db: &Connection,
        seats: &[(CharId, AccountId)],
        plan: Option<&Plan>,
    ) -> DbResult<()> {
        if self.revision != 1 || self.room != 1 || seats.is_empty() || seats.len() > 4 {
            return Err(INVALID.into());
        }
        if let Some(plan) = plan {
            plan.attach(db, self.run, self.mob)?;
        }
        let mut realm = None;
        for (index, &(id, owner)) in seats.iter().enumerate() {
            if seats[..index].iter().any(|&(_, account)| account == owner) {
                return Err(INVALID.into());
            }
            let hero = character(db, owner, id, false)?;
            if realm.as_ref().is_some_and(|r| r != &hero.realm_id) {
                return Err(INVALID.into());
            }
            let access =
                dungeon_access(&crate::character_summary(&hero), self.mob).ok_or(INVALID)?;
            access.check(self.tier)?;
            realm = Some(hero.realm_id);
            require_idle(db, id)?;
            db.execute(
                "INSERT INTO dungeon_seats(run_id,char_id) VALUES(?,?)",
                params![self.run, id.0],
            )?;
            if self.tier == 3 && self.mob != SILENT_CRYPT {
                let draw = match plan {
                    Some(p) => u8::from(!p.awards(id, "amulet_unrung_heart")),
                    None => chest::legacy_draw(|| {
                        db.query_row("SELECT randomblob(1)", [], |r| r.get(0))
                    })?,
                };
                db.execute(
                    "INSERT INTO dungeon_draws VALUES(?,?,?)",
                    params![self.run, id.0, draw],
                )?;
            }
            if self.tier > 0 {
                edit(db, owner, id, |h| debit(h, access.key, 1))?;
            }
        }
        Ok(())
    }

    fn drink(&self, db: &Connection, id: CharId, code: u8) -> DbResult<()> {
        let (_, item, _) = TONICS.into_iter().find(|t| t.0 == code).ok_or(INVALID)?;
        if self.tier == 0
            || db.execute(
                "UPDATE dungeon_seats SET tonic=?
             WHERE run_id=? AND char_id=? AND active=1 AND tonic IS NULL",
                params![code, self.run, id.0],
            )? != 1
        {
            return Err(INVALID.into());
        }
        let owner = db.query_row(
            "SELECT account_id FROM characters WHERE char_id=?",
            [id.0],
            |r| r.get(0),
        )?;
        edit(db, AccountId(owner), id, |hero| debit(hero, item, 1))?;
        Ok(())
    }

    fn settle(&self, db: &Connection) -> DbResult<()> {
        if self.room != 3 {
            return Err(INVALID.into());
        }
        let plan = Plan::dungeon(db, self.run)?;
        if let Some(p) = &plan {
            p.check_mob(self.mob)?;
        }
        // A missing character or an inactive seat cannot silently reduce a
        // party at payout. Read every enrolled seat in the same transaction.
        let mut q = db.prepare(
            "SELECT char_id,account_id,active FROM dungeon_seats LEFT JOIN characters USING(char_id)
             WHERE run_id=? ORDER BY char_id",
        )?;
        let seats = q
            .query_map([self.run], |r| {
                Ok((CharId(r.get(0)?), AccountId(r.get(1)?), r.get::<_, u8>(2)?))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        if !(1..=4).contains(&seats.len())
            || seats.iter().enumerate().any(|(i, &(_, owner, active))| {
                active != 1 || seats[..i].iter().any(|&(_, other, _)| owner == other)
            })
        {
            return Err(INVALID.into());
        }
        let ceremony = serde_json::from_str::<serde_json::Value>(&self.checkpoint)
            .is_ok_and(|v| v[1]["walk"]["chest"].is_object());
        let mut credit = crate::CombatCredit {
            group: seats.len() > 1,
            species: if self.mob == SILENT_CRYPT {
                (1 << 4) | (1 << 9) | (1 << 10) | (1 << 11)
            } else {
                0b11111 << 12
            },
            ..Default::default()
        };
        for (id, owner, _) in seats {
            if let RunEvent::Clear {
                rear, challenge, ..
            } = &self.event
            {
                credit.challenge = *challenge;
                credit.backstab = rear.contains(&id);
            }
            let heart = db
                .prepare_cached(
                    "SELECT 1 FROM dungeon_draws WHERE run_id=? AND char_id=? AND draw=0",
                )?
                .exists(params![self.run, id.0])?;
            if ceremony {
                db.execute(
                    "INSERT INTO dungeon_visits(run_id,char_id) VALUES(?,?)",
                    params![self.run, id.0],
                )?;
            }
            let mut receipt = None;
            edit(db, owner, id, |hero| {
                credit.apply(hero);
                let mut chest = self.reward(hero, plan.as_ref())?;
                let key = "amulet_unrung_heart";
                if heart && !hero.inventory.contains_key(key) {
                    hero.inventory.insert(key.into(), 1);
                    chest.items.push((key.into(), 1));
                }
                receipt = Some(chest);
                Ok(())
            })?;
            if !ceremony {
                crate::travel::release(db, self.run, id)?;
            }
            db.execute(
                "UPDATE dungeon_seats SET active=0,receipt=? WHERE run_id=? AND char_id=?",
                params![serde_json::to_string(&receipt)?, self.run, id.0],
            )?;
        }
        Ok(())
    }

    fn save(self, db: &Connection, plan: Option<&Plan>) -> DbResult<()> {
        if self.run == 0
            || self.tier > 3
            || !(1..=3).contains(&self.room)
            || !(1..=262_144).contains(&self.checkpoint.len())
        {
            return Err(INVALID.into());
        }
        let event = serde_json::to_string(&(self.room, &self.event))?;
        let previous = db
            .query_row(
                "SELECT revision,checkpoint,event,mob,tier,result FROM dungeon_runs WHERE run_id=?",
                [self.run],
                |r| {
                    Ok((
                        r.get::<_, u64>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, u8>(3)?,
                        r.get::<_, u8>(4)?,
                        r.get::<_, u8>(5)?,
                    ))
                },
            )
            .optional()?;
        if let Some((rev, checkpoint, old, mob, tier, result)) = previous {
            if mob != self.mob || tier != self.tier {
                return Err(INVALID.into());
            }
            if rev == self.revision && checkpoint == self.checkpoint && old == event {
                return Ok(());
            }
            if rev + 1 != self.revision || result != 0 || matches!(self.event, RunEvent::Enter(_)) {
                return Err(INVALID.into());
            }
        } else if !matches!(self.event, RunEvent::Enter(_)) {
            return Err(INVALID.into());
        }
        let result = match &self.event {
            RunEvent::Enter(seats) => {
                db.execute("INSERT INTO dungeon_runs(run_id,mob,tier,revision,checkpoint,event) VALUES(?,?,?,?,?,?)",
                    params![self.run,self.mob,self.tier,self.revision,self.checkpoint,event])?;
                return self.enter(db, seats, plan);
            }
            RunEvent::Advance => 0,
            RunEvent::Drink(id, code) => {
                self.drink(db, *id, *code)?;
                0
            }
            RunEvent::Victory | RunEvent::Clear { .. } => {
                self.settle(db)?;
                1
            }
            RunEvent::Abandon => {
                crate::travel::abandon(db, self.run)?;
                db.execute(
                    "UPDATE dungeon_seats SET active=0 WHERE run_id=?",
                    [self.run],
                )?;
                2
            }
        };
        db.execute(
            "UPDATE dungeon_runs SET revision=?,checkpoint=?,event=?,result=? WHERE run_id=?",
            params![self.revision, self.checkpoint, event, result, self.run],
        )?;
        db.execute("DELETE FROM dungeon_progress WHERE run_id=?", [self.run])?;
        Ok(())
    }
}

pub(super) fn require_idle(db: &Connection, id: CharId) -> DbResult<()> {
    if db
        .prepare_cached("SELECT 1 FROM dungeon_seats WHERE char_id=?1 AND active=1 UNION ALL SELECT 1 FROM dungeon_visits WHERE char_id=?1 UNION ALL SELECT 1 FROM active_battle_seats WHERE char_id=?1")?
        .exists([id.0])?
    {
        return Err(INVALID.into());
    }
    Ok(())
}

impl DbReactor {
    /// Allocate the ID and freeze current sheets in the same writer
    /// savepoint as all charges. Failed admissions consume no sequence.
    pub async fn start_dungeon<T: Send + 'static>(
        &self,
        seats: Vec<(CharId, AccountId)>,
        stage: impl FnOnce(u64, Vec<crate::Build>) -> Result<(DungeonWrite, T), StoreError>
        + Send
        + 'static,
    ) -> Result<T, StoreError> {
        self.start_reserved_dungeon(None, seats, stage).await
    }

    /// Transfer an unpaid placement to a paid run in the same writer savepoint.
    pub async fn start_reserved_dungeon<T: Send + 'static>(
        &self,
        placement: Option<crate::BattleKey>,
        seats: Vec<(CharId, AccountId)>,
        stage: impl FnOnce(u64, Vec<crate::Build>) -> Result<(DungeonWrite, T), StoreError>
        + Send
        + 'static,
    ) -> Result<T, StoreError> {
        self.start_sharded_dungeon(placement, seats, Vec::new(), stage)
            .await
            .map(|p| p.0)
    }

    /// The debits, paid board, ownership fences and every travel receipt
    /// either commit together or roll back together.
    pub async fn start_sharded_dungeon<T: Send + 'static>(
        &self,
        placement: Option<crate::BattleKey>,
        seats: Vec<(CharId, AccountId)>,
        orders: Vec<crate::TravelOrder>,
        stage: impl FnOnce(u64, Vec<crate::Build>) -> Result<(DungeonWrite, T), StoreError>
        + Send
        + 'static,
    ) -> Result<(T, Vec<crate::TravelReceipt>), StoreError> {
        let submitted = std::time::Instant::now();
        self.write(move |db| {
            if placement.is_some_and(|key| orders.iter().any(|o| o.combat != Some(key.battle_id)))
                || !orders.is_empty() && submitted.elapsed() >= crate::travel::RESERVATION
            {
                return Err(StoreError::InvalidTransaction.into());
            }
            let plan = if let Some(key) = placement {
                let plan = Plan::encounter(db, key)?;
                key.transfer(db, &seats)?;
                plan
            } else {
                None
            };
            let run = db.query_row(
                "SELECT COALESCE(MAX(run_id),0)+1 FROM dungeon_runs",
                [],
                |row| row.get(0),
            )?;
            let heroes = seats
                .iter()
                .map(|&(id, owner)| {
                    character(db, owner, id, false).and_then(|h| crate::builds::project(db, &h))
                })
                .collect::<DbResult<Vec<_>>>()?;
            let (change, board) = stage(run, heroes)?;
            if change.run != run
                || (placement.is_some() && plan.is_none())
                || !matches!(&change.event, RunEvent::Enter(members) if *members == seats)
            {
                return Err(INVALID.into());
            }
            change.save(db, plan.as_ref())?;
            let receipts = crate::travel::enter(db, run, &seats, orders)?;
            Ok((board, receipts))
        })
        .await
    }

    /// Single savepoint for a staged board and every participating hero.
    pub async fn save_dungeon(&self, change: DungeonWrite) -> Result<(), StoreError> {
        self.write(move |db| change.save(db, None)).await
    }

    /// Restore the same run after a worker restart.
    pub async fn active_dungeon(
        &self,
        owner: AccountId,
        id: CharId,
    ) -> Result<Option<String>, StoreError> {
        self.read(move |db| {
            character(db, owner, id, false)?;
            Ok(db
                .query_row(
                    "SELECT checkpoint FROM dungeon_runs JOIN dungeon_seats USING(run_id)
                 WHERE char_id=? AND active=1",
                    [id.0],
                    |r| r.get(0),
                )
                .optional()?)
        })
        .await
    }

    /// A chest read cannot replay its grant.
    pub async fn last_chest(
        &self,
        owner: AccountId,
        id: CharId,
    ) -> Result<Option<Chest>, StoreError> {
        self.read(move |db| {
            character(db, owner, id, false)?;
            let receipt: Option<String> = db
                .query_row(
                    "SELECT receipt FROM dungeon_seats WHERE char_id=? AND receipt IS NOT NULL
                 ORDER BY run_id DESC LIMIT 1",
                    [id.0],
                    |r| r.get(0),
                )
                .optional()?;
            Ok(receipt.map(|s| serde_json::from_str(&s)).transpose()?)
        })
        .await
    }
}
