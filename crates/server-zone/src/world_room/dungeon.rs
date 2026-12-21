//! Bridge between the live combat lease and SQLite's saved seat identities.
use super::{FreeWorldActor, SocketId, saved_character};
use kernel::CharId;
use proto::WorldClientIntent as Intent;
use server_db::{DungeonWrite, RunEvent};
use sim_core::{ActiveBattle, BELFRY_DUNGEON, BattleAction, BattleStatus, CombatRoom};

type Admission = (u8, u8, Option<CharId>);

// v12 and v13 paid runs retain native rules and their original drawing policy
// across every subsequent checkpoint, without borrowing a new activation.
pub(super) const NATIVE_SAVE_SCHEMA: u16 = 0;

impl FreeWorldActor {
    pub(super) async fn combat_sheet(
        &mut self,
        socket: SocketId,
        id: CharId,
    ) -> Result<server_db::Build, &'static str> {
        let owner = self.sessions[&socket].owner.ok_or("invalid_session")?;
        let db = self.accounts.db.clone();
        let build = self
            .wait_for_db(Some(id), db.build(owner, saved_character(id)))
            .await?;
        let content = self.accounts.content.current();
        self.journal.selected = Some((content.rules.digest(), content.rates));
        self.world
            .resource_mut::<CombatRoom>()
            .activate(content.rules.clone());
        Ok(build)
    }

    pub(super) fn dungeon_request(
        &self,
        socket: SocketId,
        action: &Intent,
    ) -> Result<Option<Admission>, &'static str> {
        match *action {
            Intent::ChallengeMob(mob @ (BELFRY_DUNGEON | sim_core::SILENT_CRYPT)) => {
                Ok(Some((mob, 0, None)))
            }
            Intent::Descend { mob, tier } => Ok(Some((mob, tier, None))),
            Intent::JoinDungeon(host) => {
                let realm = self.sessions[&socket].realm_id;
                if !self
                    .sessions
                    .values()
                    .any(|s| s.character == Some(host) && s.realm_id == realm)
                {
                    return Err("combat_unavailable");
                }
                let b = self
                    .world
                    .resource::<CombatRoom>()
                    .battle(host)
                    .ok_or("combat_unavailable")?;
                Ok(Some((b.mob_id(), b.dungeon().tier, Some(host))))
            }
            _ => Ok(None),
        }
    }

    fn admission_seats(
        &self,
        next: &ActiveBattle,
    ) -> Result<Vec<(CharId, kernel::AccountId)>, &'static str> {
        next.participants()
            .map(|live| {
                let owner = self
                    .sessions
                    .values()
                    .find(|s| s.character == Some(live))
                    .and_then(|s| s.owner)
                    .ok_or("combat_unavailable")?;
                Ok((saved_character(live), owner))
            })
            .collect()
    }

    async fn enter_paid(
        &mut self,
        id: CharId,
        next: &mut ActiveBattle,
    ) -> Result<(), &'static str> {
        let accounts = self.accounts.clone();
        let owners = self.admission_seats(next)?;
        let poses = next
            .participants()
            .map(|live| {
                sim_core::player_state(&mut self.world, live)
                    .filter(|p| sim_core::at_gate(p, next.mob_id()))
                    .ok_or("combat_too_far")
            })
            .collect::<Result<Vec<_>, _>>()?;
        let (permit, orders) = self.reserve_run(&poses, next.battle_id())?;
        let mut board = next.clone();
        let start = accounts.db.start_sharded_dungeon(
            Some(
                self.journal
                    .key(next.battle_id())
                    .ok_or("combat_unavailable")?,
            ),
            owners.clone(),
            orders,
            move |run, sheets| {
                for (pose, sheet) in poses.iter().zip(sheets) {
                    board
                        .freeze_hero(pose, super::combat::stats(&sheet))
                        .map_err(|_| auth::StoreError::InvalidTransaction)?;
                }
                board.start_visit();
                let write = checkpoint(&mut board, run, RunEvent::Enter(owners))?;
                Ok((write, board))
            },
        );
        let (committed, receipts) = if permit.is_some() {
            accounts.write(start).await.map_err(super::error_key)?
        } else {
            self.wait_for_db(Some(id), accounts.write(start)).await?
        };
        *next = committed;
        self.journal.forget(next.battle_id());
        if let Some(permit) = permit {
            self.enter_run(permit, next, receipts)?;
        }
        Ok(())
    }

    pub(super) async fn persist_descent(
        &mut self,
        id: CharId,
        action: BattleAction,
        next: &mut ActiveBattle,
    ) -> Result<(), &'static str> {
        let accounts = self.accounts.clone();
        let run = next.dungeon().run;
        let event = if next.entering(action) {
            return self.enter_paid(id, next).await;
        } else if run == 0 {
            return self.save_encounter(next).await;
        } else if next.status() == BattleStatus::Retreat {
            RunEvent::Abandon
        } else {
            if next.status() == BattleStatus::Defeat {
                next.retry_wipe();
                next.explore(false);
            }
            match (next.status(), action) {
                (BattleStatus::Victory(_), _) if next.dungeon().room == 3 => RunEvent::Clear {
                    rear: next
                        .participants()
                        .filter(|&id| next.rear_strike(id))
                        .map(saved_character)
                        .collect(),
                    challenge: next.challenge_status() == sim_core::ChallengeStatus::Completed,
                    loot: next.loot_track(),
                },
                (_, BattleAction::UseTonic(code)) => RunEvent::Drink(saved_character(id), code),
                _ => RunEvent::Advance,
            }
        };
        let settled = matches!(event, RunEvent::Clear { .. });
        if matches!(next.status(), BattleStatus::Victory(_)) {
            next.explore(true);
        }
        let write = checkpoint(next, run, event).map_err(super::error_key)?;
        self.wait_for_db(Some(id), accounts.write(accounts.db.save_dungeon(write)))
            .await?;
        if settled {
            for live in next.participants() {
                if let Some(owner) = self
                    .sessions
                    .values()
                    .find(|s| s.character == Some(live))
                    .and_then(|s| s.owner)
                {
                    self.refresh_satchel(owner, saved_character(live)).await;
                }
            }
        }
        Ok(())
    }
}

pub(super) fn checkpoint(
    next: &mut ActiveBattle,
    run: u64,
    event: RunEvent,
) -> Result<DungeonWrite, auth::StoreError> {
    next.checkpoint(run)
        .map_err(|_| auth::StoreError::InvalidTransaction)?;
    let d = next.dungeon();
    let schema = if next.rules() == &sim_core::BattleRules::default() {
        NATIVE_SAVE_SCHEMA
    } else {
        super::SAVE_SCHEMA
    };
    Ok(DungeonWrite {
        run,
        revision: d.revision,
        mob: next.mob_id(),
        tier: d.tier,
        room: d.room,
        event,
        checkpoint: serde_json::to_string(&(schema, next))
            .map_err(|_| auth::StoreError::StorageUnavailable)?,
    })
}
