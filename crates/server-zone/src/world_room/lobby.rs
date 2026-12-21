//! Invitations expire with their reservation. Spectators receive only completed,
//! delayed rounds and never acquire a lease or enter a reward vector.
use super::{CharId, FreeWorldActor, MatchId, Reply, SocketId, live_character};
use proto::{Deployment, PublicRound, TacticalIntent as Command, WorldClientIntent as Intent};
use sim_core::{ActiveBattle, BattlePhase, CombatRoom};
use std::collections::BTreeSet;

const DENIED: &str = "combat_unavailable";

#[derive(Default)]
pub(super) struct Lobby {
    watching: BTreeSet<SocketId>,
    delayed: Option<PublicRound>,
}

impl FreeWorldActor {
    pub(super) async fn tactical(
        &mut self,
        socket: SocketId,
        id: CharId,
        command: Command,
    ) -> Result<Option<Intent>, &'static str> {
        let room = self.world.resource::<CombatRoom>();
        match command {
            Command::Engage {
                mob,
                generation,
                reservation,
                revision,
            } => {
                return self.engage(id, mob, generation, reservation, revision);
            }
            Command::StrikeBell(key, device, slot) => {
                return self.strike(id, key, device, slot);
            }
            Command::Deploy(key, revision, op) => {
                let b = room.battle(id).ok_or(DENIED)?;
                if b.battle_id() != key
                    || b.pack().revision != revision
                    || b.phase() != BattlePhase::Placement
                {
                    return Err(DENIED);
                }
                return Ok(Some(match op {
                    Deployment::Ready => Intent::CombatReady,
                    Deployment::Unready => Intent::CombatUnready,
                    Deployment::Place(cell) => Intent::PlaceHero(cell),
                }));
            }
            Command::Watch(target) => {
                if room.battle(id).is_some() {
                    return Err(DENIED);
                }
                self.watch(socket, target)?;
                return Ok(None);
            }
            Command::Invite(key, _)
            | Command::LootTrack(key, _)
            | Command::Policy(key, _, _)
            | Command::Companion(key, _) => {
                let mut b = room
                    .battle(id)
                    .filter(|b| b.battle_id() == key && b.participants().next() == Some(id))
                    .ok_or(DENIED)?
                    .clone();
                if let Command::Invite(_, guest) = command {
                    b.invite(id, live_character(guest)?)?;
                } else if let Command::Policy(_, access, watchable) = command {
                    b.policy(access as u8, watchable)?;
                } else if let Command::LootTrack(_, loot) = command {
                    b.select_track(loot)?;
                } else if let Command::Companion(_, class) = command {
                    let host = sim_core::player_state(&mut self.world, id).ok_or(DENIED)?;
                    b.companion(&host, class)?;
                }
                self.save_encounter(&b).await?;
                sim_core::commit_encounter(&mut self.world, b.clone());
                self.broadcast_battle(&b, &[]);
            }
        }
        Ok(None)
    }

    fn strike(
        &self,
        id: CharId,
        key: MatchId,
        device: u8,
        slot: u8,
    ) -> Result<Option<Intent>, &'static str> {
        let socket = *kernel::dungeon::BELL_SOCKETS
            .get(usize::from(device))
            .ok_or(DENIED)?;
        let b = self
            .world
            .resource::<CombatRoom>()
            .battle(id)
            .ok_or(DENIED)?;
        if b.battle_id() != key || b.dungeon().pillar != Some(socket) {
            return Err(DENIED);
        }
        Ok(Some(Intent::CombatCast {
            spell_slot: slot,
            gx: i8::try_from(socket.x).map_err(|_| DENIED)?,
            gz: i8::try_from(socket.y).map_err(|_| DENIED)?,
        }))
    }

    fn engage(
        &mut self,
        id: CharId,
        mob: u8,
        generation: u32,
        reservation: u64,
        revision: u32,
    ) -> Result<Option<Intent>, &'static str> {
        let hero = sim_core::player_state(&mut self.world, id).ok_or(DENIED)?;
        let pack = self
            .world
            .resource::<CombatRoom>()
            .mobs_for(id, hero.space)
            .into_iter()
            .find(|m| m.id == mob && m.alive)
            .ok_or(DENIED)?
            .pack;
        if (generation, reservation, revision) != (pack.generation, pack.reservation, pack.revision)
        {
            return Err(DENIED);
        }
        Ok(Some(if reservation == 0 {
            Intent::ChallengeMob(mob)
        } else {
            Intent::JoinBattle(mob)
        }))
    }

    pub(super) fn check_invite(id: CharId, b: &ActiveBattle) -> Result<(), &'static str> {
        match b.pack().access {
            0 => Ok(()),
            1 | 2 if b.invited(id) => Ok(()),
            _ => Err(DENIED),
        }
    }

    pub(super) fn stop_watching(&mut self, socket: SocketId) {
        for lobby in self.lobbies.values_mut() {
            lobby.watching.remove(&socket);
        }
    }

    fn can_watch(&mut self, socket: SocketId, mob: u8, key: MatchId) -> bool {
        let Some(viewer) = self.sessions.get(&socket) else {
            return false;
        };
        let Some(id) = viewer.character else {
            return false;
        };
        let Some(hero) = sim_core::player_state(&mut self.world, id) else {
            return false;
        };
        let room = self.world.resource::<CombatRoom>();
        let host = room
            .reservation(mob)
            .filter(|b| b.battle_id() == key && b.pack().watchable)
            .and_then(|b| b.participants().next());
        room.battle(id).is_none()
            && host
                .and_then(|id| self.member(id))
                .is_some_and(|(_, realm)| realm == viewer.realm_id)
            && room
                .mobs_for(id, hero.space)
                .iter()
                .any(|m| m.id == mob && m.in_reach(hero.pos))
    }

    fn watch(
        &mut self,
        socket: SocketId,
        target: Option<(u8, MatchId)>,
    ) -> Result<(), &'static str> {
        self.stop_watching(socket);
        if let Some((mob, key)) = target {
            if !self.can_watch(socket, mob, key) {
                return Err(DENIED);
            }
            let lobby = self.lobbies.entry(key).or_default();
            if lobby.watching.len() >= 8 {
                return Err(DENIED);
            }
            lobby.watching.insert(socket);
        }
        self.sessions[&socket]
            .out
            .try_send(Reply::WatchUpdate(None))
            .map_err(|()| DENIED)
    }

    pub(super) fn close_lobby(&mut self, key: MatchId) {
        if let Some(lobby) = self.lobbies.remove(&key) {
            for s in lobby.watching {
                if let Some(viewer) = self.sessions.get(&s)
                    && viewer.out.try_send(Reply::WatchUpdate(None)).is_err()
                {
                    self.leave(s);
                }
            }
        }
    }

    pub(super) fn publish_round(&mut self, b: &ActiveBattle) {
        let key = b.battle_id();
        if b.phase() == BattlePhase::Finished || !b.pack().watchable {
            self.close_lobby(key);
            return;
        }
        if b.phase() != BattlePhase::Active {
            return;
        }
        let lobby = self.lobbies.entry(key).or_default();
        if lobby.delayed.as_ref().is_some_and(|r| r.turn == b.turn()) {
            return;
        }
        let frame = PublicRound {
            battle_id: key,
            turn: b.turn(),
            actors: b
                .units()
                .iter()
                .map(|u| (u.actor_id, u.class, u.kind.map(|k| k as u8), u.pos, u.hp))
                .collect(),
        };
        if let Some(previous) = lobby.delayed.replace(frame) {
            let watchers = std::mem::take(&mut lobby.watching);
            for socket in watchers {
                let eligible = self.can_watch(socket, b.mob_id(), key);
                let update = Reply::WatchUpdate(eligible.then(|| previous.clone()));
                if let Some(viewer) = self.sessions.get(&socket) {
                    if viewer.out.try_send(update).is_err() {
                        self.leave(socket);
                    } else if eligible {
                        self.lobbies.entry(key).or_default().watching.insert(socket);
                    }
                }
            }
        }
    }
}
