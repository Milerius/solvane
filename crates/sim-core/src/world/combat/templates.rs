//! Canonical glyphs compiled into row bits. Rotation never changes tie order.
use super::{Cell, distance};
use kernel::BoardId;

const GLYPHS: [[&[u8; 13]; 13]; 7] = [
    [
        b"...______....",
        b".__________..",
        b"____________.",
        b"_B__#______R_",
        b"__B__#____R__",
        b"_______#____.",
        b"_BB___~_~R_R_",
        b"______~_~____",
        b"._B_____#_R__",
        b"_B_#_______R_",
        b".___~~______.",
        b".._________..",
        b"....______...",
    ],
    [
        b".._______....",
        b".____~~~___..",
        b".____~~#____.",
        b"__B___~___R_.",
        b"_B_#____#__R_",
        b"_B____~______",
        b"__B___~__R___",
        b"______~____R_",
        b"_B__#____#_R_",
        b"__B___~___R_.",
        b".____#~~_____",
        b"..___~~~____.",
        b"....._____...",
    ],
    [
        b"..._______...",
        b".___________.",
        b"._____~_____.",
        b"_B__#___#____",
        b"_B____~___R__",
        b"._B_#___#__R.",
        b"._B______R__.",
        b"__B_#___#__R.",
        b"______~___R__",
        b"_B_~#__#___R_",
        b".____~~_____.",
        b"..________...",
        b"...______....",
    ],
    [
        b".._________..",
        b".___________.",
        b"_B__#___#___.",
        b"__________R__",
        b"__B~_______R_",
        b"___~_#_#___R_",
        b"_BB______R___",
        b".____#_#_~___",
        b"__B______~_R_",
        b"______~___R__",
        b"_B_#____#____",
        b".__________..",
        b".._______....",
    ],
    [
        b"....____.....",
        b"..________...",
        b"___~~_______.",
        b"_B_#~~_~~__R.",
        b"__B__~#___R__",
        b".__~____#____",
        b"__B~__~~~R___",
        b"_B______~_R_.",
        b"_B_#_~__~__R_",
        b"._B__~_#___R_",
        b".____~__~~__.",
        b".._________..",
        b"...._____....",
    ],
    [
        b"....______...",
        b".___________.",
        b"___#_#______.",
        b"__B____#__R__",
        b"_B__~__#_#_R_",
        b"_B__~_~______",
        b"._B_#____R__.",
        b"______~~_~_R_",
        b"__B__#____R__",
        b"_B___#__#__R_",
        b".__~_____#__.",
        b"._________...",
        b"..______.....",
    ],
    [
        b"...._____....",
        b".___________.",
        b".____~_~____.",
        b"_B__#___#__R_",
        b"__B_______R__",
        b"._____#__~__.",
        b"_BB______R_R_",
        b".__~__#_____.",
        b"__B_______R__",
        b"_B__#___#__R_",
        b".___________.",
        b".__~____~__..",
        b"...______....",
    ],
];

/// Terrain at a tactical cell, independent of living occupants.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CellKind {
    /// Movement and targeting allowed.
    Walkable,
    /// Outside the playable shape.
    Void,
    /// Solid cover.
    Pillar,
    /// Transparent displacement hazard.
    Pit,
}

/// Shaped battlefield. Masks use bit x in row z.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    /// Authored template.
    pub board_id: BoardId,
    /// Clockwise quarter turns.
    pub rotation: u8,
    /// Traversable ground.
    pub floor: [u16; 13],
    /// Opaque obstacles.
    pub pillars: [u16; 13],
    /// Transparent chasms.
    pub pits: [u16; 13],
    /// Hero deployment in assignment order.
    pub blue: [Cell; 6],
    /// Enemy deployment in assignment order.
    pub red: [Cell; 6],
}

pub(super) fn rotate(mut p: Cell, r: u8) -> Cell {
    for _ in 0..r % 4 {
        p = Cell::new(12 - p.y, p.x);
    }
    p
}

impl Layout {
    /// Materialize a canonical template with six deployment pads on each side.
    pub fn new(id: BoardId, r: u8) -> Option<Self> {
        let glyphs = GLYPHS.get(usize::from(id.0.checked_sub(1)?))?;
        let mut b = Self {
            board_id: id,
            rotation: r % 4,
            floor: [0; 13],
            pillars: [0; 13],
            pits: [0; 13],
            blue: [Cell::new(0, 0); 6],
            red: [Cell::new(0, 0); 6],
        };
        let (mut blue, mut red) = (0, 0);
        for (p, g) in super::arena::cells().zip(glyphs.iter().flat_map(|row| row.iter())) {
            let q = rotate(p, r);
            let z = usize::try_from(q.y).ok()?;
            let bit = 1 << q.x;
            match g {
                b'#' => b.pillars[z] |= bit,
                b'~' => b.pits[z] |= bit,
                b'.' => continue,
                b'B' => {
                    *b.blue.get_mut(blue)? = p;
                    blue += 1;
                }
                b'R' => {
                    *b.red.get_mut(red)? = p;
                    red += 1;
                }
                b'_' => {}
                _ => return None,
            }
            if matches!(g, b'B' | b'R' | b'_') {
                b.floor[z] |= bit;
            }
        }
        if (blue, red) != (6, 6) {
            return None;
        }
        b.blue
            .sort_unstable_by_key(|&p| (distance(p, Cell::new(2, 6)), p.y, p.x));
        let first = b.red.iter().position(|&p| p == Cell::new(9, 6))?;
        b.red.swap(0, first);
        for i in 1..6 {
            let k = (i..6).min_by_key(|&j| {
                let p = b.red[j];
                (
                    std::cmp::Reverse(b.red[..i].iter().map(|&q| distance(p, q)).min()),
                    p.y,
                    p.x,
                )
            })?;
            b.red.swap(i, k);
        }
        b.blue = b.blue.map(|p| rotate(p, r));
        b.red = b.red.map(|p| rotate(p, r));
        Some(b)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn chamber(mut self, room: u8) -> Self {
        // Exported 9x9 is centered in the instance. Its LoS sockets are
        // fixed in world coordinates even when the arena rotates.
        for &(x, z) in match room {
            1 => &[(4, 5), (8, 5)][..],
            2 => &[(6, 6)][..],
            3 => &[(4, 6), (8, 6)][..],
            _ => &[],
        } {
            self.floor[z] &= !(1 << x);
            self.pillars[z] |= 1 << x;
        }
        self
    }
}
