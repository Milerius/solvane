use super::*;
use crate::{FreeWorldMap as Map, all_zones, zone_registry::terrain_stream};

/// The first mainland, 96 x 84, frozen so a new export cannot replace the case.
const FOUNDING: &[u8] = include_bytes!("../../../../tooling/fixtures/founding_continent.terrain");

/// The first mainland with every cell drawn as five by five: 480 x 420 cells,
/// 240 m x 210 m, the same three provinces and the full height range.
fn grand_mainland() -> Option<TerrainGrid> {
    let small = TerrainGrid::decode(FOUNDING)?;
    let scale = 5;
    let mut grand = TerrainGrid {
        width: small.width * scale,
        depth: small.depth * scale,
        origin: (-98_000, -134_000),
        ..small.clone()
    };
    grand.codes.clear();
    grand.heights.clear();
    for z in 0..grand.depth {
        for x in 0..grand.width {
            let (code, height) = small.cell((x / scale, z / scale));
            grand.codes.push(code);
            grand.heights.push(height);
        }
    }
    Some(grand)
}

#[test]
fn every_baked_stream_decodes_and_reencodes_to_the_same_bytes() -> Result<(), &'static str> {
    for zone in all_zones() {
        let (space, stream) = terrain_stream(zone.local_map_id).ok_or("no stream")?;
        assert_eq!(space, zone.space);
        let grid = TerrainGrid::decode(stream).ok_or(zone.id)?;
        // The baker is Python and this encoder is Rust. Equal bytes mean that
        // both sides agree on every token of the shipped grids.
        assert_eq!(grid.encode(), stream, "{}", zone.id);
        let kinds = (0..grid.depth).flat_map(|z| (0..grid.width).map(move |x| (x, z)));
        assert!(kinds.clone().any(|c| grid.sample(c).0.is_walkable()));
        assert_eq!(kinds.count(), grid.codes.len());
        let at = zone.default_spawn;
        assert!(Map::surface_at_mm(zone.space, at.x_mm, at.z_mm).is_walkable());
    }
    let founding = TerrainGrid::decode(FOUNDING).ok_or("founding")?;
    assert_eq!((founding.width, founding.depth), (96, 84));
    assert_eq!(founding.encode(), FOUNDING);
    assert_eq!(terrain_stream("atlantis"), None);
    Ok(())
}

#[test]
fn the_highest_encodable_plateau_keeps_its_height() -> Result<(), &'static str> {
    let mut plateau = grand_mainland().ok_or("no continent")?;
    plateau.heights.fill(i16::MAX);
    let plateau = TerrainGrid::decode(&plateau.encode()).ok_or("decode")?;
    let mut ground = 0;
    for x in (-98_000..142_000).step_by(1370) {
        let height = plateau.height_mm(x, 21_130);
        ground += u32::from(height == 32_767);
        assert!([0, 32_767].contains(&height), "{x} {height}");
    }
    assert!(ground > 20);
    assert_eq!(plateau.band, (32_767, 32_767));
    Ok(())
}

#[test]
fn a_grand_three_province_mainland_round_trips_and_every_edge_is_solid() -> Result<(), &'static str>
{
    let grand = grand_mainland().ok_or("no continent")?;
    assert_eq!((grand.width, grand.depth), (480, 420));
    let stream = grand.encode();
    assert!(stream.len() < 64 * 1024, "{} bytes", stream.len());
    let same = TerrainGrid::decode(&stream).ok_or("decode")?;
    assert_eq!(same, grand);
    let mut provinces = [0_u32; 4];
    let mut walkable = 0;
    for z in 0..same.depth {
        for x in 0..same.width {
            let (surface, region, height) = same.sample((x, z));
            provinces[region as usize] += 1;
            walkable += u32::from(surface.is_walkable());
            assert_eq!(height.is_some(), surface.is_walkable());
        }
    }
    assert!(provinces[..3].iter().all(|&n| n > 10_000), "{provinces:?}");
    assert!(walkable > 30_000, "{walkable}");
    for outside in [(480, 0), (0, 420), (u16::MAX, u16::MAX)] {
        let solid = (SurfaceKind::Blocked, RegionId::Valdoria, None);
        assert_eq!(same.sample(outside), solid);
        assert_eq!(TerrainGrid::default().sample(outside), solid);
    }
    assert_eq!(TerrainGrid::default().sample((0, 0)).2, None);
    Ok(())
}

#[test]
fn a_frontier_cell_keeps_its_code_and_reads_as_the_starting_region() {
    let grid = TerrainGrid {
        width: 2,
        depth: 1,
        regions: true,
        codes: vec![3 << 3 | 1, 2 << 3 | 4],
        heights: vec![250, -350],
        band: (250, 250),
        ..TerrainGrid::default()
    };
    let read = TerrainGrid::decode(&grid.encode());
    assert_eq!(read.as_ref(), Some(&grid));
    assert_eq!(grid.cell((0, 0)), (3 << 3 | 1, 250));
    assert_eq!(
        grid.sample((0, 0)),
        (SurfaceKind::Grass, RegionId::Valdoria, Some(250))
    );
    assert_eq!(
        grid.sample((1, 0)),
        (SurfaceKind::Water, RegionId::Aethelwood, None)
    );
}

#[test]
fn damaged_streams_and_other_cell_sizes_never_become_a_map() -> Result<(), &'static str> {
    let (_, stream) = terrain_stream("shrine").ok_or("shrine")?;
    for end in 0..stream.len() {
        assert_eq!(TerrainGrid::decode(&stream[..end]), None);
    }
    for i in 0..stream.len() {
        let mut bad = stream.to_vec();
        bad[i] ^= 0x40;
        assert_eq!(TerrainGrid::decode(&bad), None, "byte {i}");
    }
    // The simulation walks half-meter cells. Reseal the edited header.
    let mut coarse = stream.to_vec();
    coarse[18] = coarse[18].wrapping_add(1);
    let sum = sim_math::terrain::checksum(&coarse).to_le_bytes();
    coarse[20..24].copy_from_slice(&sum);
    assert!(sim_math::terrain::open(&coarse).is_some());
    assert_eq!(TerrainGrid::decode(&coarse), None);
    Ok(())
}
