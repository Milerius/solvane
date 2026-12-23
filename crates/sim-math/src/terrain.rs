//! Lossless `SOLT` grid stream over caller-owned slices. Nothing here allocates.
//!
//! The 24-byte little-endian header holds the magic, version, flags, size,
//! origin, cell size and an FNV-1a checksum of everything else. The payload is
//! a run-length layer of surfaces, an optional one of regions, then heights as
//! bit-packed residuals against the plane through three decoded neighbours.

/// Most columns or rows of one streamed grid.
pub const MAX_SIDE: u16 = 1024;
/// Bytes before the first surface run.
pub const HEADER_BYTES: usize = 24;
const MAGIC: u32 = u32::from_le_bytes(*b"SOLT");
const VERSION: u8 = 1;
/// Bits of the surface in one packed cell. The region sits above it.
const SURFACE_BITS: u32 = 3;
const LAST_SURFACE: u8 = 5;

/// Placement of one grid in world millimeters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GridHeader {
    /// Columns, west to east.
    pub width: u16,
    /// Rows, north to south.
    pub depth: u16,
    /// West edge.
    pub origin_x_mm: i32,
    /// North edge.
    pub origin_z_mm: i32,
    /// Distance between cell centers.
    pub cell_size_mm: u16,
    /// Whether every cell names one of four regions.
    pub has_regions: bool,
}

impl GridHeader {
    /// Cells in row-major order, at most 1024 * 1024 after [`open`].
    pub const fn cells(self) -> usize {
        self.width as usize * self.depth as usize
    }
}

/// Buffer size that holds any grid with this header.
pub const fn stream_bound(header: GridHeader) -> usize {
    // One run byte per layer, 19 bits per height and the final partial byte.
    HEADER_BYTES + header.cells() * 5 + 1
}

/// FNV-1a over the stream without its own checksum field.
pub fn checksum(stream: &[u8]) -> u32 {
    let field = HEADER_BYTES - 4..HEADER_BYTES;
    let mut hash = 2_166_136_261_u32;
    for (i, &byte) in stream.iter().enumerate() {
        if !field.contains(&i) {
            hash = (hash ^ u32::from(byte)).wrapping_mul(16_777_619);
        }
    }
    hash
}

/// Validate a stream header and return the payload behind it.
pub fn open(stream: &[u8]) -> Option<(GridHeader, &[u8])> {
    let (head, payload) = stream.split_first_chunk::<HEADER_BYTES>()?;
    let half = |at: usize| u16::from_le_bytes([head[at], head[at + 1]]);
    let word = |at: usize| u32::from(half(at)) | (u32::from(half(at + 2)) << 16);
    let header = GridHeader {
        width: half(6),
        depth: half(8),
        origin_x_mm: word(10).cast_signed(),
        origin_z_mm: word(14).cast_signed(),
        cell_size_mm: half(18),
        has_regions: head[5] == 1,
    };
    let sides = 1..=MAX_SIDE;
    (word(0) == MAGIC
        && head[4] == VERSION
        && head[5] <= 1
        && sides.contains(&header.width)
        && sides.contains(&header.depth)
        && header.cell_size_mm > 0
        && word(20) == checksum(stream))
    .then_some((header, payload))
}

/// Least significant bit first. `None` marks a truncated payload.
struct Reader<'a> {
    bytes: &'a [u8],
    buffer: u32,
    held: u32,
}

impl Reader<'_> {
    /// At most 16 bits, so the buffer never holds more than 23.
    fn bits(&mut self, count: u32) -> Option<u32> {
        while self.held < count {
            let (&byte, rest) = self.bytes.split_first()?;
            self.buffer |= u32::from(byte) << self.held;
            self.held += 8;
            self.bytes = rest;
        }
        let value = self.buffer & ((1 << count) - 1);
        self.buffer >>= count;
        self.held -= count;
        Some(value)
    }

    fn byte(&mut self) -> Option<u8> {
        self.bits(8).map(|v| v.to_le_bytes()[0])
    }

    /// One little-endian varint of `(cells - 1) << shift | value`.
    fn run(&mut self, shift: u32) -> Option<(usize, u8)> {
        let mut code = 0;
        for place in [0, 7, 14, 21] {
            let byte = self.byte()?;
            code |= u32::from(byte & 127) << place;
            if byte < 128 {
                let value = code & ((1 << shift) - 1);
                return Some(((code >> shift) as usize + 1, value.to_le_bytes()[0]));
            }
        }
        None
    }

    /// The height at one cell and how many flat cells follow it.
    fn height(&mut self, flat: i32) -> Option<(i32, u8)> {
        Some(match self.bits(2)? {
            0 => (flat, 0),
            1 if self.bits(1)? == 0 => (flat + 1, 0),
            1 => (flat - 1, 0),
            2 => (flat + i32::from(self.byte()?.cast_signed()), 0),
            _ if self.bits(1)? == 0 => (flat, self.byte()?),
            _ => {
                let absolute = i16::from_le_bytes([self.byte()?, self.byte()?]);
                (absolute.into(), 0)
            }
        })
    }

    fn layer(&mut self, mut cells: &mut [u8], shift: u32, last: u8, place: u32) -> Option<()> {
        while !cells.is_empty() {
            let (count, value) = self.run(shift)?;
            if value > last {
                return None;
            }
            let (head, tail) = cells.split_at_mut_checked(count)?;
            for cell in head {
                *cell |= value << place;
            }
            cells = tail;
        }
        Some(())
    }
}

/// Height of the plane through the west, north and northwest neighbours.
fn plane(heights: &[i16], i: usize, width: usize) -> i32 {
    let at = |back: usize| i32::from(heights[i - back]);
    match (i >= width, !i.is_multiple_of(width)) {
        (true, true) => at(1) + at(width) - at(width + 1),
        (true, false) => at(width),
        (false, true) => at(1),
        (false, false) => 0,
    }
}

/// Fill packed cells (`region << 3 | surface`) and heights from a payload.
/// The buffers keep partial data after a failure.
pub fn decode(
    header: GridHeader,
    payload: &[u8],
    codes: &mut [u8],
    heights: &mut [i16],
) -> Option<()> {
    if codes.len() != header.cells() || heights.len() != codes.len() {
        return None;
    }
    let mut input = Reader {
        bytes: payload,
        buffer: 0,
        held: 0,
    };
    codes.fill(0);
    input.layer(codes, SURFACE_BITS, LAST_SURFACE, 0)?;
    if header.has_regions {
        input.layer(codes, 2, 3, SURFACE_BITS)?;
    }
    let width = usize::from(header.width);
    let mut zeros = 0;
    for i in 0..heights.len() {
        let mut h = plane(heights, i, width);
        if zeros > 0 {
            zeros -= 1;
        } else {
            (h, zeros) = input.height(h)?;
        }
        heights[i] = i16::try_from(h).ok()?;
    }
    // Only the zero padding of the final byte may remain.
    (zeros == 0 && input.bytes.is_empty() && input.buffer == 0).then_some(())
}

struct Writer<'a> {
    out: &'a mut [u8],
    len: usize,
    buffer: u32,
    held: u32,
}

impl Writer<'_> {
    fn bits(&mut self, value: u32, count: u32) -> Option<()> {
        self.buffer |= value << self.held;
        self.held += count;
        while self.held >= 8 {
            *self.out.get_mut(self.len)? = self.buffer.to_le_bytes()[0];
            self.len += 1;
            self.buffer >>= 8;
            self.held -= 8;
        }
        Some(())
    }

    /// One varint of a run with at most 2^20 cells, the counterpart of `Reader::run`.
    fn run(&mut self, extra: u32, shift: u32, value: u8) -> Option<()> {
        let mut code = extra << shift | u32::from(value);
        while code > 127 {
            self.bits(code & 127 | 128, 8)?;
            code >>= 7;
        }
        self.bits(code, 8)
    }

    fn layer(&mut self, cells: impl Iterator<Item = u8>, shift: u32) -> Option<()> {
        let mut cells = cells.peekable();
        while let Some(value) = cells.next() {
            let mut extra = 0;
            while cells.next_if_eq(&value).is_some() {
                extra += 1;
            }
            self.run(extra, shift, value)?;
        }
        Some(())
    }

    /// One flat cell and `extra` more behind it.
    fn flat(&mut self, extra: u8) -> Option<()> {
        self.bits(3, 3)?;
        self.bits(extra.into(), 8)
    }

    /// The shortest token for one height off a flat run.
    fn height(&mut self, h: i16, flat: i32) -> Option<()> {
        let delta = i32::from(h) - flat;
        match i8::try_from(delta) {
            Ok(0) => self.bits(0, 2),
            Ok(1) => self.bits(1, 3),
            Ok(-1) => self.bits(5, 3),
            Ok(near) => {
                self.bits(2, 2)?;
                self.bits(u32::from(near.cast_unsigned()), 8)
            }
            Err(_) => {
                self.bits(7, 3)?;
                self.bits(u32::from(h.cast_unsigned()), 16)
            }
        }
    }
}

/// Write the canonical stream and return its length. `None` when a cell is
/// invalid, a layer has the wrong length or `out` is shorter than the stream.
pub fn encode(header: GridHeader, codes: &[u8], heights: &[i16], out: &mut [u8]) -> Option<usize> {
    let surface = |code: u8| code & ((1 << SURFACE_BITS) - 1);
    let top = if header.has_regions { 31 } else { LAST_SURFACE };
    if codes.len() != header.cells()
        || heights.len() != codes.len()
        || codes.iter().any(|&c| c > top || surface(c) > LAST_SURFACE)
    {
        return None;
    }
    let mut output = Writer {
        out,
        len: HEADER_BYTES,
        buffer: 0,
        held: 0,
    };
    output.layer(codes.iter().map(|&c| surface(c)), SURFACE_BITS)?;
    if header.has_regions {
        output.layer(codes.iter().map(|&c| c >> SURFACE_BITS), 2)?;
    }
    let width = usize::from(header.width);
    let level = |&i: &usize| i32::from(heights[i]) == plane(heights, i, width);
    let mut i = 0;
    while i < heights.len() {
        let limit = heights.len().min(i + 256);
        let flat = (i..limit).take_while(level).count();
        if flat > 5 {
            output.flat(u8::try_from(flat - 1).ok()?)?;
            i += flat;
        } else {
            output.height(heights[i], plane(heights, i, width))?;
            i += 1;
        }
    }
    output.bits(0, 7)?;
    let Writer { out, len, .. } = output;
    let bytes = out.get_mut(..len)?;
    bytes[..4].copy_from_slice(b"SOLT");
    bytes[4..6].copy_from_slice(&[VERSION, u8::from(header.has_regions)]);
    bytes[6..8].copy_from_slice(&header.width.to_le_bytes());
    bytes[8..10].copy_from_slice(&header.depth.to_le_bytes());
    bytes[10..14].copy_from_slice(&header.origin_x_mm.to_le_bytes());
    bytes[14..18].copy_from_slice(&header.origin_z_mm.to_le_bytes());
    bytes[18..20].copy_from_slice(&header.cell_size_mm.to_le_bytes());
    let sum = checksum(bytes);
    bytes[20..24].copy_from_slice(&sum.to_le_bytes());
    Some(len)
}

#[cfg(test)]
#[path = "terrain_tests.rs"]
mod tests;

// Kani only, like the other proofs of this crate.
#[cfg(kani)]
#[path = "terrain_proofs.rs"]
mod proofs;
