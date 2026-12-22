//! Exact bit geometry of the generated 13 by 13 battlefield. Row `y` keeps
//! cell `x` in bit `x`. The generator and its acceptance rule use only these
//! steps, so each fairness argument is proved on the code that runs.

/// One bit row for each board row.
pub type BoardRows = [u16; 13];

const FULL: u16 = super::arena_row_mask();
const GOLDEN: u64 = 0x9E37_79B9_7F4A_7C15;

/// One avalanche step of the fight seed.
pub const fn mix_seed(z: u64) -> u64 {
    let z = z.wrapping_add(GOLDEN);
    let z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    let z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Unbiased enough draw below `n`: the high word of a widening product.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the product shifted by its low word is below n"
)]
pub const fn draw_below(state: u64, n: u32) -> u32 {
    ((mix_seed(state) as u128 * n as u128) >> 64) as u32
}

/// Half turn of one row. The caller also swaps row `y` with `12 - y`.
pub const fn mirror_row(row: u16) -> u16 {
    (row & FULL).reverse_bits() >> 3
}

/// Half turn of a whole mask.
pub fn half_turn_rows(rows: &BoardRows) -> BoardRows {
    std::array::from_fn(|y| mirror_row(rows[12 - y]))
}

/// Half turn of one cell.
pub const fn half_turn_cell(x: i16, y: i16) -> (i16, i16) {
    (12 - x, 12 - y)
}

/// One step of a four-way flood, limited to the floor.
pub const fn flood_row(above: u16, here: u16, below: u16, floor: u16) -> u16 {
    (here | (here << 1) | (here >> 1) | above | below) & floor & FULL
}

/// Grow a reached set by one cardinal step on the whole floor.
pub fn flood_step(floor: &BoardRows, reached: &BoardRows) -> BoardRows {
    std::array::from_fn(|y| {
        let above = if y > 0 { reached[y - 1] } else { 0 };
        let below = if y < 12 { reached[y + 1] } else { 0 };
        flood_row(above, reached[y], below, floor[y])
    })
}

/// Clear a cell and its half turn, so a symmetric mask stays symmetric.
/// A cell outside the board leaves the mask unchanged.
pub fn cut_pair(rows: &mut BoardRows, x: u8, y: u8) {
    if let Some((row, bit)) = super::arena_cell(x, y) {
        rows[usize::from(row)] &= !bit;
        rows[usize::from(12 - row)] &= !mirror_row(bit);
    }
}

/// True if every blue pad keeps `least` steps to every half-turned red pad.
pub fn teams_separated(blue: &[(i16, i16); 6], least: u32) -> bool {
    blue.iter().all(|a| {
        blue.iter().all(|b| {
            let red = half_turn_cell(b.0, b.1);
            super::manhattan_distance(a.0, a.1, red.0, red.1) >= least
        })
    })
}
