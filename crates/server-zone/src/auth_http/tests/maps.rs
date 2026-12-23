//! Public terrain streams and charts against the exported source of each map.
use super::*;
use kernel::SpaceId;
use sim_core::{FreeWorldMap as Map, terrain_codec::TerrainGrid, zone_registry as zones};

const ISLE: &str = include_str!("../../../../../assets/runtime/dawnbreak_v2_meta.json");
const MAINLAND: &str = include_str!("../../../../../assets/runtime/continent_meta.json");

async fn get(app: &Router, route: &str, headers: &str, status: u16) -> TestResult<Wire> {
    wire(app, &format!("GET {route}"), headers, &Value::Null, status).await
}

fn check_cells(space: SpaceId, grid: &TerrainGrid, meta: &Value) -> TestResult {
    let rows = |key: &str| meta[key].as_array().ok_or("missing cells");
    let (surfaces, heights) = (rows("surfaces")?, rows("heights_mm")?);
    assert_eq!(meta["grid_width"], grid.width);
    assert_eq!(meta["grid_depth"], grid.depth);
    let mm = |key: &str| meta[key].as_f64().map(|m| m * 1000.);
    assert_eq!(mm("origin_x"), Some(f64::from(grid.origin.0)));
    assert_eq!(mm("origin_z"), Some(f64::from(grid.origin.1)));
    for z in 0..grid.depth {
        for x in 0..grid.width {
            let i = usize::from(z) * usize::from(grid.width) + usize::from(x);
            let (code, height) = grid.cell((x, z));
            assert_eq!(surfaces[i], code & 7, "{x},{z}");
            assert_eq!(heights[i], height, "{x},{z}");
            assert_eq!(
                meta["regions"].get(i).map_or(0, |r| r.as_u64().unwrap()),
                u64::from(code >> 3)
            );
            let (x_mm, z_mm) = Map::cell_center_mm(space, x, z);
            assert_eq!(surfaces[i], Map::surface_at_mm(space, x_mm, z_mm) as u8);
        }
    }
    Ok(())
}

#[tokio::test]
async fn every_public_stream_holds_exactly_the_cells_of_its_exported_map() -> TestResult {
    let app = crate::routes();
    let isle: Value = serde_json::from_str(ISLE)?;
    let mainland: Value = serde_json::from_str(MAINLAND)?;
    for (map, space, meta) in [
        ("dawnbreak", SpaceId::Dawnbreak, &isle),
        ("continent", SpaceId::Exterior, &mainland),
        (
            "shrine",
            SpaceId::ShrineInterior,
            &mainland["interior_shrine"],
        ),
    ] {
        let reply = get(&app, &format!("/api/zone-terrain/{map}"), "", 200).await?;
        assert!(
            reply
                .head
                .contains("content-type: application/octet-stream")
        );
        let grid = TerrainGrid::decode(&reply.body).ok_or("invalid stream")?;
        check_cells(space, &grid, meta)?;
        for other in zones::all_zones() {
            // Only the zone it was baked for accepts a stream.
            let fits = zones::install_terrain(other.space, &reply.body);
            assert_eq!(fits, other.space == space, "{map} into {}", other.id);
        }
    }
    Ok(())
}

#[tokio::test]
async fn a_stream_is_immutable_only_under_the_checksum_of_this_build() -> TestResult {
    let app = crate::routes();
    for map in ["continent", "shrine", "dawnbreak"] {
        let (space, bytes) = zones::terrain_stream(map).ok_or("unknown map")?;
        let key = zones::terrain_key(space);
        let route = format!("/api/zone-terrain/{map}");
        let pinned = get(&app, &format!("{route}?v={key:08x}"), "", 200).await?;
        assert!(
            pinned
                .head
                .contains("cache-control: public, max-age=31536000, immutable")
        );
        assert_eq!(pinned.body, bytes);
        let known = format!("If-None-Match: {}\r\n", pinned.tag());
        // Another build's page must not pin these bytes under its own URL.
        for query in [
            "",
            "?v=",
            "?v=1",
            "?v=0000000g",
            &format!("?v={:08x}", !key),
        ] {
            let open = get(&app, &format!("{route}{query}"), "", 200).await?;
            assert!(open.head.contains("cache-control: no-cache"), "{query}");
            assert_eq!(open.tag(), pinned.tag());
            let same = get(&app, &format!("{route}{query}"), &known, 304).await?;
            assert!(same.body.is_empty() && same.tag() == pinned.tag());
        }
    }
    for map in [
        "",
        "exterior",
        "belfry",
        "continent.terrain",
        "%2e%2e%2fshrine",
    ] {
        let route = format!("/api/zone-terrain/{map}");
        let reply = get(&app, &route, "If-None-Match: *\r\n", 404).await?;
        assert!(reply.head.contains("cache-control: no-store"), "{map}");
    }
    Ok(())
}

#[tokio::test]
async fn the_mainland_chart_document_is_the_exported_map_and_revalidates() -> TestResult {
    let app = crate::routes();
    let route = "/api/zone-meta/continent";
    let first = get(&app, route, "", 200).await?;
    assert!(first.head.contains("content-type: application/json"));
    assert!(first.head.contains("cache-control: no-cache"));
    let known = format!("If-None-Match: {}\r\n", first.tag());
    assert_eq!(get(&app, route, &known, 304).await?.body, b"");
    let meta: Value = serde_json::from_slice(&first.body)?;
    assert_eq!(meta, serde_json::from_str::<Value>(MAINLAND)?);
    // Fields read by ui/continent.js, ui/poi.js and api.js.
    for key in ["grid_width", "grid_depth"] {
        assert!(meta[key].as_u64().is_some_and(|n| (1..=1024).contains(&n)));
    }
    for key in ["origin_x", "origin_z", "cell_size"] {
        assert!(meta[key].is_number(), "{key}");
    }
    let cells = meta["grid_width"].as_u64().zip(meta["grid_depth"].as_u64());
    let cells = cells.and_then(|(w, d)| usize::try_from(w * d).ok());
    for key in ["surfaces", "regions"] {
        assert_eq!(meta[key].as_array().map(Vec::len), cells, "{key}");
    }
    let named = |row: &Value| row["x"].is_number() && row["z"].is_number();
    for key in ["region_centers", "waystones"] {
        let rows = meta[key].as_array().ok_or("anchors")?;
        let regions: Vec<_> = rows.iter().filter_map(|r| r["region"].as_u64()).collect();
        assert_eq!(regions, [0, 1, 2], "{key}");
        assert!(rows.iter().all(named), "{key}");
    }
    for dock in ["solmere_dock", "aethelwood_dock"] {
        let quay = &meta["skiff_route"][dock];
        assert!(
            quay["water_x"].is_number() && quay["water_z"].is_number(),
            "{dock}"
        );
    }
    let course = meta["skiff_route"]["waypoints"].as_array();
    assert!(course.is_some_and(|c| !c.is_empty() && c.iter().all(named)));
    let places = meta["points_of_interest"].as_object().ok_or("places")?;
    for key in [
        "valdoria_guild_shrine_door",
        "solmere_abbey_terrace",
        "aethelwood_ritual_circle",
    ] {
        assert!(named(&places[key]), "{key}");
    }
    for row in meta["districts"].as_array().into_iter().flatten() {
        assert!(row["id"].is_string() && row["name"].is_string() && named(&row["center"]));
        assert!(row["region"].as_u64().is_some_and(|r| r < 3));
        assert_eq!(row["level_range"].as_array().map(Vec::len), Some(2));
    }
    Ok(())
}
