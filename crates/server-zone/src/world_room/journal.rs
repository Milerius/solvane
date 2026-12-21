//! Ordinary fights use the same receipt namespace from placement to payout.
//! The actor is the only publisher. SQLite commits before a roster or turn is visible.

use super::{CharId, FreeWorldActor, MatchId, error_key, live_character, saved_character};
use server_db::{BattleKey, BattleWrite, DescentWrite, DropRates, DropTerms};
use sim_core::{ActiveBattle, BattleStatus, CombatRoom, DescentProgress, EncounterCheckpoint};
use std::{collections::BTreeMap, time::Duration};
use tokio::time::Instant;

const INVALID: &str = "combat_unavailable";

#[derive(Default)]
pub(super) struct Journal {
    pub(super) selected: Option<([u8; 32], DropRates)>,
    keys: BTreeMap<MatchId, BattleKey>,
    retired: Vec<BattleKey>,
    periodic: bool,
    retry_at: Option<Instant>,
}

impl Journal {
    pub fn key(&self, id: MatchId) -> Option<BattleKey> {
        self.keys.get(&id).copied()
    }

    pub fn forget(&mut self, id: MatchId) {
        self.keys.remove(&id);
    }

    pub fn tick(&mut self, tick: u64, ended: &[MatchId]) {
        self.periodic |= tick.is_multiple_of(100);
        for id in ended {
            if let Some(key) = self.keys.remove(id) {
                self.retired.push(key);
            }
        }
    }
}

pub(super) fn terms(b: &ActiveBattle, rates: DropRates) -> DropTerms {
    DropTerms {
        mob: b.mob_id(),
        version: b.content_version(),
        digest: b.rules().digest(),
        rates,
    }
}

impl FreeWorldActor {
    #[cfg(test)]
    pub(super) async fn recover_battles(&mut self) -> Result<(), &'static str> {
        let saved = self.accounts.db.active_battles().await.map_err(error_key)?;
        for (row, realm) in saved {
            let realm = auth::find_realm(&realm).ok_or("unknown_realm")?.id;
            self.restore_battle(row, realm).await?;
        }
        Ok(())
    }

    pub(super) async fn restore_battle(
        &mut self,
        row: BattleWrite,
        realm: &'static str,
    ) -> Result<(), &'static str> {
        let (version, state): (u16, EncounterCheckpoint) =
            serde_json::from_str(&row.checkpoint).map_err(|_| INVALID)?;
        let b = state.battle();
        let ids = row
            .seats
            .iter()
            .map(|(saved, _)| live_character(*saved))
            .collect::<Result<Vec<_>, _>>()?;
        if version != super::SAVE_SCHEMA
            || b.battle_id() != row.key.battle_id
            || !b.participants().eq(ids.iter().copied())
        {
            return Err(INVALID);
        }
        let (rates, scripts) = self
            .accounts
            .content
            .recover_pin(&self.accounts.db, b.rules())
            .await?;
        if self
            .accounts
            .db
            .battle_terms(row.key)
            .await
            .map_err(error_key)?
            != Some(terms(b, rates))
        {
            return Err(INVALID);
        }
        let managed = b.managed_run();
        state.restore(&mut self.world)?;
        if managed {
            self.hooks.pins.insert(row.key.battle_id, scripts);
        }
        for (id, (_, account)) in ids.into_iter().zip(row.seats) {
            self.disconnected.insert(id, (account, realm));
        }
        self.journal.keys.insert(row.key.battle_id, row.key);
        Ok(())
    }

    pub(super) async fn receipt_key(&mut self, id: MatchId) -> Result<BattleKey, &'static str> {
        if let Some(key) = self.journal.key(id) {
            return Ok(key);
        }
        let room_id = if let Some(existing) = self.receipt_room {
            existing
        } else {
            let accounts = &self.accounts;
            let room = accounts
                .write(accounts.db.reserve_room())
                .await
                .map_err(error_key)?;
            self.receipt_room = Some(room);
            room
        };
        Ok(BattleKey {
            room_id,
            battle_id: id,
        })
    }

    fn snapshot(&self, b: &ActiveBattle, key: BattleKey) -> Result<BattleWrite, &'static str> {
        let seats = b
            .participants()
            .map(|live| {
                let (owner, _) = self.member(live).ok_or(INVALID)?;
                Ok((saved_character(live), owner))
            })
            .collect::<Result<Vec<_>, &'static str>>()?;
        let state = EncounterCheckpoint::capture(&self.world, b);
        let checkpoint =
            serde_json::to_string(&(super::SAVE_SCHEMA, state)).map_err(|_| INVALID)?;
        Ok(BattleWrite {
            key,
            seats,
            checkpoint,
        })
    }

    pub(super) async fn save_encounter(&mut self, b: &ActiveBattle) -> Result<(), &'static str> {
        #[cfg(test)]
        let _clock = super::tests::hold_clock_for_writer();
        let id = b.battle_id();
        let key = self.receipt_key(id).await?;
        let active = b.status() == BattleStatus::Active;
        // Keep this admission boundary exclusive. A tick cannot move the patrol
        // or expire a previous seat between validation and durable publication.
        let accounts = &self.accounts;
        if active {
            let snapshot = self.snapshot(b, key)?;
            if self.journal.key(id).is_some() {
                accounts
                    .write(accounts.db.checkpoint_battles(vec![snapshot], vec![]))
                    .await
            } else {
                let (digest, rates) = self.journal.selected.ok_or(INVALID)?;
                if digest != b.rules().digest() {
                    return Err(INVALID);
                }
                accounts
                    .write(accounts.db.admit_battle(snapshot, terms(b, rates)))
                    .await
            }
        } else {
            accounts
                .write(accounts.db.checkpoint_battles(vec![], vec![key]))
                .await
        }
        .map_err(error_key)?;
        if active {
            self.journal.keys.insert(id, key);
        } else {
            self.journal.forget(id);
        }
        Ok(())
    }

    // Keep failed work pending. A burst of unrelated inputs must not trigger
    // one complete journal rewrite and log entry per input during an outage.
    // Individual commands and the final drain always bypass this retry delay.
    pub(super) async fn periodic_checkpoint(&mut self) {
        if self.journal.retry_at.is_some_and(|at| Instant::now() < at) {
            return;
        }
        self.journal.retry_at = self.flush_battles(false).await.err().map(|error| {
            eprintln!("Battle checkpoint deferred: {error}");
            Instant::now() + Duration::from_secs(1)
        });
    }

    pub(super) async fn flush_battles(&mut self, force: bool) -> Result<(), &'static str> {
        let mut writes = vec![];
        let mut descents = vec![];
        if force || self.journal.periodic {
            for b in self.world.resource::<CombatRoom>().battles() {
                let d = b.dungeon();
                if d.run == 0 {
                    let key = self.journal.key(b.battle_id()).ok_or(INVALID)?;
                    writes.push(self.snapshot(b, key)?);
                } else {
                    let state = DescentProgress::capture(&self.world, b)?;
                    descents.push(DescentWrite {
                        run: d.run,
                        revision: d.revision,
                        progress: serde_json::to_string(&(super::SAVE_SCHEMA, state))
                            .map_err(|_| INVALID)?,
                    });
                }
            }
        }
        if !writes.is_empty() || !descents.is_empty() || !self.journal.retired.is_empty() {
            #[cfg(test)]
            let _clock = super::tests::hold_clock_for_writer();
            let retired = self.journal.retired.clone();
            self.accounts
                .write(self.accounts.db.checkpoint_world(writes, retired, descents))
                .await
                .map_err(error_key)?;
            self.journal.retired.clear();
        }
        self.journal.periodic = false;
        Ok(())
    }

    pub(super) async fn show_placement(
        &mut self,
        id: CharId,
        battle: ActiveBattle,
    ) -> Result<(), &'static str> {
        self.save_encounter(&battle).await?;
        if battle.managed_run() {
            let (_, scripts) = self
                .accounts
                .content
                .recover_pin(&self.accounts.db, battle.rules())
                .await?;
            self.hooks.pins.entry(battle.battle_id()).or_insert(scripts);
        }
        sim_core::commit_placement(&mut self.world, id, battle.clone())?;
        if let Some((&socket, _)) = self.sessions.iter().find(|(_, s)| s.character == Some(id)) {
            self.stop_watching(socket);
        }
        self.broadcast_battle(&battle, &[]);
        Ok(())
    }
}
