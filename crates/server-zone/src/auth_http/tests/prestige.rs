//! Success chest, wardrobe, page discovery and the lore pack over real HTTP.
use super::*;
use crate::auth_http::prestige::SITES;
use sim_core::FreeWorldMap as Map;

const LEDGER: &str = "GET /api/successes?character_id=1";
const CLAIM: &str = "POST /api/successes/claim";
const EQUIP: &str = "POST /api/prestige/equip";
const DISCOVER: &str = "POST /api/lore/discover";

/// Two guests. The first owns character 1 with evidence for 95 points.
async fn two_heroes(dir: &TestDir) -> TestResult<(Router, Reply, String, String)> {
    let app = dir.app()?;
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    let owner = guest.authorization()?;
    let other = request(&app, GUEST, "", &Value::Null, 200)
        .await?
        .authorization()?;
    let db = dir.connection()?;
    for key in [
        "dawnbreak_board_skiff",
        "quest_done:Q0.5",
        "_success:backstab",
        "dawnbreak_crypt_clear",
        "belfry_cleared",
    ] {
        db.execute(
            "INSERT INTO character_milestones(char_id,milestone_id,progress) VALUES(1,?,1)",
            [key],
        )?;
    }
    Ok((app, guest, owner, other))
}

#[tokio::test]
async fn the_ledger_shows_evidence_before_anything_is_paid() -> TestResult {
    let dir = TestDir::create()?;
    let (app, _, owner, other) = two_heroes(&dir).await?;
    request(&app, LEDGER, "", &Value::Null, 401).await?;
    request(&app, LEDGER, &other, &Value::Null, 404).await?;
    let state = request(&app, LEDGER, &owner, &Value::Null, 200).await?.body;
    let rows = state["successes"].as_array().ok_or("rows")?;
    assert_eq!(rows.len(), 90);
    for key in ["points", "xp", "sunmarks"] {
        assert!(rows.iter().all(|r| r[key].is_u64()), "{key}");
    }
    for key in ["live", "meta", "complete", "claimed"] {
        assert!(rows.iter().all(|r| r[key].is_boolean()), "{key}");
    }
    assert_eq!(state["points"], 0);
    assert_eq!(state["unclaimed"].as_array().ok_or("list")?.len(), 5);
    assert_eq!(state["ladder"]["next"], 50);
    assert_eq!(state["ladder"]["max"], 2500);
    assert_eq!(
        state["ladder"]["rungs"].as_array().ok_or("rungs")?.len(),
        13
    );
    assert_eq!(state["titles"].as_array().ok_or("titles")?.len(), 30);
    assert_eq!(state["ornaments"].as_array().ok_or("ornaments")?.len(), 14);
    assert_eq!(state["trivet_hats"].as_array().ok_or("hats")?.len(), 5);
    for key in [
        "active_title_id",
        "active_ornament_id",
        "active_trivet_hat_id",
    ] {
        assert_eq!(state.get(key), Some(&Value::Null), "{key}");
    }
    Ok(())
}

#[tokio::test]
async fn claims_pay_once_reject_bad_orders_and_survive_a_restart() -> TestResult {
    let dir = TestDir::create()?;
    let (app, _, owner, other) = two_heroes(&dir).await?;
    let all = json!({"character_id":1,"claim_all":true});
    let one = |id: &str| json!({"character_id":1,"id":id});
    request(&app, CLAIM, "", &all, 401).await?;
    request(&app, CLAIM, &other, &all, 404).await?;
    for (body, status, reason) in [
        (json!({"character_id":1}), 400, "invalid_claim"),
        (json!({"claim_all":true}), 400, "invalid_claim"),
        (
            json!({"character_id":1,"claim_all":false}),
            400,
            "invalid_claim",
        ),
        (
            json!({"character_id":1,"claim_all":true,"id":"skiff"}),
            400,
            "invalid_claim",
        ),
        (json!({"character_id":1,"id":7}), 400, "invalid_claim"),
        (one("free_money"), 400, "unknown_success"),
        (one("act1"), 409, "success_locked"),
        (one("ladder_50"), 409, "success_locked"),
    ] {
        let refused = request(&app, CLAIM, &owner, &body, status).await?.body;
        assert_eq!(refused, reason, "{body}");
    }
    dir.fail_inserts("character_achievements")?;
    request(&app, CLAIM, &owner, &all, 503).await?;
    dir.restore_writes()?;
    let (a, b) = tokio::try_join!(
        request(&app, CLAIM, &owner, &all, 200),
        request(&app, CLAIM, &owner, &all, 200)
    )?;
    let paid = |r: &Reply| r.body["granted"]["sunmarks"].as_u64().unwrap_or(0);
    assert_eq!(paid(&a) + paid(&b), 245);
    assert_eq!(a.body["character"]["kamas"], 245);
    assert_eq!(a.body["points"], 95);
    assert_eq!(a.body["unclaimed"], json!([]));
    let again = request(&dir.app()?, CLAIM, &owner, &one("belfry"), 200)
        .await?
        .body;
    assert_eq!(again["newly_claimed"], json!([]));
    assert_eq!(again["granted"], json!({"points":0,"xp":0,"sunmarks":0}));
    assert_eq!(again["character"]["kamas"], 245);
    // The older ledger reads the same receipts.
    let old = request(
        &app,
        "GET /api/achievements?character_id=1",
        &owner,
        &Value::Null,
        200,
    )
    .await?
    .body;
    assert_eq!(old["points"], 95);
    Ok(())
}

#[tokio::test]
async fn only_paid_cosmetics_can_be_worn_over_http() -> TestResult {
    let dir = TestDir::create()?;
    let (app, _, owner, other) = two_heroes(&dir).await?;
    let wear = |slot: &str, id: Value| json!({"character_id":1,"slot":slot,"id":id});
    for (body, status, reason) in [
        (wear("title", json!("chimebreaker")), 403, "cosmetic_locked"),
        (wear("ornament", json!("off_duty")), 400, "unknown_cosmetic"),
        (wear("trivet_hat", json!("thimble")), 403, "cosmetic_locked"),
        (wear("aura", Value::Null), 400, "invalid_prestige_request"),
        (
            json!({"character_id":1,"slot":"title"}),
            400,
            "invalid_prestige_request",
        ),
    ] {
        let refused = request(&app, EQUIP, &owner, &body, status).await?.body;
        assert_eq!(refused, reason, "{body}");
    }
    let all = json!({"character_id":1,"claim_all":true});
    request(&app, CLAIM, &owner, &all, 200).await?;
    let title = wear("title", json!("road_sleeper"));
    request(&app, EQUIP, &other, &title, 404).await?;
    let state = request(&app, EQUIP, &owner, &title, 200).await?.body;
    assert_eq!(state["active_title_id"], "road_sleeper");
    let hero = &request(&dir.app()?, SESSION, &owner, &Value::Null, 200)
        .await?
        .body["characters"][0];
    assert_eq!(hero["active_title"], "Road Sleeper");
    assert_eq!(hero["active_ornament_id"], Value::Null);
    assert_eq!(hero["active_trivet_hat_id"], Value::Null);
    Ok(())
}

async fn enter_at(dir: &TestDir, app: &Router, guest: &Reply, site: usize) -> TestResult<Seat> {
    let (_, space, (x, z), _) = SITES[site];
    let y = Map::sample_height_mm(space, x, z);
    dir.connection()?.execute(
        "INSERT OR REPLACE INTO character_positions
         (char_id,space_id,x_mm,y_mm,z_mm,yaw_mrad,updated_at) VALUES(1,?,?,?,?,0,0)",
        [space as i32, x, y, z],
    )?;
    let (mut socket, server) = bound_socket(app.clone(), guest).await?;
    let join = proto::WorldClientIntent::Join {
        name: "Guest".into(),
        class: ClassId::AEGISWARDEN,
        appearance: [0; 12],
        equipment: None,
        locale: i18n::Locale::En,
    };
    combat::action(&mut socket, 1, join).await?;
    Ok((socket, server))
}

type Seat = (
    tokio_tungstenite::WebSocketStream<DuplexStream>,
    tokio::task::JoinHandle<io::Result<()>>,
);

#[tokio::test]
async fn a_page_needs_a_live_hero_at_its_place_and_its_own_evidence() -> TestResult {
    let dir = TestDir::create()?;
    let (app, guest, owner, other) = two_heroes(&dir).await?;
    let page = |id: &str| json!({"character_id":1,"id":id});
    request(&app, DISCOVER, "", &page("era_1"), 401).await?;
    request(&app, DISCOVER, &other, &page("era_1"), 404).await?;
    for (body, status, reason) in [
        (json!({"character_id":1}), 400, "invalid_lore_request"),
        (page("L16"), 400, "unknown_lore"),
        (page("era_1"), 409, "lore_too_far"), // offline
    ] {
        let refused = request(&app, DISCOVER, &owner, &body, status).await?.body;
        assert_eq!(refused, reason, "{body}");
    }
    let lectern = SITES.iter().position(|s| s.0 == "lectern").ok_or("site")?;
    let (socket, server) = enter_at(&dir, &app, &guest, lectern).await?;
    let first = request(&app, DISCOVER, &owner, &page("era_1"), 200)
        .await?
        .body;
    assert_eq!(first["newly_discovered"], true);
    assert_eq!(first["discovered_lore_ids"], json!(["era_1"]));
    let again = request(&app, DISCOVER, &owner, &page("era_1"), 200)
        .await?
        .body;
    assert_eq!(again["newly_discovered"], false);
    let early = request(&app, DISCOVER, &owner, &page("era_3"), 403).await?;
    assert_eq!(early.body, "lore_locked");
    let far = request(&app, DISCOVER, &owner, &page("L01"), 409).await?;
    assert_eq!(far.body, "lore_too_far");
    drop(socket);
    server.abort();
    Ok(())
}

#[test]
fn every_stand_is_reachable_and_the_map_table_keeps_its_circuit() {
    for (id, space, (x, z), _) in SITES {
        let near = (-30..=30).any(|i| {
            (-30..=30).any(|j| {
                let (hx, hz) = (x + i * 100, z + j * 100);
                let pos = kernel::WorldPos {
                    x_mm: hx,
                    y_mm: 0,
                    z_mm: hz,
                };
                Map::surface_at_mm(space, hx, hz).is_walkable()
                    && sim_core::story_in_reach(space, (x, z), pos, 0, 0)
            })
        });
        assert!(near, "{id}");
        if space == kernel::SpaceId::ShrineInterior && id != "map_table" {
            assert!(Map::surface_at_mm(space, x, z).is_walkable(), "{id}");
            assert!(x.abs() > 1750 || z.abs() > 1250, "{id}");
        }
    }
    // The table still owns its 24 walkable perimeter cells.
    let mut circuit = 0;
    for x in (-1750..=1750).step_by(500) {
        for z in (-1250..=1250).step_by(500) {
            let rim = x == -1750 || x == 1750 || z == -1250 || z == 1250;
            let hall = kernel::SpaceId::ShrineInterior;
            circuit += usize::from(rim && Map::surface_at_mm(hall, x, z).is_walkable());
        }
    }
    assert_eq!(circuit, 24);
    for (doc, _) in server_db::LORE {
        let places = SITES.iter().filter(|s| s.3.contains(&doc)).count();
        assert!((1..=2).contains(&places), "{doc}");
    }
}

fn walk(value: &Value, path: &str, out: &mut Vec<(String, String)>) {
    match value {
        Value::String(s) => out.push((path.into(), s.clone())),
        Value::Object(m) => m
            .iter()
            .for_each(|(k, v)| walk(v, &format!("{path}/{k}"), out)),
        Value::Array(a) => (0..)
            .zip(a)
            .for_each(|(i, v)| walk(v, &format!("{path}/{i}"), out)),
        _ => (),
    }
}

#[tokio::test]
async fn packs_are_cached_complete_and_fall_back_to_english() -> TestResult {
    let app = crate::routes();
    let mut english = Value::Null;
    for code in ["en", "fr", "es", "pt", "ja"] {
        let route = format!("GET /api/lore/pack/{code}");
        let first = wire(&app, &route, "", &Value::Null, 200).await?;
        assert!(first.head.contains("cache-control: no-cache"));
        let tag = format!("If-None-Match: {}\r\n", first.tag());
        let same = wire(&app, &route, &tag, &Value::Null, 304).await?;
        assert_eq!(same.body, b"");
        let pack: Value = serde_json::from_slice(&first.body)?;
        let mut copy = vec![];
        walk(&pack, "", &mut copy);
        for (path, text) in &copy {
            assert!(!text.trim().is_empty(), "{code}{path}");
            assert!(!text.contains(['\u{2013}', '\u{2014}']), "{code}{path}");
        }
        for row in server_db::rows() {
            for key in ["name", "description"] {
                assert!(
                    pack["successes"][row.id][key].is_string(),
                    "{code} {}",
                    row.id
                );
            }
        }
        // A peer sends a position. The rows must follow the catalog exactly.
        let titles = json!(server_db::TITLES.map(|t| t.0));
        let ornaments = json!(server_db::ORNAMENTS.map(|o| o.0));
        assert_eq!(
            [&pack["title_ids"], &pack["ornament_ids"]],
            [&titles, &ornaments]
        );
        for (id, name, _) in server_db::TITLES {
            assert!(pack["titles"][id].is_string(), "{code} {id}");
            if code == "en" {
                assert_eq!(pack["titles"][id], name);
            }
        }
        for (id, _) in server_db::ORNAMENTS {
            assert!(pack["ornaments"][id]["name"].is_string(), "{code} {id}");
        }
        for (id, _) in server_db::HATS {
            assert!(pack["trivet_hats"][id]["card"].is_string(), "{code} {id}");
        }
        for rung in server_db::LADDER {
            if let Some(gift) = rung.reserved {
                assert!(pack["keepsakes"][gift].is_string(), "{code} {gift}");
            }
        }
        for (id, _) in server_db::LORE {
            let doc = &pack["docs"][id];
            assert!(
                doc["title"].is_string() && doc["hint"].is_string(),
                "{code} {id}"
            );
            assert!(
                doc["pages"].as_array().is_some_and(|p| !p.is_empty()),
                "{code} {id}"
            );
        }
        assert_eq!(pack["sites"].as_array().ok_or("sites")?.len(), SITES.len());
        let untranslated = pack["untranslated"].as_array().ok_or("untranslated")?;
        if code == "en" {
            assert_eq!(untranslated.len(), 0);
            english = pack;
        } else {
            for i in 1..=15 {
                let id = format!("L{i:02}");
                assert!(!untranslated.contains(&json!(id)), "{code} {id}");
                assert_ne!(pack["docs"][&id]["pages"], english["docs"][&id]["pages"]);
            }
            assert_ne!(pack["ui"]["claim_all"], english["ui"]["claim_all"]);
        }
    }
    for code in ["de", "EN", "en.json", ""] {
        wire(
            &app,
            &format!("GET /api/lore/pack/{code}"),
            "",
            &Value::Null,
            404,
        )
        .await?;
    }
    Ok(())
}

#[test]
fn a_missing_leaf_keeps_its_english_neighbor() {
    let mut base = json!({"a":{"x":"one","y":"two"},"list":["p","q"]});
    crate::auth_http::prestige::overlay(&mut base, json!({"a":{"x":"un"},"list":["r"]}));
    assert_eq!(base, json!({"a":{"x":"un","y":"two"},"list":["r"]}));
}

/// Read live frames until the hero wears these codes.
async fn dressed(seat: &mut Seat, ornament: u8, title: bool) -> TestResult {
    for _ in 0..32 {
        if let proto::WorldServerEnvelope::Snapshot { players, .. } =
            combat::read(&mut seat.0).await?
            && players[0].regalia.ornament == ornament
            && (players[0].regalia.title != 0) == title
        {
            return Ok(());
        }
    }
    Err("the room kept the old regalia".into())
}

#[tokio::test]
async fn both_wardrobe_endpoints_dress_the_live_hero() -> TestResult {
    let dir = TestDir::create()?;
    let (app, guest, owner, _) = two_heroes(&dir).await?;
    let all = json!({"character_id":1,"claim_all":true});
    request(&app, CLAIM, &owner, &all, 200).await?;
    let mut seat = enter_at(&dir, &app, &guest, 3).await?;
    dressed(&mut seat, 0, false).await?;
    let wear = |slot: &str, id: Value| json!({"character_id":1,"slot":slot,"id":id});
    let title = json!({"character_id":1,"title":"Skyfarer"});
    request(&app, "POST /api/character/title", &owner, &title, 200).await?;
    dressed(&mut seat, 0, true).await?;
    request(&app, EQUIP, &owner, &wear("title", Value::Null), 200).await?;
    dressed(&mut seat, 0, false).await?;
    seat.1.abort();
    Ok(())
}
