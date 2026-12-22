//! A cell is removed from the open mask as soon as it enters the FIFO.
//! No cell can be queued twice, even if a path loops around a pillar.
use super::{Arena, BattlePreview, BattleUnitSnapshot, Cell, STEPS, TileMark, index, offset};

const TILES: usize = 13 * 13;

fn in_grid(p: Cell) -> bool {
    (0..13).contains(&p.x) && (0..13).contains(&p.y)
}

pub(in crate::world::combat) struct Steps {
    cells: [Cell; TILES],
    start: usize,
}

impl std::ops::Deref for Steps {
    type Target = [Cell];
    fn deref(&self) -> &[Cell] {
        &self.cells[self.start..]
    }
}

pub(super) struct Floor(pub [u16; 13]);

impl Floor {
    pub fn contains(&self, p: Cell) -> bool {
        in_grid(p) && self.0[index(p) / 13] & (1 << p.x) != 0
    }

    fn remove(&mut self, p: Cell) {
        if in_grid(p) {
            self.0[index(p) / 13] &= !(1 << p.x);
        }
    }

    pub fn exclude(mut self, units: &[BattleUnitSnapshot]) -> Self {
        for unit in units.iter().filter(|u| u.hp > 0) {
            self.remove(unit.pos);
        }
        self
    }

    pub fn search(
        mut self,
        map: &mut BattlePreview,
        start: Cell,
        limit: u8,
        goal: impl Fn(Cell) -> bool,
    ) -> Option<Cell> {
        // The extra slot also permits a start just outside the active floor.
        let mut queue = [(start, 0_u8); TILES + 1];
        let (mut front, mut back) = (0, 1);
        self.remove(start);
        while front < back {
            let (cur, depth) = queue[front];
            front += 1;
            if goal(cur) {
                return Some(cur);
            }
            if depth == limit {
                continue;
            }
            for step in STEPS {
                let next = offset(cur, step);
                if self.contains(next) {
                    self.remove(next);
                    let i = index(next);
                    map.marks[i] = TileMark::MoveReachable;
                    map.parents[i] = Some(cur);
                    map.depth[i] = depth + 1;
                    queue[back] = (next, depth + 1);
                    back += 1;
                }
            }
        }
        None
    }

    pub fn route(self, start: Cell, goal: impl Fn(Cell) -> bool) -> Option<Steps> {
        let mut map = BattlePreview::empty();
        let end = self.search(&mut map, start, u8::MAX, goal)?;
        Some(map.trace(end))
    }
}

impl Arena {
    pub(super) fn floor(&self) -> Floor {
        let mut floor = Floor(self.mask);
        for &pillar in &self.board.pillars {
            floor.remove(pillar);
        }
        floor
    }

    pub(in crate::world::combat) fn route(
        &self,
        start: Cell,
        units: &[BattleUnitSnapshot],
        goal: impl Fn(Cell) -> bool,
    ) -> Option<Steps> {
        self.floor().exclude(units).route(start, goal)
    }

    #[cfg(test)]
    pub(in crate::world::combat) fn path(
        &self,
        start: Cell,
        occupied: &[Cell],
        goal: impl Fn(Cell) -> bool,
    ) -> Option<Vec<Cell>> {
        let mut floor = self.floor();
        for &p in occupied {
            floor.remove(p);
        }
        Some(floor.route(start, goal)?.to_vec())
    }
}

impl BattlePreview {
    #[cfg(not(target_arch = "wasm32"))]
    pub(in crate::world::combat) fn steps(&self, p: Cell) -> u8 {
        if in_grid(p) { self.depth[index(p)] } else { 0 }
    }

    pub(in crate::world::combat) fn trace(&self, mut p: Cell) -> Steps {
        let mut path = Steps {
            cells: [p; TILES],
            start: TILES,
        };
        while self.mark(p) == TileMark::MoveReachable {
            path.start -= 1;
            path.cells[path.start] = p;
            let Some(prev) = self.predecessor(p) else {
                break;
            };
            p = prev;
        }
        path
    }
}
