// Proofs for the shipped terrain stream, compiled only by Kani. Bytes, lengths,
// counts and heights are arbitrary bit patterns. The two token proofs compose
// into the whole-grid round trip, which the host tests run on every real map.
use super::*;

fn reader(bytes: &[u8]) -> Reader<'_> {
    Reader {
        bytes,
        buffer: 0,
        held: 0,
    }
}

fn writer(out: &mut [u8]) -> Writer<'_> {
    Writer {
        out,
        len: 0,
        buffer: 0,
        held: 0,
    }
}

/// Any byte string either fails to open or announces a grid of at most
/// 1024 * 1024 cells, which bounds the caller's allocation to 3 MiB.
#[kani::proof]
#[kani::unwind(28)]
fn any_header_is_rejected_or_bounds_the_allocation() {
    let bytes: [u8; 26] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= bytes.len());
    if let Some((grid, payload)) = open(&bytes[..len]) {
        assert!((1..=1024).contains(&grid.width) && (1..=1024).contains(&grid.depth));
        assert!(grid.cells() <= 1 << 20 && grid.cell_size_mm > 0);
        assert!(payload.len() + HEADER_BYTES == len);
    }
}

/// Truncated or arbitrary payloads return. They never panic, overflow or
/// read and write out of bounds, and an accepted grid has only valid cells.
#[kani::proof]
#[kani::unwind(7)]
fn any_payload_decodes_to_valid_cells_or_fails() {
    let bytes: [u8; 5] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= bytes.len());
    let grid = GridHeader {
        width: 2,
        depth: 2,
        origin_x_mm: 0,
        origin_z_mm: 0,
        cell_size_mm: 500,
        has_regions: kani::any(),
    };
    let (mut codes, mut heights) = ([0xFF; 4], [0; 4]);
    if decode(grid, &bytes[..len], &mut codes, &mut heights).is_some() {
        let i: usize = kani::any();
        kani::assume(i < 4);
        assert!(codes[i] & 7 <= 5 && codes[i] < if grid.has_regions { 32 } else { 8 });
    }
}

/// Every run of a legal grid survives, in at most four bytes.
#[kani::proof]
#[kani::unwind(6)]
fn any_run_round_trips() {
    let (extra, value, regions): (u32, u8, bool) = kani::any();
    let shift = if regions { 2 } else { SURFACE_BITS };
    kani::assume(extra < 1 << 20 && value < 1 << shift);
    let mut out = [0; 4];
    let mut output = writer(&mut out);
    assert!(output.run(extra, shift, value).is_some());
    let len = output.len;
    let mut input = reader(&out[..len]);
    assert!(input.run(shift) == Some((extra as usize + 1, value)));
    assert!(input.bytes.is_empty() && input.held == 0);
}

/// Every height and flat run survives on any prediction three legal neighbours
/// can make, from any bit position. No token is longer than 19 bits.
#[kani::proof]
#[kani::unwind(5)]
fn any_height_round_trips_from_any_bit_position() {
    let (h, west, north, corner): (i16, i16, i16, i16) = kani::any();
    let flat = i32::from(west) + i32::from(north) - i32::from(corner);
    let (lead, pad): (u32, u32) = kani::any();
    kani::assume(lead < 8 && pad < 1 << lead);
    let mut out = [0; 5];
    let mut output = writer(&mut out);
    assert!(output.bits(pad, lead).is_some());
    let run: Option<u8> = kani::any();
    let token = match run {
        Some(extra) => output.flat(extra),
        None => output.height(h, flat),
    };
    assert!(token.is_some());
    assert!(output.len as u32 * 8 + output.held <= lead + 19);
    assert!(output.bits(0, 7).is_some());
    let mut input = reader(&out);
    assert!(input.bits(lead) == Some(pad));
    let expected = run.map_or((h.into(), 0), |extra| (flat, extra));
    assert!(input.height(flat) == Some(expected));
}
