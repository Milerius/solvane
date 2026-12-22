//! Admission reserves destination space before the writer CAS. Moving the six
//! ECS components rather than rebuilding from coordinates preserves steering,
//! exact door returns, paths, appearance and the tactical lease.
mod reservation;
use super::super::{MatchId, Session, WorldPeerState};
use super::{
    CharId, FreeWorldActor, Node, Result, Shard, SocketId, UNAVAILABLE, Zone, saved_character,
};
use crate::{luau_host::Scripts, sharding::ShardHandoffReceipt};
use bevy_ecs::entity::Entity;
use reservation::Reservation;
use server_db::{SavedPosition, TravelOrder, TravelReceipt};
use sim_core::{
    ActiveBattle, ActorIdentity, CombatLease, CombatRoom, HarvestLedger, HeroVisual, Locomotion,
    SpaceMembership, WorldTransform,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};
use tokio::time::Instant;

type Bundle = (
    ActorIdentity,
    SpaceMembership,
    WorldTransform,
    Locomotion,
    HeroVisual,
    CombatLease,
);

struct Seat {
    receipt: ShardHandoffReceipt,
    socket: SocketId,
    session: Session,
    entity: Bundle,
}

pub(in crate::world_room) struct Batch {
    seats: Vec<Seat>,
    encounter: Option<ActiveBattle>,
    pin: Option<Arc<Scripts>>,
}

#[derive(Default)]
pub(in crate::world_room) struct Routing {
    pub(in crate::world_room) node: Option<Node>,
    pub(super) spare: Arc<Vec<WorldPeerState>>,
    candidates: BTreeSet<SocketId>,
    held: BTreeMap<SocketId, (CharId, Instant)>,
}

impl Routing {
    // Defer only the affected seat while a destination is at its control limit.
    // The queue stays bounded. Other accounts, revocations and clocks keep going.
    pub(super) fn ready(&self, event: &super::Event) -> bool {
        if self.held.is_empty() {
            return true;
        }
        if let super::Event::Request(socket, ..) | super::Event::StreamBarrier(socket, _) = event {
            return !self.held.contains_key(socket);
        }
        super::gateway::character(event).is_none_or(|id| {
            self.held
                .values()
                .all(|&(live, _)| saved_character(live) != id)
        })
    }

    pub(in crate::world_room) fn paused(&self, id: CharId) -> bool {
        self.held.values().any(|&(live, _)| live == id)
    }

    pub(in crate::world_room) fn cancel(&mut self, socket: SocketId) -> Option<CharId> {
        self.candidates.remove(&socket);
        self.held.remove(&socket).map(|p| p.0)
    }

    pub(in crate::world_room) fn mark(&mut self, socket: SocketId) {
        if self.node.is_some() {
            self.candidates.insert(socket);
        }
    }

    pub(in crate::world_room) fn crossing(&mut self, socket: SocketId, p: &WorldPeerState) -> bool {
        if let Some(node) = &self.node
            && let Shard::Field(zone, _) = node.key.shard
            && !p.aboard_skiff
            && zone != Zone::from_pose(p.space, p.region)
        {
            self.mark(socket);
            return true;
        }
        false
    }
}

fn pose(p: &WorldPeerState) -> SavedPosition {
    SavedPosition {
        space: p.space,
        pos: p.pos,
        yaw_mrad: p.yaw_mrad,
        attuned: p.attuned_mask,
        mounted: p.ride.mounted,
    }
}

impl FreeWorldActor {
    fn order(&self, peer: &WorldPeerState, combat: Option<MatchId>) -> Result<TravelOrder> {
        let id = peer.char_id;
        let source = self
            .sessions
            .values()
            .find(|s| s.character == Some(id))
            .and_then(|s| s.lease)
            .ok_or(UNAVAILABLE)?;
        Ok(TravelOrder {
            source,
            position: pose(peer),
            combat,
            visits: self.checkpoints.visits(id),
        })
    }

    fn detach(&mut self, node: &Node, receipt: TravelReceipt) -> Result<Seat> {
        let (&socket, s) = self
            .sessions
            .iter()
            .find(|(_, s)| s.lease.is_some_and(|l| l.saved == receipt.lease.saved))
            .ok_or(UNAVAILABLE)?;
        let prior = s.lease.ok_or(UNAVAILABLE)?;
        let handoff =
            ShardHandoffReceipt::committed(node.key, prior, receipt).ok_or(UNAVAILABLE)?;
        let live = s.character.ok_or(UNAVAILABLE)?;
        let entity = self
            .world
            .query::<(Entity, &ActorIdentity)>()
            .iter(&self.world)
            .find_map(|(e, actor)| (actor.char_id == live).then_some(e))
            .ok_or(UNAVAILABLE)?;
        let mut row = self.world.entity_mut(entity);
        let bundle = row.take::<Bundle>().ok_or(UNAVAILABLE)?;
        row.despawn();
        let mut session = self.sessions.remove(&socket).ok_or(UNAVAILABLE)?;
        self.routing.cancel(socket);
        self.stop_watching(socket);
        self.walks.remove(&live);
        self.private_emotes.remove(&live);
        self.checkpoints.transferred(live);
        session.lease = Some(handoff.fence);
        session.visibility = crate::aoi::Visibility::default();
        if let Some(steering) = &session.out.steering {
            steering.invalidate();
        }
        Ok(Seat {
            receipt: handoff,
            session,
            socket,
            entity: bundle,
        })
    }

    pub(super) async fn install(&mut self, batch: Batch) -> Result {
        let key = self.routing.node.as_ref().ok_or(UNAVAILABLE)?.key;
        let battle = batch.encounter.as_ref().map(ActiveBattle::battle_id);
        for seat in &batch.seats {
            let proof = seat.receipt;
            if proof.target != key
                || proof.session_epoch != seat.session.epoch
                || proof.combat_lease != battle
                || proof.fence.saved != saved_character(seat.entity.0.char_id)
                || proof.fence.owner != seat.session.owner.ok_or(UNAVAILABLE)?
                || proof.position.space != seat.entity.1.space
                || proof.position.attuned != seat.entity.1.attuned_mask
                || proof.position.pos != seat.entity.2.pos
                || proof.position.yaw_mrad != seat.entity.2.yaw_mrad
                || proof.combat_lease != seat.entity.5.battle_id
                || proof.position.mounted != seat.entity.3.ride.mounted
                || self.sessions.contains_key(&seat.socket)
                || sim_core::player_state(&mut self.world, seat.entity.0.char_id).is_some()
            {
                return Err(UNAVAILABLE);
            }
        }
        // A revocation can race the short window between commit and routing.
        // Confirm only the arriving seats, independent of the receiving population.
        let arrivals = batch.seats.iter().map(|s| s.receipt.fence).collect();
        let current = self
            .accounts
            .db
            .active_shard_leases(arrivals)
            .await
            .unwrap_or_default();
        for Seat {
            receipt,
            socket,
            session,
            entity,
        } in batch.seats
        {
            if !current.contains(&receipt.fence.saved) {
                session.out.close();
            }
            let id = entity.0.char_id;
            self.world.spawn(entity);
            self.world.resource_mut::<HarvestLedger>().restore(
                id,
                receipt.satchel,
                receipt.samples,
            );
            self.disconnected.remove(&id);
            self.sessions.insert(socket, session);
        }
        if let Some(b) = batch.encounter {
            if let Some(pin) = batch.pin {
                self.hooks.pins.insert(b.battle_id(), pin);
            }
            self.publish_run(&b);
        }
        self.evict_stalled();
        Ok(())
    }

    /// The caller commits both entry charges and these orders together.
    pub(in crate::world_room) fn reserve_run(
        &self,
        poses: &[WorldPeerState],
        id: MatchId,
    ) -> Result<(Option<Reservation>, Vec<TravelOrder>)> {
        let Some(node) = &self.routing.node else {
            return Ok((None, vec![]));
        };
        let orders = poses
            .iter()
            .map(|p| self.order(p, Some(id)))
            .collect::<Result<Vec<_>>>()?;
        let permit = Reservation::dungeon(node)?;
        Ok((Some(permit), orders))
    }

    pub(in crate::world_room) fn enter_run(
        &mut self,
        permit: Reservation,
        b: &ActiveBattle,
        rows: Vec<TravelReceipt>,
    ) -> Result {
        let mut retired = b.clone();
        let mut seats = Vec::with_capacity(rows.len());
        for receipt in rows {
            let seat = self.detach(&permit.node, receipt)?;
            retired.leave_visit(seat.entity.0.char_id);
            seats.push(seat);
        }
        // Remove the unpaid placement only. The transferred encounter itself
        // remains active, with its ID, commands, content and full board intact.
        sim_core::commit_encounter(&mut self.world, retired);
        self.close_lobby(b.battle_id());
        let pin = self.hooks.pins.remove(&b.battle_id());
        permit.dispatch(Batch {
            seats,
            encounter: Some(b.clone()),
            pin,
        })
    }

    async fn cross(&mut self, node: &Node, socket: SocketId, id: CharId) -> Result {
        let peer = sim_core::player_state(&mut self.world, id).ok_or(UNAVAILABLE)?;
        if peer.aboard_skiff || self.world.resource::<CombatRoom>().battle(id).is_some() {
            return Ok(());
        }
        let order = self.order(&peer, None)?;
        let target = match node.key.shard {
            Shard::Dungeon(_) => Shard::decode(order.source.home).ok_or(UNAVAILABLE)?,
            Shard::Field(zone, copy) => {
                let dest = Zone::from_pose(peer.space, peer.region);
                if zone == dest {
                    return Ok(());
                }
                Shard::Field(dest, copy)
            }
        };
        let Ok(permit) = Reservation::field(node, target) else {
            let at = self
                .routing
                .held
                .entry(socket)
                .or_insert((id, Instant::now()))
                .1;
            if at.elapsed() >= super::Duration::from_secs(5) {
                // No writer operation was submitted. Reconnect from the durable
                // owner rather than admitting input against a speculative pose.
                self.release(socket);
            } else {
                sim_core::set_player_steering(&mut self.world, id, 0, 0);
                self.routing.mark(socket);
            }
            return Ok(());
        };
        let db = &self.accounts.db;
        let result = if node.key.shard.private() {
            db.travel_receipt(order.source).await
        } else {
            let code = permit
                .destination
                .ok_or(UNAVAILABLE)?
                .shard
                .code()
                .ok_or(UNAVAILABLE)?;
            self.accounts.write(db.handoff(order, code)).await
        };
        let Ok(receipt) = result else {
            // A rejected source fence cannot publish the tentative pose, save
            // over the committed checkpoint, or mutate the destination.
            self.checkpoints.transferred(id);
            self.release(socket);
            return Ok(());
        };
        let seat = self.detach(node, receipt)?;
        permit.dispatch(Batch {
            seats: vec![seat],
            encounter: None,
            pin: None,
        })
    }

    pub(super) async fn transfer_boundaries(&mut self) -> Result {
        let Some(node) = self.routing.node.clone() else {
            return Ok(());
        };
        if node.key.shard.private() {
            let room = self.world.resource::<CombatRoom>();
            self.routing.candidates.extend(
                self.sessions.iter().filter_map(|(&socket, s)| {
                    room.battle(s.character?).is_none().then_some(socket)
                }),
            );
        }
        for socket in std::mem::take(&mut self.routing.candidates) {
            if let Some(id) = self.sessions.get(&socket).and_then(|s| s.character) {
                self.cross(&node, socket, id).await?;
            }
        }
        Ok(())
    }
}
