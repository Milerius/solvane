//! Neighbor pages can only enter the read-only visibility grid. Sessions,
//! interaction targets and dungeon scenes never cross this interface.
use super::super::{CombatRoom, FreeWorldActor, SpaceId, WorldPeerState};
use super::{Arc, CharId, Node, Routing, Shard, ShardKey, Zone};
use sim_core::{FreeWorldClock, SkiffState};

#[derive(Default)]
pub(super) struct Page {
    tick: u64,
    peers: Arc<Vec<WorldPeerState>>,
}

impl Page {
    pub(super) fn revoke(&mut self, ids: impl Iterator<Item = CharId>) {
        for id in ids {
            Arc::make_mut(&mut self.peers).retain(|p| p.char_id != id);
        }
    }
}

#[derive(Default)]
pub(in crate::world_room) struct Neighbors {
    pub(in crate::world_room) realm: &'static str,
    pub(in crate::world_room) pages: Vec<Arc<Vec<WorldPeerState>>>,
}

impl Node {
    fn neighbors(&self) -> Neighbors {
        let realm = self.key.realm;
        let Shard::Field(zone, copy) = self.key.shard else {
            return Neighbors::default();
        };
        if zone == Zone::Dawnbreak {
            return Neighbors::default();
        }
        let Ok(d) = self.cluster.lock() else {
            return Neighbors::default();
        };
        let now = self.cluster.clock();
        let pages = Zone::ALL
            .iter()
            .filter(|&&other| other != zone && other != Zone::Dawnbreak)
            .filter_map(|&other| d.lanes.get(&ShardKey::field(realm, other, copy)))
            .filter(|lane| now.saturating_sub(lane.replicas.tick) <= 2)
            .map(|lane| lane.replicas.peers.clone())
            .collect();
        Neighbors { realm, pages }
    }
}

impl Routing {
    pub(in crate::world_room) fn neighbors(&self) -> Neighbors {
        self.node
            .as_ref()
            .map_or_else(Neighbors::default, Node::neighbors)
    }

    pub(in crate::world_room) fn publish(&self, players: &[WorldPeerState], combat: &CombatRoom) {
        let Some(node) = &self.node else { return };
        let Shard::Field(zone, _) = node.key.shard else {
            return;
        };
        if zone == Zone::Dawnbreak {
            return;
        }
        let peers = players
            .iter()
            .filter(|p| {
                p.space == SpaceId::Exterior
                    && (p.aboard_skiff || zone == Zone::from_pose(p.space, p.region))
                    && !sim_core::is_bot_id(p.char_id)
                    && combat
                        .battle(p.char_id)
                        .is_none_or(|b| b.dungeon().run == 0)
            })
            .cloned()
            .collect::<Vec<_>>();
        let page = Page {
            tick: node.cluster.clock(),
            peers: Arc::new(peers),
        };
        if let Ok(mut d) = node.cluster.lock()
            && let Some(lane) = d.lanes.get_mut(&node.key)
        {
            lane.replicas = page;
        }
    }

    pub(in crate::world_room) fn record_tick(&self, cost: u16) {
        if let Some(node) = &self.node
            && let Ok(mut d) = node.cluster.lock()
            && let Some(lane) = d.lanes.get_mut(&node.key)
        {
            lane.tick_us = cost;
        }
    }
}

impl FreeWorldActor {
    pub(in crate::world_room) fn synchronize_clock(&mut self) {
        let Some(node) = &self.routing.node else {
            return;
        };
        let now = node.cluster.clock();
        let tick = self.world.resource::<FreeWorldClock>().tick;
        if let Ok(d) = node.cluster.lock()
            // The first actor may already have published this tick. Lagging
            // rooms need the previous phase as input to their own ECS step.
            && let Some((at, skiff)) = d.skiff.filter(|(at, _)| *at < now).or(d.previous_skiff)
            && at >= tick
            && at < now
        {
            self.world.resource_mut::<FreeWorldClock>().tick = at;
            *self.world.resource_mut::<SkiffState>() = skiff;
        }
    }

    pub(in crate::world_room) fn publish_clock(&self, tick: u64) {
        // Field shards and private rooms share one sky. A lagging room must
        // never rewind the clock, nor should a new shard accelerate it.
        self.accounts
            .runtime
            .world_tick
            .fetch_max(tick, std::sync::atomic::Ordering::Relaxed);
        if let Some(node) = &self.routing.node
            && let Ok(mut d) = node.cluster.lock()
            && d.skiff.is_none_or(|(at, _)| at < tick)
        {
            d.previous_skiff = d.skiff;
            d.skiff = Some((tick, *self.world.resource::<SkiffState>()));
        }
    }
}
