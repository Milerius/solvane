//! Shared grid geometry and line of sight.

use super::{CellCoord, Deserialize, Resource, Serialize};

/// Tactical grid dimensions and static obstacle pillars.
#[derive(Debug, Clone, Resource, Serialize, Deserialize, PartialEq, Eq)]
pub struct TacticalBoard {
    /// Grid width in cells.
    pub width: i16,
    /// Grid height in cells.
    pub height: i16,
    /// Obstacle coordinates blocking movement and Line of Sight.
    pub pillars: Vec<CellCoord>,
}

impl TacticalBoard {
    /// Default 7x7 starter sparring arena with three cover pillars.
    pub fn starter_arena() -> Self {
        Self {
            width: 7,
            height: 7,
            pillars: vec![
                CellCoord::new(3, 2),
                CellCoord::new(2, 4),
                CellCoord::new(4, 4),
            ],
        }
    }

    /// Returns `true` if `cell` lies within board bounds.
    pub fn in_bounds(&self, cell: CellCoord) -> bool {
        cell.x >= 0 && cell.y >= 0 && cell.x < self.width && cell.y < self.height
    }

    /// Returns `true` if `cell` contains a blocking pillar.
    pub fn is_pillar(&self, cell: CellCoord) -> bool {
        match self.pillars.as_slice() {
            [a, b, c] => *a == cell || *b == cell || *c == cell,
            other => other.contains(&cell),
        }
    }

    /// Symmetric integer Line-of-Sight check between `from` and `to`.
    pub fn has_line_of_sight(&self, from: CellCoord, to: CellCoord) -> bool {
        self.clear_line(from, to, |_| false)
    }

    pub(crate) fn clear_line(
        &self,
        from: CellCoord,
        to: CellCoord,
        occupied: impl Fn(CellCoord) -> bool,
    ) -> bool {
        let blocked = |p| self.is_pillar(p) || occupied(p);
        let dx = i32::from(to.x.abs_diff(from.x));
        let dy = i32::from(to.y.abs_diff(from.y));
        let sx = if to.x > from.x { 1 } else { -1 };
        let sy = if to.y > from.y { 1 } else { -1 };
        // Only the difference between the next two boundary crossings matters.
        // Each step keeps it between -2*dx and 2*dy, even at i16 extremes.
        let mut error = dy - dx;
        let mut p = from;
        while p != to {
            let (east, south) = (error <= 0, error >= 0);
            if east
                && south
                && blocked(CellCoord::new(p.x + sx, p.y))
                && blocked(CellCoord::new(p.x, p.y + sy))
            {
                return false;
            }
            if east {
                p.x += sx;
                error += 2 * dy;
            }
            if south {
                p.y += sy;
                error -= 2 * dx;
            }
            if p != to && blocked(p) {
                return false;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Compare the incremental error against the exact crossing times computed
    // independently at each step. Both flank cells block a corner crossing.
    fn reference(board: &TacticalBoard, from: CellCoord, to: CellCoord) -> bool {
        let dx = i64::from(to.x.abs_diff(from.x));
        let dy = i64::from(to.y.abs_diff(from.y));
        let mut p = from;
        while p != to {
            let tx = dy * (2 * i64::from(p.x.abs_diff(from.x)) + 1);
            let ty = dx * (2 * i64::from(p.y.abs_diff(from.y)) + 1);
            let x = if tx <= ty {
                p.x + if to.x > p.x { 1 } else { -1 }
            } else {
                p.x
            };
            let y = if ty <= tx {
                p.y + if to.y > p.y { 1 } else { -1 }
            } else {
                p.y
            };
            if tx == ty
                && board.pillars.contains(&CellCoord::new(x, p.y))
                && board.pillars.contains(&CellCoord::new(p.x, y))
            {
                return false;
            }
            if tx <= ty {
                p.x = x;
            }
            if ty <= tx {
                p.y = y;
            }
            if p != to && board.pillars.contains(&p) {
                return false;
            }
        }
        true
    }

    #[test]
    fn line_crossings_match_wide_reference_in_every_direction() {
        let board = TacticalBoard::starter_arena();
        let cells = || (0..13).flat_map(|x| (0..13).map(move |y| CellCoord::new(x, y)));
        for a in cells() {
            for b in cells() {
                let actual = board.has_line_of_sight(a, b);
                assert_eq!(actual, reference(&board, a, b), "{a:?} -> {b:?}");
            }
        }
        for y in [i16::MIN, 0, i16::MAX] {
            let start = CellCoord::new(i16::MIN, y);
            let end = CellCoord::new(i16::MAX, i16::MAX);
            assert_eq!(
                board.has_line_of_sight(start, end),
                reference(&board, start, end)
            );
        }
    }
}
