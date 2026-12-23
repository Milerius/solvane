//! Collision grids decoded from baked `SOLT` streams, shared by room and browser.

use crate::CELL_SIZE_MM;
use kernel::{RegionId, SurfaceKind};
use sim_math::terrain::{self, GridHeader};

/// One decoded map. The empty default is solid everywhere.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TerrainGrid {
    /// Columns.
    pub width: u16,
    /// Rows.
    pub depth: u16,
    /// Northwest corner in millimeters.
    pub origin: (i32, i32),
    /// The stream names a region for every cell.
    regions: bool,
    /// Row-major `region << 3 | surface`.
    codes: Vec<u8>,
    heights: Vec<i16>,
    /// Lowest and highest walkable cell.
    pub(crate) band: (i16, i16),
}

impl TerrainGrid {
    /// Solid placeholder until a browser has received the zone.
    pub(crate) const EMPTY: Self = Self {
        width: 0,
        depth: 0,
        origin: (0, 0),
        regions: false,
        codes: Vec::new(),
        heights: Vec::new(),
        band: (0, 0),
    };

    /// Read one complete stream. Damaged or truncated bytes return `None`
    /// before anything is allocated.
    pub fn decode(stream: &[u8]) -> Option<Self> {
        let (header, payload) = terrain::open(stream)?;
        if i32::from(header.cell_size_mm) != CELL_SIZE_MM {
            return None;
        }
        let mut codes = vec![0; header.cells()];
        let mut heights = vec![0; header.cells()];
        terrain::decode(header, payload, &mut codes, &mut heights)?;
        let walkable = |&(code, _): &(&u8, _)| SurfaceKind::from_u8(code & 7).is_walkable();
        let ground = || codes.iter().zip(&heights).filter(walkable).map(|(_, &h)| h);
        let band = ground().min().zip(ground().max()).unwrap_or_default();
        Some(Self {
            width: header.width,
            depth: header.depth,
            origin: (header.origin_x_mm, header.origin_z_mm),
            regions: header.has_regions,
            codes,
            heights,
            band,
        })
    }

    /// Canonical stream of this grid, or nothing for an invalid one.
    pub fn encode(&self) -> Vec<u8> {
        let header = GridHeader {
            width: self.width,
            depth: self.depth,
            origin_x_mm: self.origin.0,
            origin_z_mm: self.origin.1,
            cell_size_mm: u16::try_from(CELL_SIZE_MM).unwrap_or_default(),
            has_regions: self.regions,
        };
        let mut stream = vec![0; terrain::stream_bound(header)];
        let len = terrain::encode(header, &self.codes, &self.heights, &mut stream);
        stream.truncate(len.unwrap_or_default());
        stream
    }

    /// Raw `region << 3 | surface` and height, including water and cliffs.
    /// Outside the grid everything is blocked.
    pub fn cell(&self, (x, z): (u16, u16)) -> (u8, i16) {
        if x >= self.width || z >= self.depth {
            return (0, 0);
        }
        let i = usize::from(z) * usize::from(self.width) + usize::from(x);
        (self.codes[i], self.heights[i])
    }

    pub(crate) fn sample(&self, cell: (u16, u16)) -> (SurfaceKind, RegionId, Option<i16>) {
        let (code, height) = self.cell(cell);
        let surface = SurfaceKind::from_u8(code & 7);
        (
            surface,
            RegionId::from_u8(code >> 3),
            surface.is_walkable().then_some(height),
        )
    }
}

#[cfg(test)]
mod tests;
