//! Per-tick interest grid. Only selected wire rows need names, gear or appearance.
#[path = "aoi/bucket.rs"]
mod bucket;
#[path = "aoi/hash.rs"]
pub(super) mod hash;
use bucket::{Bucket, Query};
use hash::Index;
use kernel::{CharId, MatchId, SpaceId, WorldPos};
use sim_core::WorldPeerState as Peer;
#[cfg(test)]
use std::collections::BTreeSet;
use std::collections::{BinaryHeap, hash_map::Entry};

const CELL: i32 = 16_000;
const ENTER: u32 = 35_000;
const LEAVE: u32 = 42_000;
pub(super) const REMOTE: usize = 48;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct Scope {
    pub realm: &'static str,
    pub run: u64,
    pub space: SpaceId,
}

#[derive(Clone, Copy, Default)]
pub(super) struct Allies {
    pub party: Option<u64>,
    pub battle: Option<MatchId>,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Group {
    Both(u64, MatchId),
    Party(u64),
    Battle(MatchId),
}

impl Allies {
    // The array index is the two-bit rank: missing party, then missing battle.
    fn groups(self) -> [Option<Group>; 3] {
        [
            self.party.zip(self.battle).map(|(p, b)| Group::Both(p, b)),
            self.party.map(Group::Party),
            self.battle.map(Group::Battle),
        ]
    }
}

#[derive(Default)]
struct Columns {
    x_mm: Vec<i32>,
    z_mm: Vec<i32>,
    char_ids: Vec<CharId>,
    parties: Vec<Option<u64>>,
    battles: Vec<Option<MatchId>>,
    scopes: Vec<Scope>,
}

impl Columns {
    fn clear(&mut self) {
        self.x_mm.clear();
        self.z_mm.clear();
        self.char_ids.clear();
        self.parties.clear();
        self.battles.clear();
        self.scopes.clear();
    }

    fn push(&mut self, peer: &Peer, scope: Scope, allies: Allies) {
        self.x_mm.push(peer.pos.x_mm);
        self.z_mm.push(peer.pos.z_mm);
        self.char_ids.push(peer.char_id);
        self.parties.push(allies.party);
        self.battles.push(allies.battle);
        self.scopes.push(scope);
    }

    fn position(&self, row: usize) -> WorldPos {
        WorldPos {
            x_mm: self.x_mm[row],
            y_mm: 0,
            z_mm: self.z_mm[row],
        }
    }
}

/// All scratch storage except borrowed wire rows can outlive a tick.
#[derive(Default)]
pub(super) struct GridStorage {
    hot: Columns,
    subjects: Index<CharId, usize>,
    cells: Index<(Scope, i32, i32), usize>,
    groups: Index<(Scope, Group), usize>,
    buckets: Vec<Bucket>,
    used: usize,
}

#[derive(Default)]
pub(super) struct Grid<'a> {
    storage: GridStorage,
    peers: Vec<&'a Peer>,
}

#[derive(Default)]
pub(super) struct Visibility {
    domain: Option<Scope>,
    peers: Vec<CharId>,
}

fn cell(pos: WorldPos) -> (i32, i32) {
    (pos.x_mm.div_euclid(CELL), pos.z_mm.div_euclid(CELL))
}

// Bound both operands before squaring. 2 * 42_000^2 fits in u32.
fn distance(a: WorldPos, b: WorldPos) -> Option<u32> {
    let x = a.x_mm.abs_diff(b.x_mm);
    let z = a.z_mm.abs_diff(b.z_mm);
    (x <= LEAVE && z <= LEAVE).then(|| x * x + z * z)
}

/// Priority, squared distance, identity, then grid row, from the highest bit.
/// One integer comparison ranks two peers. The identity is unique, so the row
/// is only cargo and can never decide an order.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Rank(u128);

impl Rank {
    const ROW_BITS: u32 = 30;

    fn new(priority: u8, distance: u32, id: CharId, row: usize) -> Self {
        debug_assert!(priority < 4 && row < 1 << Self::ROW_BITS);
        let near = (u128::from(priority) << 32) | u128::from(distance);
        Self((((near << 64) | u128::from(id.0)) << Self::ROW_BITS) | row as u128)
    }

    #[expect(clippy::cast_possible_truncation, reason = "Unpacks the low 64 bits")]
    fn id(self) -> CharId {
        CharId((self.0 >> Self::ROW_BITS) as u64)
    }

    fn row(self) -> usize {
        (self.0 & ((1 << Self::ROW_BITS) - 1)) as usize
    }
}

pub(super) struct AoiScratch {
    nearest: BinaryHeap<Rank>,
    cells: Vec<(Rank, usize)>,
}

impl Default for AoiScratch {
    fn default() -> Self {
        Self {
            nearest: BinaryHeap::with_capacity(REMOTE),
            cells: Vec::with_capacity(49),
        }
    }
}

fn bucket_slot(used: &mut usize, buckets: &mut Vec<Bucket>) -> usize {
    let slot = *used;
    *used += 1;
    if slot == buckets.len() {
        buckets.push(Bucket::default());
    } else {
        buckets[slot].clear();
    }
    slot
}

impl<'a> Grid<'a> {
    pub fn rebuild(mut storage: GridStorage, capacity: usize) -> Self {
        storage.hot.clear();
        storage.subjects.clear();
        storage.subjects.reserve(capacity);
        storage.groups.clear();
        storage.cells.clear();
        storage.used = 0;
        Self {
            storage,
            peers: Vec::with_capacity(capacity),
        }
    }

    pub fn recycle(self) -> GridStorage {
        self.storage
    }

    pub fn insert(&mut self, peer: &'a Peer, scope: Scope, allies: Allies) {
        let s = &mut self.storage;
        let Entry::Vacant(slot) = s.subjects.entry(peer.char_id) else {
            // Local authoritative subjects precede read-only neighbors.
            return;
        };
        let row = self.peers.len();
        slot.insert(row);
        self.peers.push(peer);
        s.hot.push(peer, scope, allies);
        let (x, z) = cell(peer.pos);
        let cell = *s
            .cells
            .entry((scope, x, z))
            .or_insert_with(|| bucket_slot(&mut s.used, &mut s.buckets));
        s.buckets[cell].push(row, &s.hot);
        for group in allies.groups().into_iter().flatten() {
            let i = *s
                .groups
                .entry((scope, group))
                .or_insert_with(|| bucket_slot(&mut s.used, &mut s.buckets));
            s.buckets[i].push(row, &s.hot);
        }
    }

    #[cfg(test)]
    pub fn view(&mut self, id: CharId, known: &mut Visibility) -> Vec<Peer> {
        self.select(id, known).0
    }

    #[cfg(test)]
    fn select(&mut self, id: CharId, known: &mut Visibility) -> (Vec<Peer>, usize) {
        let mut out = Vec::new();
        let inspected = self.view_into(id, known, &mut AoiScratch::default(), &mut out);
        (out, inspected)
    }

    pub fn view_into(
        &mut self,
        id: CharId,
        known: &mut Visibility,
        scratch: &mut AoiScratch,
        out: &mut Vec<Peer>,
    ) -> usize {
        let s = &mut self.storage;
        let Some(&me) = s.subjects.get(&id) else {
            known.domain = None;
            known.peers.clear();
            out.clear();
            return 0;
        };
        let scope = s.hot.scopes[me];
        if known.domain.replace(scope) != Some(scope) {
            known.peers.clear();
        }
        let inspected = s.search(me, scope, &known.peers, scratch);
        // Consume and restore the same backing allocation even on empty views.
        let mut sorted = std::mem::take(&mut scratch.nearest).into_vec();
        sorted.sort_unstable();
        known.peers.clear();
        known.peers.extend(sorted.iter().map(|rank| rank.id()));
        let rows = std::iter::once(me).chain(sorted.iter().map(|rank| rank.row()));
        refresh(out, rows.map(|row| self.peers[row]));
        sorted.clear();
        scratch.nearest = BinaryHeap::from(sorted);
        inspected
    }
}

// Both the selected view and neighboring shard pages reuse their row strings.
pub(super) fn refresh<'a>(out: &mut Vec<Peer>, rows: impl Iterator<Item = &'a Peer>) {
    out.reserve(rows.size_hint().0.saturating_sub(out.len()));
    let mut count = 0;
    for row in rows {
        if let Some(slot) = out.get_mut(count) {
            slot.clone_from(row);
        } else {
            out.push(row.clone());
        }
        count += 1;
    }
    out.truncate(count);
}

impl GridStorage {
    fn search(
        &mut self,
        me: usize,
        scope: Scope,
        known: &[CharId],
        scratch: &mut AoiScratch,
    ) -> usize {
        let allies = Allies {
            party: self.hot.parties[me],
            battle: self.hot.battles[me],
        };
        let pos = self.hot.position(me);
        let mut query = Query {
            hot: &self.hot,
            me,
            pos,
            allies,
            known,
            priority: 3,
            nearest: &mut scratch.nearest,
            inspected: 0,
        };
        for (priority, group) in (0..).zip(allies.groups()) {
            if query.nearest.len() == REMOTE {
                return query.inspected;
            }
            if let Some(group) = group
                && let Some(&i) = self.groups.get(&(scope, group))
            {
                query.priority = priority;
                self.buckets[i].visit(&mut query);
            }
        }
        if query.nearest.len() < REMOTE {
            query.priority = 3;
            let cells = &mut scratch.cells;
            cells.clear();
            let mut include = |slot: usize| {
                if let Some(lower) = self.buckets[slot].lower(&query) {
                    cells.push((lower, slot));
                }
            };
            // A compact plaza has fewer occupied cells than the 7x7 stencil.
            // Avoid 49 tuple hashes there, but bound scans of sparse, retired grids.
            if self.cells.len() <= 49 && self.cells.capacity() <= 112 {
                for (&(domain, _, _), &slot) in &self.cells {
                    if domain == scope {
                        include(slot);
                    }
                }
            } else {
                let (x, z) = cell(pos);
                for i in x - 3..=x + 3 {
                    for j in z - 3..=z + 3 {
                        if let Some(&slot) = self.cells.get(&(scope, i, j)) {
                            include(slot);
                        }
                    }
                }
            }
            cells.sort_unstable_by_key(|row| row.0);
            for &(lower, slot) in cells.iter() {
                if !query.useful(lower) {
                    break;
                }
                self.buckets[slot].visit(&mut query);
            }
        }
        query.inspected
    }
}

#[cfg(test)]
#[path = "aoi/tests.rs"]
pub(crate) mod tests;

#[cfg(test)]
#[path = "aoi/reuse.rs"]
mod reuse;
