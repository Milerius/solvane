//! Exploration commands are serialized by the room, including door checkpoints.
use super::{CharId, CombatRoom, FreeWorldActor, Reply, SocketId, WorldPeerState, saved_character};
use proto::WorldClientIntent as Intent;
use server_db::RunEvent;
use sim_core::{ActiveBattle, ActorIdentity, CombatLease, RoomView};
use std::collections::VecDeque;

const DENIED: &str = "combat_unavailable";
pub(super) struct Route {
    run: u64,
    room: u8,
    steps: VecDeque<u8>,
    direction: Option<(i8, i8)>,
}
impl Route {
    fn step(&mut self, v: &RoomView, id: CharId) -> Option<u8> {
        if self.run != v.run || self.room != v.flags & 7 {
            return None;
        }
        let Some((x, z)) = self.direction else {
            return self.steps.pop_front();
        };
        let cell = v.players.iter().find(|p| p.0 == id)?.1;
        let delta = if x.unsigned_abs() > z.unsigned_abs() {
            x.signum()
        } else {
            z.signum() * 13
        };
        cell.checked_add_signed(delta)
    }
}
impl FreeWorldActor {
    pub(super) fn steer_datagrams(&mut self) {
        for s in self.sessions.values() {
            let Some((id, input)) = s.character.zip(s.out.steering.as_ref()) else {
                continue;
            };
            if self.routing.paused(id) {
                continue;
            }
            let Some((x, z)) = input.advance() else {
                continue;
            };
            if let Some(b) = self.world.resource::<CombatRoom>().battle(id) {
                if let Some(v) = b.room_view(id) {
                    self.walks.insert(
                        id,
                        Route {
                            run: v.run,
                            room: v.flags & 7,
                            steps: VecDeque::new(),
                            direction: ((x, z) != (0, 0)).then_some((x, z)),
                        },
                    );
                }
            } else {
                sim_core::set_player_steering(&mut self.world, id, x, z);
            }
        }
    }

    pub(super) fn private_peers(
        combat: &CombatRoom,
        walks: &std::collections::BTreeMap<CharId, Route>,
        id: CharId,
        players: &mut Vec<WorldPeerState>,
    ) {
        if let Some(view) = combat.battle(id).and_then(|b| b.room_view(id)) {
            players.retain_mut(|p| {
                let Some(row) = view.players.iter().find(|r| r.0 == p.char_id) else {
                    return false;
                };
                p.pos = view.point(row.1);
                p.space = view.space;
                p.moving = walks.contains_key(&p.char_id);
                true
            });
        }
    }
    fn tell(&mut self, id: CharId, reply: Reply) {
        if let Some((&socket, s)) = self.sessions.iter().find(|(_, s)| s.character == Some(id))
            && s.out.try_send(reply).is_err()
        {
            self.leave(socket);
        }
    }
    fn components(&mut self, b: &ActiveBattle) {
        let run = b.dungeon().run;
        if let Some(entity) = self.floors.remove(&run) {
            self.world.despawn(entity);
        }
        if let Some((progress, chest)) = b.progress()
            && let Some(view) = b
                .participants()
                .filter_map(|id| b.room_view(id))
                .min_by_key(|v| v.flags & 3)
        {
            let mut floor = self.world.spawn((progress, view.door));
            if let Some(chest) = chest {
                floor.insert(chest);
            }
            self.floors.insert(run, floor.id());
        }
        for (actor, mut lease) in self
            .world
            .query::<(&ActorIdentity, &mut CombatLease)>()
            .iter_mut(&mut self.world)
        {
            if b.participants().any(|id| id == actor.char_id) {
                lease.battle_id = (!b.walking() && b.status() == sim_core::BattleStatus::Active)
                    .then(|| b.battle_id());
            }
        }
    }
    pub(super) fn resume_walk(&mut self, socket: SocketId) {
        if let Some(id) = self.sessions.get(&socket).and_then(|s| s.character)
            && let Some(b) = self
                .world
                .resource::<CombatRoom>()
                .battle(id)
                .filter(|b| b.walking())
                .cloned()
        {
            self.components(&b);
            self.tell(id, Reply::Dungeon(b.room_view(id)));
        }
    }
    pub(super) fn publish_run(&mut self, b: &ActiveBattle) {
        self.components(b);
        sim_core::commit_encounter(&mut self.world, b.clone());
        if !b.walking() {
            for id in b.participants() {
                self.walks.remove(&id);
            }
            self.broadcast_battle(b, &[]);
            return;
        }
        for id in b.participants() {
            if let Some(s) = self.sessions.values_mut().find(|s| s.character == Some(id)) {
                s.battle_id = None;
            }
            self.tell(id, Reply::Dungeon(b.room_view(id)));
        }
    }
    async fn save_walk(
        &mut self,
        id: CharId,
        mut next: ActiveBattle,
        event: RunEvent,
    ) -> Result<(), &'static str> {
        let run = next.dungeon().run;
        let change = super::dungeon::checkpoint(&mut next, run, event).map_err(super::error_key)?;
        let accounts = self.accounts.clone();
        self.wait_for_db(Some(id), accounts.write(accounts.db.save_dungeon(change)))
            .await?;
        self.publish_run(&next);
        Ok(())
    }
    pub(super) async fn explore(&mut self, id: CharId, input: Intent) -> Result<(), &'static str> {
        let mut b = self
            .world
            .resource::<CombatRoom>()
            .battle(id)
            .ok_or(DENIED)?
            .clone();
        let v = b.room_view(id).ok_or(DENIED)?;
        let event = match input {
            Intent::MoveTo { .. } | Intent::Steer { .. } => {
                let mut route = Route {
                    run: v.run,
                    room: v.flags & 7,
                    steps: VecDeque::new(),
                    direction: None,
                };
                match input {
                    Intent::MoveTo { x_mm, z_mm } => route.steps = v.path(id, x_mm, z_mm)?.into(),
                    Intent::Steer { dir_x, dir_z } if (dir_x, dir_z) != (0, 0) => {
                        route.direction = Some((dir_x, dir_z));
                    }
                    _ => {}
                }
                self.walks.insert(id, route);
                return Ok(());
            }
            Intent::EngagePack { run, revision } if (run, revision) == (v.run, v.revision) => {
                if !b
                    .participants()
                    .all(|who| self.sessions.values().any(|s| s.character == Some(who)))
                {
                    return Err(DENIED);
                }
                b.engage_pack(id)?;
                RunEvent::Advance
            }
            Intent::OpenBossChest { run, revision } if (run, revision) == (v.run, v.revision) => {
                b.reveal(id)?;
                let owner = self.member(id).ok_or(DENIED)?.0;
                let db = self.accounts.db.clone();
                let (loot, first) = self
                    .wait_for_db(
                        Some(id),
                        db.visit_chest(owner, saved_character(id), v.run, false),
                    )
                    .await?;
                self.tell(
                    id,
                    Reply::BossLoot {
                        first,
                        items: loot.items,
                        xp: loot.xp,
                        sunmarks: loot.sunmarks,
                    },
                );
                self.publish_run(&b);
                return Ok(());
            }
            Intent::UseTonic(code) => {
                b.rest(id, code)?;
                RunEvent::Drink(saved_character(id), code)
            }
            Intent::CombatRetreat => {
                b.abandon_walk(id)?;
                if b.walking() {
                    RunEvent::Advance
                } else {
                    RunEvent::Abandon
                }
            }
            _ => return Err(DENIED),
        };
        self.save_walk(id, b, event).await
    }
    pub(super) async fn advance_walks(&mut self) {
        if !self
            .world
            .resource::<sim_core::FreeWorldClock>()
            .tick
            .is_multiple_of(2)
        {
            return;
        }
        let seats = self.walks.keys().copied().collect::<Vec<_>>();
        for id in seats {
            if let Err(reason) = self.step_walk(id).await {
                self.walks.remove(&id);
                self.tell(id, super::rejected(0, reason));
            }
        }
    }
    async fn step_walk(&mut self, id: CharId) -> Result<(), &'static str> {
        let mut b = self
            .world
            .resource::<CombatRoom>()
            .battle(id)
            .ok_or(DENIED)?
            .clone();
        let v = b.room_view(id).ok_or(DENIED)?;
        let Some(cell) = self.walks.get_mut(&id).and_then(|r| r.step(&v, id)) else {
            self.walks.remove(&id);
            return Ok(());
        };
        let leave = b.step_room(id, cell)?;
        if cell == v.door.cell {
            self.walks.remove(&id);
            if !leave {
                return self.save_walk(id, b, RunEvent::Advance).await;
            }
            let owner = self.member(id).ok_or(DENIED)?.0;
            let db = self.accounts.db.clone();
            self.wait_for_db(
                Some(id),
                db.visit_chest(owner, saved_character(id), v.run, true),
            )
            .await?;
            self.tell(id, Reply::Dungeon(None));
        }
        self.publish_run(&b);
        Ok(())
    }
}
