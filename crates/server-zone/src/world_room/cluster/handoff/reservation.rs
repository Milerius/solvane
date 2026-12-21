use super::super::{
    CONTROLS, Directory, FULL, INSTANCES, Node, Ordering, REQUESTS, Result, Shard, ShardKey,
    UNAVAILABLE, gateway,
};
use super::Batch;
use std::collections::VecDeque;

/// A reservation is a scoped credit. Its drop rolls back admission on every
/// error path and lets SIGTERM wait for any already submitted writer command.
pub(in crate::world_room) struct Reservation {
    pub(super) node: Node,
    pub(super) destination: Option<ShardKey>,
}

impl Reservation {
    pub(super) fn dungeon(node: &Node) -> Result<Self> {
        let mut d = node.cluster.lock()?;
        if d.closing || d.private + d.allocated >= INSTANCES || node.key.shard.private() {
            return Err(FULL);
        }
        d.allocated += 1;
        d.inflight += 1;
        Ok(Self {
            node: node.clone(),
            destination: None,
        })
    }

    pub(super) fn field(node: &Node, shard: Shard) -> Result<Self> {
        let mut d = node.cluster.lock()?;
        if d.closing {
            return Err(UNAVAILABLE);
        }
        let Shard::Field(zone, copy) = shard else {
            return Err(UNAVAILABLE);
        };
        let key = if node.key.shard.private() {
            ShardKey {
                realm: node.key.realm,
                shard,
            }
        } else {
            d.field(node.key.realm, zone, copy)?
        };
        if d.load(key) >= key.capacity() {
            return Err(FULL);
        }
        node.cluster.open(&mut d, key, None)?;
        let lane = d.lanes.get_mut(&key).ok_or(UNAVAILABLE)?;
        if lane.incoming + lane.transfers.len() >= CONTROLS {
            return Err(FULL);
        }
        lane.incoming += 1;
        d.inflight += 1;
        Ok(Self {
            node: node.clone(),
            destination: Some(key),
        })
    }

    fn migrate(&self, d: &mut Directory, target: ShardKey, batch: &Batch) -> Result {
        let src = self.node.key;
        for seat in &batch.seats {
            let r = seat.receipt;
            if r.source != src
                || r.target != target
                || d.routes.seat(r.fence.saved) != Some((src, seat.socket))
                || !d
                    .links
                    .get(&seat.socket)
                    .is_some_and(|link| link.key == src && link.joined)
            {
                return Err(UNAVAILABLE);
            }
        }
        let mut pending = VecDeque::new();
        let source = d.lanes.get_mut(&src).ok_or(UNAVAILABLE)?;
        source
            .replicas
            .revoke(batch.seats.iter().map(|s| s.entity.0.char_id));
        let queue = std::mem::take(&mut source.requests);
        for event in queue {
            if batch.seats.iter().any(|s| {
                gateway::socket(&event) == Some(s.socket)
                    || gateway::character(&event) == Some(s.receipt.fence.saved)
            }) {
                pending.push_back(event);
            } else {
                source.requests.push_back(event);
            }
        }
        for seat in &batch.seats {
            let saved = seat.receipt.fence.saved;
            d.routes.bind(saved, target, seat.socket);
            let link = d.links.get_mut(&seat.socket).ok_or(UNAVAILABLE)?;
            link.key = target;
        }
        let dest = d.lanes.get_mut(&target).ok_or(UNAVAILABLE)?;
        for event in pending {
            if dest.requests.len() < REQUESTS {
                dest.requests.push_back(event);
            } else if let Some(link) = gateway::socket(&event).and_then(|id| d.links.get(&id)) {
                link.out.close();
            }
        }
        Ok(())
    }

    pub(super) fn dispatch(self, batch: Batch) -> Result {
        let first = batch.seats.first().ok_or(UNAVAILABLE)?;
        let target = first.receipt.target;
        let mut d = self.node.cluster.lock()?;
        if let Some(key) = self.destination {
            if key != target {
                return Err(UNAVAILABLE);
            }
        } else {
            if !target.shard.private() || d.lanes.contains_key(&target) {
                return Err(UNAVAILABLE);
            }
            self.node.cluster.open(&mut d, target, None)?;
        }
        self.migrate(&mut d, target, &batch)?;
        let dest = d.lanes.get_mut(&target).ok_or(UNAVAILABLE)?;
        let count = batch.seats.len() as u64;
        dest.transfers.push_back(batch);
        dest.ready.notify_one();
        self.node
            .cluster
            .0
            .accounts
            .runtime
            .shard_handoffs
            .fetch_add(count, Ordering::Relaxed);
        Ok(())
    }
}

impl Drop for Reservation {
    fn drop(&mut self) {
        if let Ok(mut d) = self.node.cluster.lock() {
            if let Some(key) = self.destination {
                if let Some(lane) = d.lanes.get_mut(&key) {
                    lane.incoming = lane.incoming.saturating_sub(1);
                }
            } else {
                d.allocated = d.allocated.saturating_sub(1);
            }
            d.inflight = d.inflight.saturating_sub(1);
            if d.inflight == 0 {
                self.node.cluster.0.idle.notify_one();
            }
        }
    }
}
