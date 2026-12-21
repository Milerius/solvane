//! Server interest management. A grid belongs to one field copy or isolated instance.
//! Distance is evaluated only within the domain's 7 by 7 neighborhood.
mod bucket;
use bucket::{Bucket, Query};
use kernel::{CharId, MatchId, SpaceId, WorldPos};
use sim_core::WorldPeerState as Peer;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap};

const CELL: i32 = 16_000;
const ENTER: u64 = 35_000;
const LEAVE: u64 = 42_000;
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

/// Visit the intersection first, then each remaining group. An ID cannot
/// masquerade as an ally by sharing a prefix with a different formation.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Group {
    Both(u64, MatchId),
    Party(u64),
    Battle(MatchId),
}

impl Allies {
    fn groups(self) -> [Option<Group>; 3] {
        [
            self.party.zip(self.battle).map(|(p, b)| Group::Both(p, b)),
            self.party.map(Group::Party),
            self.battle.map(Group::Battle),
        ]
    }
}

impl Group {
    fn priority(self) -> (bool, bool) {
        match self {
            Self::Both(..) => (false, false),
            Self::Party(_) => (false, true),
            Self::Battle(_) => (true, false),
        }
    }
}

#[derive(Clone, Copy)]
struct Candidate<'a> {
    peer: &'a Peer,
    scope: Scope,
    allies: Allies,
}

#[derive(Default)]
pub(super) struct Grid<'a> {
    subjects: BTreeMap<CharId, Candidate<'a>>,
    cells: HashMap<(Scope, i32, i32), Bucket<'a>>,
    groups: HashMap<(Scope, Group), Bucket<'a>>,
}

#[derive(Default)]
pub(super) struct Visibility {
    domain: Option<Scope>,
    peers: BTreeSet<CharId>,
}

fn cell(pos: WorldPos) -> (i32, i32) {
    (pos.x_mm.div_euclid(CELL), pos.z_mm.div_euclid(CELL))
}

// Bound both operands before squaring, including at the extremes of i32.
fn distance(a: WorldPos, b: WorldPos) -> Option<u64> {
    let x = u64::from(a.x_mm.abs_diff(b.x_mm));
    let z = u64::from(a.z_mm.abs_diff(b.z_mm));
    (x <= LEAVE && z <= LEAVE).then(|| x * x + z * z)
}

type Rank = (bool, bool, u64, CharId);

impl Candidate<'_> {
    fn rank(self, other: Self, known: &Visibility) -> Option<Rank> {
        let id = other.peer.char_id;
        if self.peer.char_id == id {
            return None;
        }
        let d = distance(self.peer.pos, other.peer.pos)?;
        if d > LEAVE * LEAVE || (d > ENTER * ENTER && !known.peers.contains(&id)) {
            return None;
        }
        let party = self.allies.party.is_some() && self.allies.party == other.allies.party;
        let battle = self.allies.battle.is_some() && self.allies.battle == other.allies.battle;
        Some((!party, !battle, d, id))
    }
}

impl<'a> Grid<'a> {
    pub fn insert(&mut self, peer: &'a Peer, scope: Scope, allies: Allies) {
        let std::collections::btree_map::Entry::Vacant(slot) = self.subjects.entry(peer.char_id)
        else {
            // Local authoritative subjects are installed before read-only neighbors.
            return;
        };
        let row = Candidate {
            peer,
            scope,
            allies,
        };
        let (x, z) = cell(peer.pos);
        slot.insert(row);
        for group in allies.groups().into_iter().flatten() {
            self.groups.entry((scope, group)).or_default().push(row);
        }
        self.cells.entry((scope, x, z)).or_default().push(row);
    }

    pub fn view(&self, id: CharId, known: &mut Visibility) -> Vec<Peer> {
        self.select(id, known).0
    }

    fn select(&self, id: CharId, known: &mut Visibility) -> (Vec<Peer>, usize) {
        let Some(&me) = self.subjects.get(&id) else {
            *known = Visibility::default();
            return (Vec::new(), 0);
        };
        if known.domain.replace(me.scope) != Some(me.scope) {
            known.peers.clear();
        }
        let mut query = Query {
            me,
            known,
            priority: (true, true),
            nearest: BinaryHeap::with_capacity(REMOTE),
            inspected: 0,
        };
        for group in me.allies.groups().into_iter().flatten() {
            if query.nearest.len() == REMOTE {
                break;
            }
            if let Some(bucket) = self.groups.get(&(me.scope, group)) {
                query.priority = group.priority();
                bucket.visit(&mut query);
            }
        }
        if query.nearest.len() < REMOTE {
            query.priority = (true, true);
            self.visit_cells(&mut query);
        }
        let Query {
            nearest, inspected, ..
        } = query;
        let mut result = Vec::with_capacity(nearest.len() + 1);
        result.push(me.peer.clone());
        known.peers.clear();
        for (_, _, _, other) in nearest.into_sorted_vec() {
            known.peers.insert(other);
            result.push(self.subjects[&other].peer.clone());
        }
        (result, inspected)
    }

    fn visit_cells(&self, query: &mut Query<'_, '_>) {
        let me = query.me;
        let (x, z) = cell(me.peer.pos);
        let mut cells = Vec::with_capacity(8);
        for i in x - 3..=x + 3 {
            for j in z - 3..=z + 3 {
                if let Some(bucket) = self.cells.get(&(me.scope, i, j))
                    && let Some(lower) = bucket.lower(query)
                {
                    cells.push((lower, bucket));
                }
            }
        }
        cells.sort_unstable_by_key(|row| row.0);
        for (lower, bucket) in cells {
            if !query.useful(lower) {
                break;
            }
            bucket.visit(query);
        }
    }
}

#[cfg(test)]
pub(crate) mod tests;
