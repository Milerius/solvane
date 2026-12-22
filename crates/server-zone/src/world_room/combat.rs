//! Battle commands, durable party rewards and participant updates.

use super::{FreeWorldActor, SocketId, saved_character};
use kernel::{CellCoord, CharId};
use proto::{
    BattleReward, BattleSnapshot, ProgressionSnapshot, WorldClientIntent as Intent,
    WorldServerEnvelope as Reply,
};
use sim_core::{
    ActiveBattle, BattleAction, BattleLoot, BattleStatus, CombatRoom, HeroStats, stage_battle,
};

// A terminal turn receives its personal reward only after the writer commits.
// Reserve its maximum encoded size before accepting the staged transition.
pub(super) fn check_turn(frame: BattleSnapshot) -> Result<(), &'static str> {
    let staged = Reply::BattleUpdate(Some(frame));
    if !proto::encode_world_server(&staged)
        .is_ok_and(|bytes| bytes.len() <= crate::world_ws::FRAME_BYTES - 64)
    {
        return Err("combat_unavailable");
    }
    Ok(())
}

impl FreeWorldActor {
    pub(super) async fn combat(
        &mut self,
        socket: SocketId,
        id: CharId,
        action: &Intent,
    ) -> Result<(), &'static str> {
        let stamped;
        let action = if let Intent::Tactics(command) = action {
            let Some(normalized) = self.tactical(socket, id, *command).await? else {
                return Ok(());
            };
            stamped = normalized;
            &stamped
        } else {
            action
        };
        if let Some((mob, tier, host)) = self.dungeon_request(socket, action)? {
            let sheet = self.combat_sheet(socket, id).await?;
            server_db::dungeon_access(&sheet.sheet, mob)
                .ok_or("combat_unavailable")?
                .check(tier)
                .map_err(|error| match error {
                    auth::StoreError::ItemNotOwned => "item_not_owned",
                    _ => "combat_unavailable",
                })?;
            if let Some(h) = host
                && let Some(b) = self.world.resource::<CombatRoom>().battle(h)
            {
                self.validate_party(socket, b)?;
            }
            let next =
                sim_core::stage_descent(&mut self.world, id, mob, tier, host, stats(&sheet))?;
            return self.show_placement(id, next).await;
        }
        if let Intent::ChallengeMob(mob) | Intent::JoinBattle(mob) = *action {
            let sheet = self.combat_sheet(socket, id).await?;
            if mob == sim_core::CRYPT_REHEARSAL
                && sheet.sheet.milestones.get("quest_done:Q0.4") != Some(&1)
            {
                return Err("combat_unavailable");
            }
            let joining = matches!(action, Intent::JoinBattle(_));
            if joining {
                let b = self
                    .world
                    .resource::<CombatRoom>()
                    .reservation(mob)
                    .ok_or("combat_unavailable")?;
                self.validate_party(socket, b)?;
                Self::check_invite(id, b)?;
            }
            let next = stage_battle(&mut self.world, id, mob, stats(&sheet), joining)?;
            return self.show_placement(id, next).await;
        }
        self.resolve_combat(id, battle_action(action)?).await
    }

    fn validate_party(&self, socket: SocketId, b: &ActiveBattle) -> Result<(), &'static str> {
        let s = &self.sessions[&socket];
        for id in b.participants() {
            let (owner, realm) = self.member(id).ok_or("combat_unavailable")?;
            if realm != s.realm_id || Some(owner) == s.owner {
                return Err("combat_unavailable");
            }
        }
        Ok(())
    }

    pub(super) fn member(&self, id: CharId) -> Option<(kernel::AccountId, &'static str)> {
        self.sessions
            .values()
            .find(|s| s.character == Some(id))
            .and_then(|s| s.owner.map(|owner| (owner, s.realm_id)))
            .or_else(|| self.disconnected.get(&id).copied())
    }

    pub(super) async fn expire_turns(&mut self) {
        for _ in 0..4 {
            let due = self.world.resource::<CombatRoom>().due();
            if due.is_empty() {
                break;
            }
            for (id, act) in due {
                if self.resolve_combat(id, act).await.is_err() {
                    return;
                }
            }
        }
        let room = self.world.resource::<CombatRoom>();
        self.disconnected.retain(|&id, _| room.battle(id).is_some());
    }

    async fn resolve_combat(&mut self, id: CharId, act: BattleAction) -> Result<(), &'static str> {
        let battle = self
            .world
            .resource::<CombatRoom>()
            .battle(id)
            .ok_or("not_your_turn")?;

        let from = battle.dungeon().phase;
        let mut next = battle.after_for(id, act)?;
        check_turn(BattleSnapshot::from(&next))?;
        if next.managed_run() {
            let departing = self.routing.node.is_some() && next.entering(act);
            self.persist_descent(id, act, &mut next).await?;
            if departing {
                return Ok(());
            }
            self.publish_run(&next);
            self.boss_cue(from, &next);
            return Ok(());
        }
        let rewards = if let BattleStatus::Victory(loot) = next.status() {
            let awards = self.award_party(id, &next, loot).await?;
            self.journal.forget(next.battle_id());
            awards
        } else {
            self.save_encounter(&next).await?;
            vec![]
        };
        // Publish only after every participant has a saved receipt.
        sim_core::commit_encounter(&mut self.world, next.clone());
        self.broadcast_battle(&next, &rewards);
        Ok(())
    }

    pub(super) async fn award_party(
        &mut self,
        actor: CharId,
        battle: &ActiveBattle,
        loot: BattleLoot,
    ) -> Result<Vec<(CharId, BattleReward)>, &'static str> {
        // Resolve the party before committing a single snapshot. A disconnected
        // ally can resume their seat within the patrol's grace period.
        let credit = server_db::CombatCredit {
            species: battle
                .units()
                .iter()
                .filter_map(|u| u.kind)
                .fold(0, |bits, k| bits | 1 << (k as u8)),
            archmonster: battle.units().iter().any(|u| u.archmonster != 0),
            group: battle.participants().count() > 1,
            challenge: battle.challenge_status() == sim_core::ChallengeStatus::Completed,
            backstab: false,
        };
        let owners = battle
            .participants()
            .map(|id| {
                Ok((
                    saved_character(id),
                    self.member(id).ok_or("invalid_session")?.0,
                    server_db::CombatCredit {
                        backstab: battle.rear_strike(id),
                        ..credit
                    },
                ))
            })
            .collect::<Result<Vec<_>, &'static str>>()?;
        let accounts = self.accounts.clone();
        let heroes = {
            let room_id = self
                .journal
                .key(battle.battle_id())
                .ok_or("combat_unavailable")?
                .room_id;
            let grant = server_db::EncounterGrant {
                room_id,
                battle_id: battle.battle_id(),
                challenge_id: battle.challenge() as u8,
                challenge_status: battle.challenge_status() as u8,
                xp: loot.xp_gained,
                sunmarks: loot.kamas_gained,
                region: loot.region_seal,
                mob: battle.mob_id(),
            };
            self.wait_for_db(
                Some(actor),
                accounts.write(accounts.db.settle_reserved_party(
                    owners,
                    grant,
                    super::sanctuary::credit_key(battle.mob_id()),
                )),
            )
            .await?
        };
        Ok(heroes
            .into_iter()
            .map(|(hero, first)| {
                let progression = ProgressionSnapshot {
                    level: hero.level,
                    xp: hero.xp,
                    kamas: hero.kamas,
                    seals: hero.seals,
                };
                (
                    hero.char_id,
                    BattleReward {
                        xp_gained: if first { loot.xp_gained } else { 0 },
                        kamas_gained: if first { loot.kamas_gained } else { 0 },
                        region_seal: loot.region_seal,
                        progression,
                    },
                )
            })
            .collect())
    }

    pub(super) fn broadcast_battle(
        &mut self,
        battle: &ActiveBattle,
        rewards: &[(CharId, BattleReward)],
    ) {
        self.publish_round(battle);
        let turn_ticks = sim_core::turn_ticks(&self.world, battle);
        let mut closed = vec![];
        for (&socket, session) in &mut self.sessions {
            let Some(id) = session.character else {
                continue;
            };
            if !battle.participants().any(|owner| owner == id) {
                if session.battle_id == Some(battle.battle_id()) {
                    session.battle_id = None;
                    if let Some(entity) = self
                        .world
                        .query::<(&sim_core::ActorIdentity, &mut sim_core::CombatLease)>()
                        .iter_mut(&mut self.world)
                        .find(|(a, _)| a.char_id == id)
                    {
                        entity.1.into_inner().battle_id = None;
                    }
                    if session.out.try_send(Reply::BattleUpdate(None)).is_err() {
                        closed.push(socket);
                    }
                }
                continue;
            }
            let mut frame = BattleSnapshot::for_viewer(battle, id);
            frame.turn_ticks = turn_ticks;
            if let Some(&(_, reward)) = rewards
                .iter()
                .find(|(owner, _)| *owner == saved_character(id))
            {
                frame.outcome = Some(reward);
            }
            session.battle_id =
                (battle.status() == BattleStatus::Active).then(|| battle.battle_id());
            let update = (battle.status() != BattleStatus::Retreat).then_some(frame);
            if session.out.try_send(Reply::BattleUpdate(update)).is_ok() {
                continue;
            }
            closed.push(socket);
        }
        for socket in closed {
            self.leave(socket);
        }
    }
}

pub(super) fn is_combat(action: &Intent) -> bool {
    matches!(
        action,
        Intent::Tactics(_)
            | Intent::Descend { .. }
            | Intent::UseTonic(_)
            | Intent::JoinDungeon(_)
            | Intent::ChallengeMob(_)
            | Intent::JoinBattle(_)
            | Intent::CombatPlace { .. }
            | Intent::PlaceHero(_)
            | Intent::CombatUnready
            | Intent::CombatReady
            | Intent::CombatMove { .. }
            | Intent::CombatCast { .. }
            | Intent::FaceDirection(_)
            | Intent::CombatEndTurn
            | Intent::CombatRetreat
    )
}

pub(super) fn battle_action(intent: &Intent) -> Result<BattleAction, &'static str> {
    let tile = |gx: i8, gz: i8| CellCoord::new(i16::from(gx), i16::from(gz));
    match *intent {
        Intent::UseTonic(code) => Ok(BattleAction::UseTonic(code)),
        Intent::PlaceHero(p) => Ok(BattleAction::CombatPlace(p)),
        Intent::CombatUnready => Ok(BattleAction::CombatUnready),
        Intent::CombatReady => Ok(BattleAction::CombatReady),
        Intent::CombatPlace { gx, gz } => Ok(BattleAction::CombatPlace(tile(gx, gz))),
        Intent::CombatMove { gx, gz } => Ok(BattleAction::CombatMove(tile(gx, gz))),
        Intent::CombatCast { spell_slot, gx, gz } => Ok(BattleAction::CombatCast {
            spell_slot,
            target: tile(gx, gz),
        }),
        Intent::FaceDirection(facing) => Ok(BattleAction::FaceDirection(facing)),
        Intent::CombatEndTurn => Ok(BattleAction::CombatEndTurn),
        Intent::CombatRetreat => Ok(BattleAction::CombatRetreat),
        _ => Err("bad_frame"),
    }
}

pub(super) fn stats(build: &server_db::Build) -> HeroStats {
    let sheet = &build.sheet;
    let (level, bonus) = (sheet.level, sheet.stats.combat_bonus);
    HeroStats {
        book: sim_core::Book {
            slots: build.deck.slots,
            gear: build.grants.riders,
            resist: build.grants.resist,
            ..Default::default()
        },
        initiative: build
            .initiative
            .saturating_sub(kernel::ClassId(sheet.appearance_bytes[0]).initiative()),
        level,
        max_hp: bonus.max_hp,
        damage_pct: bonus.damage_pct,
        points: [
            sheet.stats.ap.saturating_sub(6),
            sheet.stats.mp.saturating_sub(3),
        ],
        mastery: [
            sheet.stats.solar_pct,
            sheet.stats.tide_pct,
            sheet.stats.gale_pct,
            sheet.stats.root_pct,
        ],
        lock: bonus.lock,
        dodge: bonus.dodge,
    }
}
