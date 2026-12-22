//! The mailbox flushes dirty positions before processing another join.
use super::{
    AccountId, BTreeMap, CharId, FreeWorldActor, SocketId, SpaceId, WorldPeerState, saved_character,
};
use server_db::{PositionCheckpoint, SavedPosition, ShardLease};
use sim_core::dawnbreak_map as isle;

#[derive(Default)]
pub(super) struct Checkpoints {
    dirty: BTreeMap<CharId, PositionCheckpoint>,
    visited: BTreeMap<CharId, u32>,
}

fn discovery(p: &WorldPeerState) -> u32 {
    if p.space == SpaceId::Exterior {
        return 1 << (7 + p.region as u8);
    }
    if p.space != SpaceId::Dawnbreak {
        return 0;
    }
    isle::NPCS
        .iter()
        .chain(&isle::FIXTURES)
        .chain(&isle::WORKSHOPS)
        .chain(&isle::HARVEST_SITES)
        .chain(&isle::MONSTER_PATROL_ANCHORS)
        .filter(|s| ('A'..='G').contains(&s.district) && s.contains(p.pos))
        .fold(0, |bits, s| bits | (1 << (u32::from(s.district) - 65)))
}
impl Checkpoints {
    pub(super) fn clean(&self) -> bool {
        self.dirty.is_empty()
    }
    pub(super) fn visits(&self, id: CharId) -> u32 {
        self.dirty.get(&id).map_or(0, |r| r.visits)
    }
    pub(super) fn transferred(&mut self, id: CharId) {
        self.dirty.remove(&id);
        self.forget(id);
    }
    pub(super) fn forget(&mut self, id: CharId) {
        self.visited.remove(&id);
    }

    fn stage(
        &mut self,
        owner: AccountId,
        lease: Option<ShardLease>,
        p: &WorldPeerState,
        force: bool,
    ) {
        if p.aboard_skiff {
            return;
        }
        let seen = self.visited.entry(p.char_id).or_default();
        let delta = discovery(p) & !*seen;
        *seen |= delta;
        if delta == 0 && !force {
            return;
        }
        let pose = SavedPosition {
            space: p.space,
            pos: p.pos,
            yaw_mrad: p.yaw_mrad,
            attuned: p.attuned_mask,
            mounted: p.ride.mounted,
        };
        let visits = delta
            | self
                .dirty
                .get(&p.char_id)
                .filter(|prior| prior.lease == lease)
                .map_or(0, |prior| prior.visits);
        self.dirty.insert(
            p.char_id,
            PositionCheckpoint {
                owner,
                saved: saved_character(p.char_id),
                position: pose,
                lease,
                visits,
            },
        );
    }
}

impl Checkpoints {
    pub(super) fn track_positions(
        &mut self,
        sessions: &BTreeMap<SocketId, super::Session>,
        peers: &[WorldPeerState],
        tick: u64,
    ) {
        let positions: BTreeMap<_, _> = peers.iter().map(|p| (p.char_id, p)).collect();
        for session in sessions.values() {
            if let (Some(owner), Some(id)) = (session.owner, session.character)
                && let Some(p) = positions.get(&id)
            {
                let offset = session.lease.map_or(0, |lease| lease.saved.0 % 100);
                self.stage(owner, session.lease, p, tick % 100 == offset);
            }
        }
    }
}
impl FreeWorldActor {
    pub(super) fn checkpoint_socket(&mut self, socket: SocketId) {
        if let Some(s) = self.sessions.get(&socket)
            && let (Some(owner), Some(id)) = (s.owner, s.character)
            && let Some(p) = sim_core::player_state(&mut self.world, id)
        {
            self.checkpoints.stage(owner, s.lease, &p, true);
        }
    }

    pub(super) async fn drain(&mut self) -> Result<(), &'static str> {
        self.accounts
            .runtime
            .draining
            .store(true, std::sync::atomic::Ordering::Release);
        for id in self.sessions.keys().copied().collect::<Vec<_>>() {
            if let Some(live) = self.routing.cancel(id) {
                self.checkpoints.transferred(live);
            } else {
                self.checkpoint_socket(id);
            }
        }
        self.flush_positions().await;
        let result = self.flush_battles(true).await;
        let positions = self
            .checkpoints
            .dirty
            .is_empty()
            .then_some(())
            .ok_or("positions_not_committed");
        for id in self.sessions.keys().copied().collect::<Vec<_>>() {
            self.release(id);
        }
        result.and(positions)
    }

    pub(super) async fn flush_positions(&mut self) {
        if self.checkpoints.dirty.is_empty() {
            return;
        }
        let dirty: BTreeMap<_, _> = self
            .checkpoints
            .dirty
            .extract_if(.., |id, _| !self.routing.paused(*id))
            .collect();
        if dirty.is_empty() {
            return;
        }
        let rows = dirty.values().copied().collect();
        let accounts = self.accounts.clone();
        let command = accounts.write(accounts.db.save_checkpoints(rows));
        let result = if accounts
            .runtime
            .draining
            .load(std::sync::atomic::Ordering::Acquire)
        {
            command.await.map_err(super::error_key)
        } else {
            self.wait_for_db(None, command).await
        };
        if result.is_err() {
            for (id, row) in dirty {
                self.checkpoints
                    .dirty
                    .entry(id)
                    .and_modify(|next| {
                        if next.lease == row.lease {
                            next.visits |= row.visits;
                        }
                    })
                    .or_insert(row);
            }
        }
    }
}
