use super::*;

const PLAIN: GridHeader = GridHeader {
    width: 3,
    depth: 2,
    origin_x_mm: -14_000,
    origin_z_mm: 7,
    cell_size_mm: 500,
    has_regions: false,
};

fn packed(header: GridHeader, codes: &[u8], heights: &[i16]) -> Vec<u8> {
    let mut out = vec![0xAA; stream_bound(header)];
    let len = encode(header, codes, heights, &mut out).unwrap_or(0);
    out.truncate(len);
    out
}

fn unpacked(stream: &[u8]) -> Option<(GridHeader, Vec<u8>, Vec<i16>)> {
    let (header, payload) = open(stream)?;
    let mut codes = vec![0xFF; header.cells()];
    let mut heights = vec![-1; header.cells()];
    decode(header, payload, &mut codes, &mut heights)?;
    Some((header, codes, heights))
}

/// Recompute the checksum after an edit, to reach the checks behind it.
fn sealed(mut stream: Vec<u8>) -> Vec<u8> {
    let sum = checksum(&stream).to_le_bytes();
    stream[20..24].copy_from_slice(&sum);
    stream
}

#[test]
fn golden_stream_covers_every_height_token_and_fixes_the_byte_layout() {
    // Residuals: absolute 8000, +1, -1, +127, -128, then an absolute drop.
    let heights = [8000, 8001, 8000, 8127, 8000, -32_768];
    let stream = packed(PLAIN, &[1, 1, 1, 1, 0, 5], &heights);
    assert_eq!(
        stream[..20],
        [
            b'S', b'O', b'L', b'T', 1, 0, 3, 0, 2, 0, 0x50, 0xC9, 0xFF, 0xFF, 7, 0, 0, 0, 0xF4, 1
        ]
    );
    assert_eq!(stream[20..24], checksum(&stream).to_le_bytes());
    // Runs: four grass, one blocked, one wood.
    assert_eq!(stream[24..27], [(3 << 3) | 1, 0, 5]);
    // Tags 111, 01, 01, 10, 10, 111 with their values, LSB first. The bytes
    // come from the independent encoder in tooling/bake_terrain.py.
    assert_eq!(stream[27..], [7, 250, 72, 253, 19, 240, 0, 128]);
    assert_eq!(
        unpacked(&stream),
        Some((PLAIN, vec![1, 1, 1, 1, 0, 5], heights.to_vec()))
    );
}

#[test]
fn a_tilted_plane_needs_no_corrections() {
    // Every neighbour differs, so a wrong one cannot predict the same height.
    let tilt = [0, 1, 5, 2, 3, 7];
    let predicted = [0, 0, 1, 0, 3, 7];
    for (i, want) in predicted.into_iter().enumerate() {
        assert_eq!(plane(&tilt, i, 3), want, "cell {i}");
    }
}

#[test]
fn flat_runs_start_at_six_cells_and_split_after_256() {
    let row = |width| GridHeader {
        width,
        depth: 1,
        ..PLAIN
    };
    // Five zero residuals cost ten bits. Six cost one eleven-bit run.
    assert_eq!(packed(row(5), &[1; 5], &[0; 5])[25..], [0, 0]);
    assert_eq!(packed(row(6), &[1; 6], &[0; 6])[25..], [3 | (5 << 3), 0]);
    let long = packed(row(262), &[1; 262], &[0; 262]);
    // A 262-cell surface run needs two varint bytes, the heights 256 + 6.
    assert_eq!(long[24..], [169, 16, 251, 95, 1]);
    assert_eq!(
        unpacked(&long),
        Some((row(262), vec![1; 262], vec![0; 262]))
    );
    // The longest one-byte run: 32 cells of region 3 fill all seven bits.
    let frontier = GridHeader {
        has_regions: true,
        ..row(32)
    };
    let stream = packed(frontier, &[25; 32], &[0; 32]);
    assert_eq!(stream[24..], [249, 1, 127, 251, 0]);
}

#[test]
fn every_truncation_extension_and_bit_flip_is_rejected() {
    let header = GridHeader {
        has_regions: true,
        ..PLAIN
    };
    let codes = [1, 9, 17, 25, 4, 5];
    let stream = packed(header, &codes, &[0, 260, -300, 5, 5, 6]);
    assert_eq!(unpacked(&stream).map(|v| v.1), Some(codes.to_vec()));
    for end in 0..stream.len() {
        assert_eq!(unpacked(&stream[..end]), None);
        if end >= 24 {
            assert_eq!(unpacked(&sealed(stream[..end].to_vec())), None, "{end}");
        }
    }
    for tail in [0, 1] {
        let mut long = stream.clone();
        long.push(tail);
        assert_eq!(unpacked(&sealed(long)), None);
    }
    for bit in 0..stream.len() * 8 {
        let mut bad = stream.clone();
        bad[bit / 8] ^= 1 << (bit % 8);
        assert_eq!(unpacked(&bad), None, "bit {bit}");
    }
}

#[test]
fn header_limits_and_unknown_versions_flags_and_surfaces_fail_closed() {
    let stream = packed(PLAIN, &[1; 6], &[0; 6]);
    assert!(unpacked(&sealed(stream.clone())).is_some());
    let edit = |at: usize, bytes: &[u8]| {
        let mut bad = stream.clone();
        bad[at..at + bytes.len()].copy_from_slice(bytes);
        open(&sealed(bad)).is_none()
    };
    assert!(edit(0, b"T") && edit(4, &[2]) && edit(4, &[0]) && edit(5, &[2]));
    assert!(edit(6, &[0, 0]) && edit(8, &[0, 0]) && edit(18, &[0, 0]));
    assert!(edit(6, &1025_u16.to_le_bytes()) && edit(8, &1025_u16.to_le_bytes()));
    assert!(!edit(6, &1024_u16.to_le_bytes()) && !edit(8, &1024_u16.to_le_bytes()));
    for (surface, ok) in [(5, true), (6, false), (7, false)] {
        let mut row = stream.clone();
        row[24] = (5 << 3) | surface;
        assert_eq!(unpacked(&sealed(row)).is_some(), ok);
    }
    // A run may not pass the last cell, and a varint has at most four bytes.
    let payload = |bytes: &[u8]| {
        let (mut codes, mut heights) = ([0; 6], [0; 6]);
        decode(PLAIN, bytes, &mut codes, &mut heights)
    };
    assert_eq!(payload(&[(5 << 3) | 1, 43, 0]), Some(()));
    assert_eq!(payload(&[(6 << 3) | 1, 43, 0]), None);
    assert_eq!(payload(&[0xA9, 0x80, 0x80, 0, 43, 0]), Some(()));
    assert_eq!(payload(&[0xA9, 0x80, 0x80, 0x80, 0, 43, 0]), None);
    // A flat run of seven, nonzero padding, and a height beyond i16.
    assert_eq!(payload(&[41, 3 | (6 << 3), 0]), None);
    assert_eq!(payload(&[41, 43, 8]), None);
    assert_eq!(payload(&[41, 0xFF, 0xFF, 0x0B, 0, 0]), None);
    // Buffers must match the header on both sides.
    assert_eq!(decode(PLAIN, &[41, 43, 0], &mut [0; 5], &mut [0; 6]), None);
    assert_eq!(decode(PLAIN, &[41, 43, 0], &mut [0; 6], &mut [0; 5]), None);
    assert_eq!(decode(PLAIN, &[33, 0, 0], &mut [0; 5], &mut [0; 5]), None);
    assert_eq!(decode(PLAIN, &[41, 0, 0], &mut [0; 6], &mut [0; 5]), None);
    assert_eq!(encode(PLAIN, &[1; 5], &[0; 6], &mut [0; 99]), None);
    assert_eq!(encode(PLAIN, &[1; 6], &[0; 5], &mut [0; 99]), None);
    assert_eq!(encode(PLAIN, &[6; 6], &[0; 6], &mut [0; 99]), None);
    assert_eq!(encode(PLAIN, &[9; 6], &[0; 6], &mut [0; 99]), None);
    for len in [0, 23, 24, 26] {
        assert_eq!(encode(PLAIN, &[1; 6], &[0; 6], &mut vec![0; len]), None);
    }
    // Two run bytes and 19 bits per cell round up to five bytes.
    assert_eq!(stream_bound(PLAIN), 24 + 6 * 5 + 1);
    assert_eq!(encode(PLAIN, &[1; 6], &[0; 6], &mut [0; 27]), Some(27));
}

#[test]
fn worst_case_noise_at_the_largest_size_stays_inside_the_published_bound() {
    let header = GridHeader {
        width: MAX_SIDE,
        depth: MAX_SIDE,
        has_regions: true,
        ..PLAIN
    };
    assert_eq!(header.cells(), 1 << 20);
    let mut seed = 0x2026_u32;
    let mut noise = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        seed.to_le_bytes()
    };
    let mut codes = vec![0; header.cells()];
    let mut heights = vec![0; header.cells()];
    for (code, height) in codes.iter_mut().zip(&mut heights) {
        let [_, a, b, c] = noise();
        *code = (c % 6) | ((c >> 6) << 3);
        *height = i16::from_le_bytes([a, b]);
    }
    let stream = packed(header, &codes, &heights);
    assert!(!stream.is_empty() && stream.len() <= stream_bound(header));
    assert_eq!(unpacked(&stream), Some((header, codes, heights)));
}
