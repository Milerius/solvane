//! Signed metre cells shared by exploration, combat and the two Y-up dungeon
//! exports. Only the pick window and combat mask have a local 13-cell stride.
use super::{Cell, CellKind, Layout, WorldPos};

/// The victory exit is entered from the south. The north door mesh straddles
/// the far edge of this cell.
pub const EXIT: Cell = Cell::new(0, -48);
/// Stand in front of the coffer to reveal a paid receipt.
pub const CHEST: Cell = Cell::new(-4, -46);

/// One-based chamber. Both five-step galleries belong to their lower room
/// until the actor reaches the next courtyard.
pub fn room(p: Cell) -> u8 {
    match p.y {
        ..=-32 => 3,
        -31..=-12 => 2,
        _ => 1,
    }
}

/// Centre row in the exported spine.
pub fn center(room: u8) -> i16 {
    match room {
        1 => 0,
        2 => -19,
        _ => -40,
    }
}

/// The checkpoint spans all three lanes on the far landing.
pub fn landing(room: u8) -> Cell {
    match room {
        1 => Cell::new(0, -12),
        2 => Cell::new(0, -32),
        _ => EXIT,
    }
}

pub use sim_math::dungeon_height_mm as height_mm;

/// World position of a signed (X,Z) cell, independent of the current viewer.
pub fn point(p: Cell) -> WorldPos {
    WorldPos {
        x_mm: i32::from(p.x) * 1000,
        y_mm: height_mm(p.y),
        z_mm: i32::from(p.y) * 1000,
    }
}

/// Map an arena tile into the physical chamber. Combat origins retain the
/// base altitude even if the first row is on the raised dais.
pub fn tile(room: u8, p: Cell) -> Cell {
    Cell::new(p.x - 6, center(room) + p.y - 6)
}

/// Northwest corner of the 13 by 13 combat bubble.
pub fn origin(room: u8) -> WorldPos {
    WorldPos {
        y_mm: height_mm(center(room)),
        ..point(tile(room, Cell::new(0, 0)))
    }
}

/// Only a stage clear unlocks the three lanes of its gallery or the exit.
pub fn permits(p: Cell, cleared: u8) -> bool {
    cleared <= 3 && cleared >= sim_math::dungeon_clears(p.x, p.y)
}

/// Solid cover and chamfers match the generator, including the obelisk,
/// asymmetric gallery, four bell sockets, central plinth and coffer recess.
pub fn kind(p: Cell, belfry: bool) -> CellKind {
    use CellKind::{Pillar, Void, Walkable};
    if !(-7..=7).contains(&p.x) || !(-48..=6).contains(&p.y) {
        return Void;
    }
    let stage = room(p);
    let z = p.y - center(stage);
    let (half_width, half_depth) = match stage {
        1 => (6, 6),
        2 => (6, 7),
        _ => (7, 8),
    };
    let x = p.x;
    if z < -half_depth {
        return if x.abs() <= 1 { Walkable } else { Void };
    }
    // A smaller south-east chamfer leaves space for the entry pennant.
    let cut = if x > 0 && z > 0 { 2 } else { 3 };
    if x.abs() > half_width || half_width - x.abs() + half_depth - z.abs() < cut {
        return Void;
    }
    let cover = match stage {
        1 => (x, z) == (-4, 4) || (x.abs() == 2 && z == if belfry { -1 } else { 1 }),
        2 => matches!(
            (if belfry { x } else { -x }, z),
            (0, 0) | (-3, -2) | (3, 2) | (-4, 3)
        ),
        _ => matches!(
            (x, z),
            (-1..=0, -1..=0) | (-2 | 2, 0) | (0, -5 | 5) | (-4, -7)
        ),
    };
    if cover { Pillar } else { Walkable }
}

/// A blocked point is never accepted even if a stale client reports an open gate.
pub fn walkable(p: Cell, belfry: bool, cleared: u8) -> bool {
    permits(p, cleared) && kind(p, belfry) == CellKind::Walkable
}

/// Pack reach and chest interaction share the same one-cell neighbourhood.
pub fn near(a: Cell, b: Cell) -> bool {
    a.x.abs_diff(b.x) <= 1 && a.y.abs_diff(b.y) <= 1
}

/// Authored fights are a window on the exact same stone and cover as the walk.
pub fn board(stage: u8, belfry: bool) -> Layout {
    let mut layout = Layout {
        board_id: kernel::BoardId(if belfry { 14 } else { 15 }),
        rotation: 0,
        blue: [(2, 6), (2, 8), (2, 4), (1, 5), (1, 7), (3, 9)].map(|(x, z)| Cell::new(x, z)),
        red: [(9, 6), (10, 3), (10, 9), (11, 5), (11, 7), (9, 4)].map(|(x, z)| Cell::new(x, z)),
        floor: [0; 13],
        pillars: [0; 13],
        pits: [0; 13],
    };
    // Offset deployments away from the buttresses in the two galleries.
    if stage == 2 {
        layout.blue[1] = Cell::new(2, 7);
        layout.blue[5] = Cell::new(3, 10);
        layout.red[2] = Cell::new(10, 10);
        layout.red[5] = Cell::new(9, 3);
    }
    for p in super::arena::cells() {
        let row = usize::try_from(p.y).unwrap_or_default();
        match kind(tile(stage, p), belfry) {
            CellKind::Walkable => layout.floor[row] |= 1 << p.x,
            CellKind::Pillar => layout.pillars[row] |= 1 << p.x,
            _ => {}
        }
    }
    layout
}
