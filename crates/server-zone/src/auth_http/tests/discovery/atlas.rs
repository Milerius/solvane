use super::*;
use kernel::{SpaceId, WorldPos};
use sim_core::{
    BELFRY_GATE_POS, WAYSTONES, dawnbreak_map as isle, zone_registry::MAINLAND_STATIONS,
};
use std::collections::BTreeSet;

async fn get_json(app: &Router, route: &str) -> TestResult<Value> {
    Ok(request(app, route, "", &Value::Null, 200).await?.body)
}

fn check_position(row: &Value, space: SpaceId, pos: WorldPos) {
    assert_eq!(row["space"], json!(space));
    assert_eq!(row["x"], json!(f64::from(pos.x_mm) / 1000.0));
    assert_eq!(row["z"], json!(f64::from(pos.z_mm) / 1000.0));
}

#[tokio::test]
async fn every_quest_has_a_cast_voice_a_real_beacon_and_only_catalog_rewards() -> TestResult {
    let app = crate::routes();
    let book = get_json(&app, "GET /api/quests").await?;
    let catalog = get_json(&app, "GET /api/catalog").await?;
    let items = catalog["items"].as_array().ok_or("items")?;
    let mut voices = BTreeSet::new();
    let quests = book["quests"].as_array().ok_or("quests")?;
    assert_eq!(quests.len(), 22);
    for q in quests {
        let id = q["id"].as_str().ok_or("id")?;
        let voice = q["npc_voice_id"].as_str().ok_or("voice")?;
        voices.insert(voice);
        if q["npc_id"] == "bellkeeper" {
            assert_eq!(voice, "bridge_keeper");
        }
        let target = &q["target_coords"];
        require_keys(target, "space x z district");
        assert!(target["x"].is_number() && target["z"].is_number());
        assert!(target["district"].is_string());
        match id {
            "Q0.1" => check_position(target, SpaceId::Dawnbreak, isle::NPCS[0].pos),
            "Q0.2" => check_position(target, SpaceId::Dawnbreak, isle::HARVEST_SITES[0].pos),
            "Q0.3" => check_position(target, SpaceId::Dawnbreak, sim_core::HOLLOW_ECHO.pos),
            "Q0.4" => check_position(target, SpaceId::Dawnbreak, isle::FIXTURES[0].pos),
            "Q0.5" => check_position(target, SpaceId::Dawnbreak, isle::JETTY),
            "Q0.C" => check_position(target, SpaceId::Dawnbreak, isle::CRYPT_GATE),
            "Q0.S1" => check_position(target, SpaceId::Dawnbreak, isle::WORKSHOPS[1].pos),
            "Q1.S2" => check_position(target, SpaceId::ShrineInterior, sim_core::SHRINE_MAP_POS),
            "Q1.3" => check_position(target, SpaceId::Exterior, WAYSTONES[0].1),
            "Q3.1" => check_position(target, SpaceId::Exterior, BELFRY_GATE_POS),
            "Q2.1" => check_position(target, SpaceId::Exterior, sim_core::SKIFF_AETHELWOOD_DOCK),
            _ => assert_eq!(target["space"], q["space"]),
        }
        let expected = match id {
            "Q0.3" => json!([
                "cloak_warden_cape",
                "helm_sun_crest",
                "offhand_aegis_tower",
                "weapon_bell_hammer"
            ]),
            "Q3.1" => json!(["token_boss_relic"]),
            _ => json!([]),
        };
        assert_eq!(q["reward_items"], expected);
        let rewards = q["reward_items"].as_array().ok_or("reward_items")?;
        assert_eq!(q["reward_item_count"], u8::from(!rewards.is_empty()));
        for item in rewards {
            assert!(items.iter().any(|row| row["id"] == *item), "{id} {item}");
        }
    }
    assert_eq!(
        voices,
        BTreeSet::from([
            "elder_bellkeeper",
            "bridge_keeper",
            "tide_cantor",
            "root_warden",
            "merchant",
            "tailor",
            "crypt_keeper"
        ])
    );
    Ok(())
}

#[tokio::test]
async fn atlas_projects_only_authoritative_waystones_stations_and_pack_families() -> TestResult {
    let app = crate::routes();
    let guide = get_json(&app, "GET /api/encyclopedia").await?;
    let island = get_json(&app, "GET /api/zone-meta/dawnbreak").await?;
    assert_eq!(guide["waystones"], island["waystones"]);
    assert_eq!(guide["waystones"].as_array().map(Vec::len), Some(3));
    for (region, pos) in WAYSTONES {
        let stone = &guide["waystones"][region as usize];
        check_position(stone, SpaceId::Exterior, pos);
        assert_eq!(stone["region_id"], region as u8);
        assert_eq!(stone["attunement_bit"], region.bit());
        assert_eq!(stone["zone_id"], guide["zones"][region as usize + 1]["id"]);
        assert_eq!(stone["x_mm"], pos.x_mm);
        assert_eq!(stone["z_mm"], pos.z_mm);
    }
    for (doc, count) in [(&guide, 10), (&island, 7)] {
        let rows = doc["workshops"].as_array().ok_or("stations")?;
        assert_eq!(rows.len(), count);
        let stations = isle::WORKSHOPS.iter().chain(&MAINLAND_STATIONS);
        for (i, (row, s)) in rows.iter().zip(stations).enumerate() {
            let space = if i < 7 {
                SpaceId::Dawnbreak
            } else {
                SpaceId::Exterior
            };
            check_position(row, space, s.pos);
            assert_eq!(row["x_mm"], s.pos.x_mm);
            assert_eq!(row["z_mm"], s.pos.z_mm);
            assert_eq!(row["radius_mm"], s.radius_mm);
            assert_eq!(row["district"], json!(s.district));
            assert_eq!(row["station_id"], i);
            assert_eq!(row["key"], s.key);
            if count == 7 {
                assert_eq!(row["zone_id"], "dawnbreak");
                assert_eq!(row["stand"]["x"], row["x"]);
                assert_eq!(row["stand"]["z"], row["z"]);
            }
        }
        check_families(doc, &guide, count == 7)?;
    }
    Ok(())
}

fn check_families(doc: &Value, guide: &Value, island: bool) -> TestResult {
    let rows = doc["family_territories"].as_array().ok_or("territories")?;
    let mut expected = BTreeSet::new();
    for pack in guide["packs"].as_array().ok_or("packs")? {
        if pack["dungeon"] == true || (island && pack["zone_id"] != "dawnbreak") {
            continue;
        }
        for member in pack["members"].as_array().ok_or("members")? {
            let kind = usize::try_from(member["kind"].as_u64().ok_or("kind")?)?;
            let family = guide["monsters"][kind]["family_id"]
                .as_str()
                .ok_or("family")?;
            expected.insert((pack["id"].as_u64().ok_or("id")?, family));
        }
    }
    assert_eq!(rows.len(), expected.len());
    for row in rows {
        let id = row["pack_id"].as_u64().ok_or("pack_id")?;
        assert!(expected.remove(&(id, row["family_id"].as_str().ok_or("family_id")?)));
        let pack = &guide["packs"][usize::try_from(id)?];
        for key in ["zone_id", "x_mm", "z_mm"] {
            assert_eq!(row[key], pack[key]);
        }
        let space = if pack["zone_id"] == "dawnbreak" {
            SpaceId::Dawnbreak
        } else {
            SpaceId::Exterior
        };
        check_position(
            row,
            space,
            WorldPos {
                x_mm: i32::try_from(pack["x_mm"].as_i64().ok_or("x_mm")?)?,
                z_mm: i32::try_from(pack["z_mm"].as_i64().ok_or("z_mm")?)?,
                y_mm: 0,
            },
        );
    }
    Ok(())
}
