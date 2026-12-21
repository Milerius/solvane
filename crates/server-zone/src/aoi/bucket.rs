//! Exact branch and bound. Dense cells partition row indices once per tick.
//! Branches use an implicit binary tree in one reusable array.
use super::{Allies, Columns, ENTER, LEAVE, REMOTE, Rank, distance};
use kernel::{CharId, WorldPos};
use std::collections::BinaryHeap;

const LEAF: usize = 12;

#[derive(Default)]
pub(super) struct Bucket {
    rows: Vec<usize>,
    bounds: Option<Bounds>,
    tree: Vec<Bounds>,
}

pub(super) struct Query<'a> {
    pub hot: &'a Columns,
    pub me: usize,
    pub pos: WorldPos,
    pub allies: Allies,
    pub known: &'a [CharId],
    pub priority: u8,
    pub nearest: &'a mut BinaryHeap<Rank>,
    pub inspected: usize,
}

impl Query<'_> {
    pub fn useful(&self, lower: Rank) -> bool {
        self.nearest.len() < REMOTE || self.nearest.peek().is_some_and(|worst| lower < *worst)
    }

    fn rank(&self, row: usize) -> Option<Rank> {
        if row == self.me {
            return None;
        }
        let hot = self.hot;
        let d = distance(self.pos, hot.position(row))?;
        // Exactly one of the intersection, party, battle and spatial passes owns each row.
        let party = self.allies.party.is_some() && self.allies.party == hot.parties[row];
        let battle = self.allies.battle.is_some() && self.allies.battle == hot.battles[row];
        let priority = 2 * u8::from(!party) + u8::from(!battle);
        if d > LEAVE * LEAVE || priority != self.priority {
            return None;
        }
        // Only a row that would be kept pays for the hysteresis lookup. At 48
        // identities one linear pass beats keeping the history sorted.
        let rank = Rank::new(priority, d, hot.char_ids[row], row);
        (self.useful(rank) && (d <= ENTER * ENTER || self.known.contains(&rank.id())))
            .then_some(rank)
    }

    fn scan(&mut self, rows: &[usize]) {
        self.inspected += rows.len();
        for &row in rows {
            let Some(rank) = self.rank(row) else { continue };
            if self.nearest.len() < REMOTE {
                self.nearest.push(rank);
            } else if let Some(mut worst) = self.nearest.peek_mut() {
                *worst = rank;
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Bounds {
    x: (i32, i32),
    z: (i32, i32),
    first: CharId,
}

impl Bounds {
    fn one(row: usize, hot: &Columns) -> Self {
        let p = hot.position(row);
        Self {
            x: (p.x_mm, p.x_mm),
            z: (p.z_mm, p.z_mm),
            first: hot.char_ids[row],
        }
    }

    fn union(self, rhs: Self) -> Self {
        Self {
            x: (self.x.0.min(rhs.x.0), self.x.1.max(rhs.x.1)),
            z: (self.z.0.min(rhs.z.0), self.z.1.max(rhs.z.1)),
            first: self.first.min(rhs.first),
        }
    }

    fn lower(self, query: &Query<'_>) -> Option<Rank> {
        let mut closest = query.pos;
        closest.x_mm = closest.x_mm.clamp(self.x.0, self.x.1);
        closest.z_mm = closest.z_mm.clamp(self.z.0, self.z.1);
        let d = distance(query.pos, closest)?;
        (d <= LEAVE * LEAVE).then_some(Rank::new(query.priority, d, self.first, 0))
    }
}

fn build(tree: &mut Vec<Bounds>, node: usize, rows: &mut [usize], hot: &Columns) {
    let bounds = rows[1..].iter().fold(Bounds::one(rows[0], hot), |b, &r| {
        b.union(Bounds::one(r, hot))
    });
    if tree.len() <= node {
        tree.resize(node + 1, bounds);
    }
    tree[node] = bounds;
    if rows.len() > LEAF {
        let axis = if bounds.x.0.abs_diff(bounds.x.1) >= bounds.z.0.abs_diff(bounds.z.1) {
            &hot.x_mm
        } else {
            &hot.z_mm
        };
        let half = rows.len() / 2;
        rows.select_nth_unstable_by_key(half, |&i| (axis[i], hot.char_ids[i]));
        let (left, right) = rows.split_at_mut(half);
        build(tree, node * 2 + 1, left, hot);
        build(tree, node * 2 + 2, right, hot);
    }
}

fn visit(tree: &[Bounds], node: usize, rows: &[usize], query: &mut Query<'_>) {
    if rows.len() <= LEAF {
        query.scan(rows);
        return;
    }
    let (left, right) = rows.split_at(rows.len() / 2);
    let a = node * 2 + 1;
    let b = a + 1;
    let mut pair = [
        (tree[a].lower(query), a, left),
        (tree[b].lower(query), b, right),
    ];
    if pair[0].0 > pair[1].0 {
        pair.swap(0, 1);
    }
    for (lower, child, part) in pair {
        if lower.is_some_and(|r| query.useful(r)) {
            visit(tree, child, part, query);
        }
    }
}

impl Bucket {
    pub fn clear(&mut self) {
        self.rows.clear();
        self.bounds = None;
        self.tree.clear();
    }

    pub fn push(&mut self, row: usize, hot: &Columns) {
        self.tree.clear();
        let bounds = Bounds::one(row, hot);
        self.bounds = Some(self.bounds.map_or(bounds, |b| b.union(bounds)));
        self.rows.push(row);
    }

    pub fn lower(&self, query: &Query<'_>) -> Option<Rank> {
        self.bounds?.lower(query)
    }

    pub fn visit(&mut self, query: &mut Query<'_>) {
        if self.rows.len() <= LEAF * 2 {
            query.scan(&self.rows);
        } else {
            if self.tree.is_empty() {
                build(&mut self.tree, 0, &mut self.rows, query.hot);
            }
            visit(&self.tree, 0, &self.rows, query);
        }
    }
}
