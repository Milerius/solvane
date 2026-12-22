//! One grid and one scratch heap per actor. Each viewer alternates between
//! its currently published snapshot and the buffers displaced by publication.
use super::{
    CharId, CombatRoom, EmoteLedger, FreeWorldActor, FreeWorldClock, HarvestLedger, Instant, Reply,
    Session, SkiffState, SocketId, SpaceId, TICK_MS, WorldPeerState, step_free_world, tick_peers,
    visibility,
};
use sim_core::{ActiveEmote, MobSnapshot};
use std::mem;

#[derive(Default)]
pub(super) struct Batch {
    views: visibility::Cache,
    neighbors: super::cluster::Neighbors,
    pub(super) steering: super::exploration::Steering,
    frames: Vec<(SocketId, Reply)>,
    mobs: Vec<MobSnapshot>,
}

#[derive(Default)]
pub(super) struct Rows {
    players: Vec<WorldPeerState>,
    emotes: Vec<ActiveEmote>,
    mobs: Vec<MobSnapshot>,
}

impl Session {
    fn publish(&mut self, frame: Reply) -> Result<(), ()> {
        if let Some(Reply::Snapshot {
            players,
            emotes,
            mobs,
            ..
        }) = self.out.replace(frame)?
        {
            self.spare = Rows {
                players,
                emotes,
                mobs,
            };
        }
        Ok(())
    }
}

struct Scene<'a> {
    tick: u64,
    skiff: proto::SkiffSnapshot,
    total_online: u16,
    combat: &'a CombatRoom,
    mobs: &'a [MobSnapshot],
    active: &'a EmoteLedger,
    private: &'a std::collections::BTreeSet<CharId>,
    ledger: &'a HarvestLedger,
}

impl Scene<'_> {
    fn snapshot(&self, id: CharId, session: &mut Session, space: SpaceId) -> Reply {
        let Rows {
            players,
            mut mobs,
            mut emotes,
        } = mem::take(&mut session.spare);
        mobs.clear();
        if self.combat.battle(id).is_none_or(|b| b.dungeon().run == 0) {
            if space == SpaceId::Exterior {
                mobs.extend_from_slice(self.mobs);
            } else {
                self.combat.mobs_into(id, space, &mut mobs);
            }
        }
        emotes.clear();
        emotes.extend(
            players
                .iter()
                .filter(|p| p.char_id == id || !self.private.contains(&p.char_id))
                .filter_map(|p| self.active.active_for(p.char_id, self.tick)),
        );
        Reply::Snapshot {
            total_online: self.total_online,
            server_tick_us: 0,
            mobs,
            emotes,
            players,
            satchel: self.ledger.satchel(id),
            harvest_ready_mask: self.ledger.ready_mask_in(id, self.tick, space),
            last_seq: session.last_seq,
            tick: self.tick,
            skiff: self.skiff,
        }
    }
}

impl FreeWorldActor {
    pub(super) fn tick(&mut self, pending: Option<CharId>) {
        self.evict_stalled();
        let start = Instant::now();
        self.synchronize_clock();
        self.steer_datagrams();
        step_free_world(&mut self.world, TICK_MS);
        self.note_voyages();
        let tick = self.world.resource::<FreeWorldClock>().tick;
        let skiff = self.world.resource::<SkiffState>().into();
        self.publish_clock(tick);
        let ended = self.finish_encounters(tick);
        self.cosmetics(tick);
        let players = tick_peers(&self.world);
        let total_online = u16::try_from(players.len()).unwrap_or(u16::MAX);
        self.checkpoints
            .track_positions(&self.sessions, players, tick);
        let combat = self.world.resource::<CombatRoom>();
        self.routing.publish(players, combat);
        let batch = &mut self.batch;
        self.routing.neighbors_into(&mut batch.neighbors);
        let mut index = visibility::Views::build(players, &self.sessions, combat, &mut batch.views)
            .adjacent(&batch.neighbors);
        combat.mobs_into(CharId(0), SpaceId::Exterior, &mut batch.mobs);
        let active = self.world.resource::<EmoteLedger>();
        self.private_emotes
            .retain(|&id| active.active_for(id, tick).is_some());
        let scene = Scene {
            tick,
            skiff,
            total_online,
            combat,
            active,
            mobs: &batch.mobs,
            private: &self.private_emotes,
            ledger: self.world.resource::<HarvestLedger>(),
        };
        for (&socket, session) in &mut self.sessions {
            let Some(id) = session.character else {
                continue;
            };
            // A close has no sequence acknowledgement. Only the snapshot
            // must wait for a pending write, or the one-shot close is lost.
            if session
                .battle_id
                .is_some_and(|battle| ended.contains(&battle))
            {
                session.battle_id = None;
                batch.frames.push((socket, Reply::BattleUpdate(None)));
            }
            if pending == Some(id) {
                continue;
            }
            let rows = &mut session.spare;
            index.view_into(
                id,
                &mut session.visibility,
                &mut batch.views.scratch,
                &mut rows.players,
            );
            if rows
                .players
                .first()
                .is_some_and(|p| self.routing.crossing(socket, p))
            {
                continue;
            }
            Self::private_peers(combat, &self.walks, id, &mut rows.players);
            let Some(space) = rows.players.first().map(|p| p.space) else {
                continue;
            };
            batch
                .frames
                .push((socket, scene.snapshot(id, session, space)));
        }
        index.recycle(&mut batch.views);
        batch.neighbors.pages.clear();
        self.broadcast_snapshots(start);
    }

    fn broadcast_snapshots(&mut self, start: Instant) {
        // Include all interest queries in the same measurement for every viewer.
        self.server_tick_us = u16::try_from(start.elapsed().as_micros()).unwrap_or(u16::MAX);
        self.routing.record_tick(self.server_tick_us);
        let mut frames = mem::take(&mut self.batch.frames);
        for (socket, mut frame) in frames.drain(..) {
            if let Reply::Snapshot { server_tick_us, .. } = &mut frame {
                *server_tick_us = self.server_tick_us;
            }
            if let Some(session) = self.sessions.get_mut(&socket)
                && session.publish(frame).is_err()
            {
                self.leave(socket);
            }
        }
        self.batch.frames = frames;
    }
}
