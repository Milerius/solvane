//! Build the shared bucket index once per tick, then select each socket's view.

use super::{WorldPeerState as Peer, snapshot_free_world};
use bevy_ecs::world::World;
use kernel::{CharId, SpaceId};
use sim_math::{buckets_within_range, spatial_bucket};
use std::collections::BTreeMap;

const BUCKET_MM: i32 = 4000;
const RADIUS: u32 = 6;
const LIMIT: usize = 32;

fn bucket(peer: &Peer) -> (SpaceId, i32, i32) {
    (
        peer.space,
        spatial_bucket(peer.pos.x_mm, BUCKET_MM),
        spatial_bucket(peer.pos.z_mm, BUCKET_MM),
    )
}

/// Immutable index of a single tick, shared by all recipients.
pub struct SpatialIndex<'a> {
    viewers: BTreeMap<CharId, &'a Peer>,
    buckets: BTreeMap<(SpaceId, i32, i32), Vec<&'a Peer>>,
}

impl<'a> SpatialIndex<'a> {
    /// Indexes each peer in exactly one space and one 8 by 8 cell bucket.
    pub fn new(players: &'a [Peer]) -> Self {
        let mut index = Self {
            viewers: BTreeMap::new(),
            buckets: BTreeMap::new(),
        };
        for peer in players {
            index.viewers.insert(peer.char_id, peer);
            index.buckets.entry(bucket(peer)).or_default().push(peer);
        }
        index
    }

    /// Nearest 32 including self. Ties favor self, then lower character IDs.
    pub fn snapshot_for_viewer(&self, id: CharId) -> Vec<Peer> {
        self.snapshot_matching(id, |_| true)
    }

    /// Apply the caller's visibility boundary before ranking candidates. A
    /// hidden peer cannot displace an eligible neighbor from the bounded view.
    pub fn snapshot_matching(&self, id: CharId, visible: impl Fn(CharId) -> bool) -> Vec<Peer> {
        let Some(viewer) = self.viewers.get(&id) else {
            return vec![];
        };
        let (space, x, z) = bucket(viewer);
        let mut candidates = Vec::new();
        let bounds = (space, x.saturating_sub_unsigned(RADIUS), i32::MIN)
            ..=(space, x.saturating_add_unsigned(RADIUS), i32::MAX);
        for (&(_, bx, bz), group) in self.buckets.range(bounds) {
            if buckets_within_range(x, z, bx, bz, RADIUS) {
                candidates.extend(group.iter().copied().filter(|p| visible(p.char_id)));
            }
        }
        let order = |peer: &&Peer| {
            let dx = i64::from(peer.pos.x_mm - viewer.pos.x_mm);
            let dz = i64::from(peer.pos.z_mm - viewer.pos.z_mm);
            (dx * dx + dz * dz, peer.char_id != id, peer.char_id)
        };
        if candidates.len() > LIMIT {
            candidates.select_nth_unstable_by_key(LIMIT, order);
            candidates.truncate(LIMIT);
        }
        candidates.sort_unstable_by_key(order);
        candidates.into_iter().cloned().collect()
    }
}

/// One-off view for a new arrival. For broadcasts reuse a single spatial index.
pub fn snapshot_for_viewer(world: &mut World, id: CharId) -> Vec<Peer> {
    SpatialIndex::new(&snapshot_free_world(world)).snapshot_for_viewer(id)
}
