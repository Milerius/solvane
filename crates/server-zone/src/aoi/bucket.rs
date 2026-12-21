//! Exact branch and bound for crowded cells. A balanced k-d tree is built
//! once per occupied hot cell and shared by all viewers for this tick.
use super::{Candidate, LEAVE, REMOTE, Rank, Visibility, distance};
use kernel::CharId;
use std::{cell::OnceCell, collections::BinaryHeap};

const LEAF: usize = 12;

#[derive(Default)]
pub(super) struct Bucket<'a> {
    rows: Vec<Candidate<'a>>,
    bounds: Option<Bounds>,
    tree: OnceCell<Tree<'a>>,
}

pub(super) struct Query<'a, 'h> {
    pub me: Candidate<'a>,
    pub known: &'h Visibility,
    pub priority: (bool, bool),
    pub nearest: BinaryHeap<Rank>,
    pub inspected: usize,
}

impl Query<'_, '_> {
    pub fn useful(&self, lower: Rank) -> bool {
        self.nearest.len() < REMOTE || self.nearest.peek().is_some_and(|&worst| lower < worst)
    }

    fn scan(&mut self, rows: &[Candidate<'_>]) {
        self.inspected += rows.len();
        for &other in rows {
            let Some(rank) = self.me.rank(other, self.known) else {
                continue;
            };
            // The same subject can occur in both group indexes and in the
            // spatial grid. Exactly one pass owns its actual priority pair.
            if (rank.0, rank.1) != self.priority {
                continue;
            }
            if self.nearest.len() < REMOTE {
                self.nearest.push(rank);
            } else if let Some(mut worst) = self.nearest.peek_mut()
                && rank < *worst
            {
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
    fn one(row: Candidate<'_>) -> Self {
        let p = row.peer.pos;
        Self {
            x: (p.x_mm, p.x_mm),
            z: (p.z_mm, p.z_mm),
            first: row.peer.char_id,
        }
    }

    fn union(self, rhs: Self) -> Self {
        Self {
            x: (self.x.0.min(rhs.x.0), self.x.1.max(rhs.x.1)),
            z: (self.z.0.min(rhs.z.0), self.z.1.max(rhs.z.1)),
            first: self.first.min(rhs.first),
        }
    }

    fn lower(self, query: &Query<'_, '_>) -> Option<Rank> {
        let me = query.me;
        let mut closest = me.peer.pos;
        closest.x_mm = closest.x_mm.clamp(self.x.0, self.x.1);
        closest.z_mm = closest.z_mm.clamp(self.z.0, self.z.1);
        let d = distance(me.peer.pos, closest)?;
        (d <= LEAVE * LEAVE).then_some((query.priority.0, query.priority.1, d, self.first))
    }
}

struct Branch {
    bounds: Bounds,
    children: Option<Box<[Branch; 2]>>,
}

impl Branch {
    fn build(rows: &mut [Candidate<'_>]) -> Self {
        let bounds = rows[1..]
            .iter()
            .fold(Bounds::one(rows[0]), |b, &r| b.union(Bounds::one(r)));
        let children = (rows.len() > LEAF).then(|| {
            let by_x = bounds.x.0.abs_diff(bounds.x.1) >= bounds.z.0.abs_diff(bounds.z.1);
            let half = rows.len() / 2;
            rows.select_nth_unstable_by_key(half, |r| {
                let p = r.peer.pos;
                (if by_x { p.x_mm } else { p.z_mm }, r.peer.char_id)
            });
            let (left, right) = rows.split_at_mut(half);
            Box::new([Self::build(left), Self::build(right)])
        });
        Self { bounds, children }
    }

    fn visit(&self, rows: &[Candidate<'_>], query: &mut Query<'_, '_>) {
        let Some([a, b]) = self.children.as_deref() else {
            query.scan(rows);
            return;
        };
        let (left, right) = rows.split_at(rows.len() / 2);
        let mut pair = [
            (a.bounds.lower(query), a, left),
            (b.bounds.lower(query), b, right),
        ];
        if pair[0].0 > pair[1].0 {
            pair.swap(0, 1);
        }
        for (lower, branch, part) in pair {
            if lower.is_some_and(|r| query.useful(r)) {
                branch.visit(part, query);
            }
        }
    }
}

struct Tree<'a> {
    rows: Vec<Candidate<'a>>,
    root: Branch,
}

impl<'a> Bucket<'a> {
    pub fn push(&mut self, row: Candidate<'a>) {
        self.tree.take();
        let bounds = Bounds::one(row);
        self.bounds = Some(self.bounds.map_or(bounds, |b| b.union(bounds)));
        self.rows.push(row);
    }

    pub fn lower(&self, query: &Query<'_, '_>) -> Option<Rank> {
        self.bounds?.lower(query)
    }

    pub fn visit(&self, query: &mut Query<'_, '_>) {
        if self.rows.len() <= LEAF * 2 {
            query.scan(&self.rows);
        } else {
            let tree = self.tree.get_or_init(|| {
                let mut rows = self.rows.clone();
                let root = Branch::build(&mut rows);
                Tree { rows, root }
            });
            tree.root.visit(&tree.rows, query);
        }
    }
}
