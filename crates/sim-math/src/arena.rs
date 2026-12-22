//! Scalar projections of the 13 by 13 tactical board.

/// All and only legal columns of a row in the wire mask.
pub const fn arena_row_mask() -> u16 {
    (1 << 13) - 1
}

/// Resolve conflicting bits with `Arena::kind` precedence. Return floor, pillar, pit.
pub const fn arena_row(floor: u16, pillar: u16, pit: u16) -> [u16; 3] {
    let mask = arena_row_mask();
    [
        floor & !pillar & mask,
        pillar & mask,
        pit & !(pillar | floor) & mask,
    ]
}

/// Valid row and column bit, with no shift for an out-of-board input.
pub const fn arena_cell(x: u8, y: u8) -> Option<(u8, u16)> {
    if x < 13 && y < 13 {
        Some((y, 1 << x))
    } else {
        None
    }
}

/// Next axes crossed by a `line_blocker` ray. Inputs are absolute spans and
/// completed steps. At a corner both side neighbours must also be in bounds.
pub const fn ray_step(dx: u8, dy: u8, x: u8, y: u8) -> Option<(u8, u8)> {
    if dx >= 13 || dy >= 13 || x > dx || y > dy || (x == dx && y == dy) {
        return None;
    }
    let a = (2 * x as u16 + 1) * dy as u16;
    let b = (2 * y as u16 + 1) * dx as u16;
    Some((x + (a <= b) as u8, y + (b <= a) as u8))
}
