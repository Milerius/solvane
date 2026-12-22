//! Exercise the public metadata route against every simulation row and tread.
use super::{Result, Value, json, request};
use kernel::CellCoord as Cell;
use sim_core::spine;

pub(super) async fn assert_exports(app: &axum::Router) -> Result {
    for (name, names) in [
        (
            "belfry",
            ["Navigators_Nave", "Pendulum_Gallery", "Spire_Crown"],
        ),
        (
            "crypt",
            ["Silt_Steps", "Counterweight_Hall", "Wardens_Vault"],
        ),
    ] {
        let path = format!("GET /api/zone-meta/{name}");
        let data = request(app, &path, "", &Value::Null, 200).await?.body;
        assert_eq!(data["schema"], "solvane.spine.v1");
        assert_eq!(data["chambers"].as_array().map(Vec::len), Some(3));
        assert_eq!(data["corridors"].as_array().map(Vec::len), Some(2));
        for (i, room) in (1u8..=3).enumerate() {
            let item = &data["chambers"][i];
            assert_eq!(item["name"], names[i]);
            check_chamber(item, room, name == "belfry");
        }
        let sockets = &data["sockets"];
        assert_eq!(sockets["Stele_Resonance"], json!([-4, 0, 4]));
        assert_eq!(sockets["Door_Sanctum_Exit"], json!([0, 3, -48.5]));
        for (i, &socket) in kernel::dungeon::BELL_SOCKETS.iter().enumerate() {
            let cell = spine::tile(3, socket);
            let p = spine::point(cell);
            assert_eq!(
                sockets[format!("Resonant_Bell_{i}")],
                json!([cell.x, f64::from(p.y_mm) / 1000., cell.y])
            );
        }
        for (i, name) in ["Gate_Nave_North", "Gate_Gallery_North"]
            .into_iter()
            .enumerate()
        {
            let gallery = &data["corridors"][i];
            assert_eq!(gallery["gate"], name);
            assert_eq!(gallery["lanes"], json!([-1, 0, 1]));
            assert_eq!(gallery["length"], 5);
            let start = [-7, -27][i];
            for (j, z) in (0..5).map(|k| start - k).enumerate() {
                assert_eq!(gallery["treads_mm"][j], spine::height_mm(z));
            }
        }
    }
    Ok(())
}

fn check_chamber(meta: &Value, room: u8, bell: bool) {
    let (w, h) = [(6_i16, 6_i16), (6, 7), (7, 8)][usize::from(room - 1)];
    let z = spine::center(room);
    let y = f64::from(spine::height_mm(z)) / 1000.;
    let anchor = meta["tile_origin"]
        .as_array()
        .unwrap_or_else(|| panic!("tile_origin"));
    assert_eq!(anchor[0], -w);
    assert_eq!(anchor[1].as_f64(), Some(y));
    assert_eq!(anchor[2], z - h);
    assert_eq!(meta["columns"], w * 2 + 1);
    assert_eq!(meta["rows"], h * 2 + 1);
    let mut count = 0;
    for (i, row) in (z - h..=z + h).enumerate() {
        let mut mask = 0_u16;
        for x in -w..=w {
            if spine::walkable(Cell::new(x, row), bell, 3) {
                mask |= 1 << (x + w);
            }
        }
        assert_eq!(meta["walk_mask"][i], mask);
        assert_eq!(meta["height_mm"][i], spine::height_mm(row));
        count += mask.count_ones();
    }
    assert_eq!(meta["walkable"], count);
}
