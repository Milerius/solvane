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
        self.pillars.contains(&cell)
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
        let dx = i64::from(to.x.abs_diff(from.x));
        let dy = i64::from(to.y.abs_diff(from.y));
        let sx = if to.x > from.x { 1 } else { -1 };
        let sy = if to.y > from.y { 1 } else { -1 };
        let (mut a, mut b) = (dy, dx);
        let mut p = from;
        while p != to {
            let (east, south) = (a <= b, b <= a);
            if east
                && south
                && blocked(CellCoord::new(p.x + sx, p.y))
                && blocked(CellCoord::new(p.x, p.y + sy))
            {
                return false;
            }
            if east {
                p.x += sx;
                a += 2 * dy;
            }
            if south {
                p.y += sy;
                b += 2 * dx;
            }
            if p != to && blocked(p) {
                return false;
            }
        }
        true
    }
}
