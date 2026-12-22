//! Bounded proofs for the procedural battlefield, compiled only by Kani.
use super::*;

type Pad = (i16, i16);

fn rows() -> BoardRows {
    let r: BoardRows = kani::any();
    kani::assume((0..13).all(|y| r[y] <= arena_row_mask()));
    r
}

fn cell() -> Pad {
    let p: Pad = kani::any();
    kani::assume((0..13).contains(&p.0) && (0..13).contains(&p.1));
    p
}

fn within(a: &BoardRows, b: &BoardRows) -> bool {
    (0..13).all(|y| a[y] & !b[y] == 0)
}

#[kani::proof]
fn board_half_turn_row_is_exact() {
    let r: u16 = kani::any();
    let x: u8 = kani::any();
    kani::assume(x < 13);
    let m = mirror_row(r);
    assert!(m <= arena_row_mask() && mirror_row(m) == r & arena_row_mask());
    assert!((m >> x) & 1 == (r >> (12 - x)) & 1);
    assert!(m.count_ones() == (r & arena_row_mask()).count_ones());
}

#[kani::proof]
fn board_half_turn_preserves_partition() {
    let (f, p, h): (u16, u16, u16) = kani::any();
    kani::assume((f & p) | (f & h) | (p & h) == 0);
    let (f, p, h) = (mirror_row(f), mirror_row(p), mirror_row(h));
    assert!((f & p) | (f & h) | (p & h) == 0);
}

#[kani::proof]
fn board_half_turn_preserves_distance() {
    let (a, b) = (cell(), cell());
    let (s, t) = (half_turn_cell(a.0, a.1), half_turn_cell(b.0, b.1));
    assert!((0..13).contains(&s.0) && (0..13).contains(&s.1));
    assert!(half_turn_cell(s.0, s.1) == a);
    assert!(manhattan_distance(a.0, a.1, b.0, b.1) == manhattan_distance(s.0, s.1, t.0, t.1));
}

#[kani::proof]
fn board_flood_row_is_bounded_and_adjacent() {
    let (a, h, b, f): (u16, u16, u16, u16) = kani::any();
    let n = flood_row(a, h, b, f);
    assert!(n & !(f & arena_row_mask()) == 0);
    assert!(h & f & arena_row_mask() & !n == 0);
    assert!(n & !(h | (h << 1) | (h >> 1) | a | b) == 0);
}

/// The accepted minimum separation holds for all 36 opposing pairs and implies
/// that no blue pad is a red pad. Red repeats only where blue repeats.
#[kani::proof]
#[kani::unwind(8)]
fn board_separated_teams_are_disjoint() {
    let blue: [Pad; 6] = [cell(), cell(), cell(), cell(), cell(), cell()];
    kani::assume(teams_separated(&blue, 7));
    let (i, j): (usize, usize) = kani::any();
    kani::assume(i < 6 && j < 6);
    let red = |k: usize| half_turn_cell(blue[k].0, blue[k].1);
    assert!(manhattan_distance(blue[i].0, blue[i].1, red(j).0, red(j).1) >= 7);
    assert!(blue[i] != red(j));
    assert!((blue[i] == blue[j]) == (red(i) == red(j)));
}

/// A flood step never leaves a set that is closed on the floor. By induction
/// the flood stays in one component, so reaching every cell proves connection.
#[kani::proof]
#[kani::unwind(14)]
fn board_flood_never_leaves_a_component() {
    let (floor, part, seen) = (rows(), rows(), rows());
    kani::assume(within(&part, &floor) && within(&seen, &part));
    kani::assume((0..13).all(|y| {
        let up = if y > 0 { part[y - 1] } else { 0 };
        let down = if y < 12 { part[y + 1] } else { 0 };
        let near = (part[y] << 1) | (part[y] >> 1) | up | down;
        near & floor[y] & !part[y] == 0
    }));
    assert!(within(&flood_step(&floor, &seen), &part));
}

/// Fairness: on a turned floor, a step from the turned set is the turned step.
/// By induction both teams have equal path lengths to matching cells.
#[kani::proof]
#[kani::unwind(28)]
fn board_flood_commutes_with_half_turn() {
    let (floor, seen) = (rows(), rows());
    assert!(
        flood_step(&half_turn_rows(&floor), &half_turn_rows(&seen))
            == half_turn_rows(&flood_step(&floor, &seen))
    );
}

/// Removing a floor cell and its turn keeps the floor symmetric.
#[kani::proof]
#[kani::unwind(28)]
fn board_paired_cut_preserves_symmetry() {
    let mut floor = rows();
    kani::assume(half_turn_rows(&floor) == floor);
    let (x, y): (u8, u8) = kani::any();
    cut_pair(&mut floor, x, y);
    assert!(half_turn_rows(&floor) == floor);
}

#[kani::proof]
fn board_draw_stays_below_its_bound() {
    let (state, n): (u64, u32) = kani::any();
    kani::assume(n > 0 && n <= 169);
    assert!(draw_below(state, n) < n);
}

/// Negative control: a single cut must be refuted.
#[kani::proof]
#[kani::unwind(28)]
#[kani::should_panic]
fn control_single_cut_breaks_symmetry() {
    let mut floor = rows();
    kani::assume(half_turn_rows(&floor) == floor);
    let (x, y) = cell();
    floor[y.unsigned_abs() as usize] &= !(1 << x);
    assert!(half_turn_rows(&floor) == floor);
}

/// Negative control: distance zero is not separation.
#[kani::proof]
#[kani::should_panic]
fn control_unseparated_pads_can_collide() {
    let (a, b) = (cell(), cell());
    assert!(a != half_turn_cell(b.0, b.1));
}
