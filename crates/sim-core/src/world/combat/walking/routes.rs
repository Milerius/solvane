//! Authoritative flood over the whole 15 by 55 grid, with deterministic
//! cardinal ties. The exit is only traversable as a final northbound step.
use super::{Cell, CharId, RoomView, WorldPos, spine};
use crate::world::combat::{STEPS, offset};
use std::collections::VecDeque;

pub(super) fn window(actor: Cell, bell: bool, cleared: u8) -> (WorldPos, [u16; 13]) {
    let corner = Cell::new(actor.x.clamp(-1, 1) - 6, actor.y.clamp(-42, 0) - 6);
    let mut origin = spine::point(corner);
    origin.y_mm = spine::height_mm(actor.y);
    let mut rows = [0; 13];
    for (dz, row) in (0..13).zip(&mut rows) {
        for dx in 0..13 {
            if spine::walkable(offset(corner, (dx, dz)), bell, cleared) {
                *row |= 1 << dx;
            }
        }
    }
    (origin, rows)
}

fn index(p: Cell) -> usize {
    usize::from(((p.y + 48) * 15 + p.x + 7).unsigned_abs())
}

fn coordinate(mm: i32) -> Result<i16, &'static str> {
    i16::try_from((i64::from(mm) + 500).div_euclid(1000)).map_err(|_| "invalid_cell")
}

impl RoomView {
    /// Resolve a click using the same gate predicates as each authoritative step.
    pub fn path(&self, id: CharId, x: i32, z: i32) -> Result<Vec<Cell>, &'static str> {
        let start = self
            .players
            .iter()
            .find(|p| p.0 == id)
            .ok_or("combat_unavailable")?
            .1;
        let end = Cell::new(coordinate(x)?, coordinate(z)?);
        if !spine::permits(end, self.unlocked) {
            return Err("door_locked");
        }
        let open = |p| spine::walkable(p, self.belfry(), self.unlocked);
        if !open(start) || !open(end) {
            return Err("invalid_cell");
        }
        let mut previous = [None; 15 * 55];
        previous[index(start)] = Some(start);
        let mut queue = VecDeque::from([start]);
        while let Some(p) = queue.pop_front() {
            if p == end {
                let mut path = vec![];
                let mut step = p;
                while step != start {
                    path.push(step);
                    step = previous[index(step)].ok_or("invalid_cell")?;
                }
                path.reverse();
                return Ok(path);
            }
            for d in STEPS {
                let q = offset(p, d);
                if q == spine::EXIT && (q != end || d != (0, -1)) {
                    continue;
                }
                if open(q) && previous[index(q)].is_none() {
                    previous[index(q)] = Some(p);
                    queue.push_back(q);
                }
            }
        }
        Err("invalid_cell")
    }
}
