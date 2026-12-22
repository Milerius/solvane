//! Exercise the public catalog, character writes and fresh SQLite reads over HTTP.

use super::*;

const EQUIP: &str = "POST /api/character/equip";
const STATS: &str = "POST /api/character/stats";
const MILESTONE: &str = "POST /api/character/milestone";

#[tokio::test]
async fn catalog_is_public_and_matches_both_server_catalogs() -> TestResult {
    let catalog = request(&crate::routes(), "GET /api/catalog", "", &Value::Null, 200)
        .await?
        .body;
    let items = catalog["items"].as_array().ok_or("missing catalog")?;
    assert_eq!(items.iter().filter(|v| v["kind"] == "gear").count(), 47);
    for (id, rarity, base) in [
        ("mat_resonant_pearl", "uncommon", "mat_tide_pearl"),
        ("mat_chiming_amber", "rare", "mat_amber_shard"),
    ] {
        let item = items
            .iter()
            .find(|i| i["id"] == id)
            .ok_or("missing chest material")?;
        assert_eq!(item["kind"], "material");
        assert_eq!(item["rarity"], rarity);
        assert_eq!(item["substitute_for"], base);
    }
    for gear in server_db::GEAR {
        let item = items.iter().find(|it| it["id"] == gear.id).ok_or("gear")?;
        assert_eq!(item["slot_id"], gear.slot_id);
        assert_eq!(item["rarity_id"], gear.rarity_id);
    }
    assert_eq!(
        catalog["workshop_recipes"].as_array().map(Vec::len),
        Some(56)
    );
    assert_eq!(catalog["slots"].as_array().map(Vec::len), Some(12));
    assert_eq!(catalog["rarities"].as_array().map(Vec::len), Some(7));
    assert_eq!(catalog["equipment_sets"], catalog["panoplies"]);
    for (i, p) in server_db::PANOPLIES.iter().enumerate() {
        assert_eq!(
            catalog["equipment_sets"][i]["thresholds"],
            json!(p.thresholds)
        );
    }
    assert_eq!(catalog["workshops"].as_array().map(Vec::len), Some(10));
    for (id, families) in [
        (7, json!([1, 3, 4])),
        (8, json!([0, 6])),
        (9, json!([2, 5])),
    ] {
        assert_eq!(catalog["workshops"][id]["families"], families);
    }
    assert_eq!(catalog["recipes"], json!(auth::CRAFT_RECIPES));
    Ok(())
}

#[tokio::test]
async fn only_owned_gear_can_change_the_sheet_and_socket_bytes() -> TestResult {
    let dir = TestDir::create()?;
    let app = dir.app()?;
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    let header = guest.authorization()?;
    let equip = json!({"char_id":1, "slot":"main_hand", "item_id":"weapon_reed_rod"});
    let reply = request(&app, EQUIP, &header, &equip, 200).await?;
    let hero = &reply.body["character"];
    assert_eq!(hero["equipment_bytes"], json!([1, 2, 0, 0]));
    assert_eq!(hero["equipment"], hero["equipment_bytes"]);
    assert_eq!(hero["equipment_items"][2], "weapon_reed_rod");
    assert_eq!(hero["stats"]["max_hp"], 161);
    assert_eq!(hero["stats"]["lock"], 45);
    assert_eq!(hero["inventory"], guest.body["characters"][0]["inventory"]);

    for (slot, item, reason) in [
        (1, "cloak_rune_pack", "item_not_owned"),
        (1, "helm_sun_crest", "invalid_item"),
        (4, "unknown", "invalid_item"),
    ] {
        let invalid = json!({"char_id":1, "slot":slot, "item_id":item});
        assert_eq!(
            request(&app, EQUIP, &header, &invalid, 400).await?.body,
            reason
        );
    }
    let reloaded = dir.app()?;
    let saved = request(&reloaded, SESSION, &header, &Value::Null, 200).await?;
    assert_eq!(saved.body["characters"][0], *hero);
    let clear = json!({"character_id":1, "slot":2, "item_id":"weapon_practice_mallet"});
    let cleared = request(&reloaded, EQUIP, &header, &clear, 200).await?;
    let mut original = guest.body["characters"][0].clone();
    original["version"] = json!(3);
    assert_eq!(cleared.body["character"], original);
    Ok(())
}

#[tokio::test]
async fn spending_points_after_level_up_updates_stats_and_survives_reload() -> TestResult {
    let dir = TestDir::create()?;
    let db = dir.db()?;
    let app = crate::routes_with_auth(Arc::new(Auth::new(db.clone(), b"test", None)));
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    let header = guest.authorization()?;
    let spend = json!({"char_id":1, "stat":"vitality", "points":3});
    assert_eq!(guest.body["characters"][0]["stats"]["unspent_points"], 0);
    assert_eq!(
        request(&app, STATS, &header, &spend, 400).await?.body,
        "insufficient_stat_points"
    );
    db.award_party(vec![(CharId(1), AccountId(1))], 100, 25, RegionId::Valdoria)
        .await?;
    for (stat, points) in [("bad", 1), ("power", 0), ("dodge", 65536), ("root", -1)] {
        let invalid = json!({"char_id":1, "stat":stat, "points":points});
        assert_eq!(
            request(&app, STATS, &header, &invalid, 400).await?.body,
            "invalid_stat_allocation"
        );
    }
    let vitality = request(&app, STATS, &header, &spend, 200).await?;
    let hero = &vitality.body["character"];
    assert_eq!(hero["allocated_stats"]["vitality"], 3);
    assert_eq!(hero["stats"]["max_hp"], 206);
    assert_eq!(hero["stats"]["unspent_points"], 2);
    let tide = json!({"char_id":1, "stat":"gale", "points":2});
    let last = request(&app, STATS, &header, &tide, 200).await?;
    assert_eq!(last.body["character"]["stats"]["gale_pct"], 6);
    assert_eq!(
        last.body["character"]["allocated_stats"]["unspent_points"],
        0
    );
    request(&app, STATS, &header, &spend, 400).await?;
    let session = request(&dir.app()?, SESSION, &header, &Value::Null, 200).await?;
    assert_eq!(session.body["characters"][0], last.body["character"]);
    Ok(())
}

#[tokio::test]
async fn chronicle_replays_never_regress_or_forge_gameplay_awards() -> TestResult {
    let dir = TestDir::create()?;
    let app = dir.app()?;
    let header = request(&app, GUEST, "", &Value::Null, 200)
        .await?
        .authorization()?;
    for (progress, expected) in [(2, 2), (7, 7), (7, 7), (1, 7)] {
        let body = json!({"char_id":1,"milestone_id":"shrine_visits","progress":progress});
        let reply = request(&app, MILESTONE, &header, &body, 200).await?;
        assert_eq!(
            reply.body["character"]["milestones"]["shrine_visits"],
            expected
        );
    }
    for key in [
        "",
        "battle_wins",
        "harvest_total",
        "charm_forged",
        "_zone_drop:helm_sun_crest",
    ] {
        let body = json!({"char_id":1,"milestone_id":key,"progress":99});
        request(&app, MILESTONE, &header, &body, 400).await?;
    }
    let session = request(&dir.app()?, SESSION, &header, &Value::Null, 200).await?;
    assert_eq!(
        session.body["characters"][0]["milestones"],
        json!({"shrine_visits":7})
    );
    Ok(())
}

#[tokio::test]
async fn new_character_routes_enforce_sessions_and_ownership() -> TestResult {
    let app = crate::routes();
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    let other = request(&app, GUEST, "", &Value::Null, 200)
        .await?
        .authorization()?;
    for (route, body) in [
        (
            EQUIP,
            json!({"char_id":1,"slot":"head","item_id":"helm_sun_crest"}),
        ),
        (STATS, json!({"char_id":1,"stat":"power","points":1})),
        (
            MILESTONE,
            json!({"char_id":1,"milestone_id":"explore","progress":10}),
        ),
    ] {
        request(&app, route, "", &body, 401).await?;
        request(&app, route, &other, &body, 404).await?;
    }
    let saved = request(&app, SESSION, &guest.authorization()?, &Value::Null, 200).await?;
    assert_eq!(saved.body, guest.body);
    Ok(())
}

#[tokio::test]
async fn health_tracks_the_reactor_shared_with_character_writes() -> TestResult {
    let auth = Arc::new(Auth::in_memory());
    let app = crate::routes_with_auth(auth.clone());
    request(&app, GUEST, "", &Value::Null, 200).await?;
    let metrics = auth.accounts.db.metrics();
    assert!(metrics.total_batches > 0);
    let health = request(&app, "GET /health", "", &Value::Null, 200).await?;
    assert_eq!(
        health.body["db"],
        json!({
            "queued_writes":0, "batches_committed":metrics.total_batches,
            "last_commit_us":metrics.last_commit_us
        })
    );
    Ok(())
}

#[test]
fn legacy_import_defaults_to_the_game_roster_except_for_temporary_databases() {
    let path = PathBuf::from("data/solvane.db");
    assert_eq!(
        migration_source(&path, None),
        Some(PathBuf::from("data/accounts.json"))
    );
    let isolated = env::temp_dir().join("fresh.db");
    assert_eq!(migration_source(&isolated, None), None);
    let physical = env::temp_dir().canonicalize().unwrap().join("fresh.db");
    assert_eq!(migration_source(&physical, None), None);
    let source = Some(PathBuf::from("backup/accounts.json"));
    assert_eq!(migration_source(&isolated, source.clone()), source);
}

#[tokio::test]
async fn authenticated_harvest_persists_only_after_the_whole_transaction_commits() -> TestResult {
    use futures_util::SinkExt;
    use proto::{WorldClientIntent as Intent, WorldServerEnvelope as Frame};
    let dir = TestDir::create()?;
    let app = dir.app()?;
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    dir.db()?
        .record_milestone(AccountId(1), CharId(1), crate::quests::BOARD.into(), 1)
        .await?;
    let (mut client, listener) = bound_socket(app.clone(), &guest).await?;
    verify_saved_join(&mut client, "Guest", [1, 1, 0, 0]).await?;
    tokio::time::pause();
    let node = sim_core::HARVEST_NODES[0];
    client
        .send(world_message(
            2,
            Intent::MoveTo {
                x_mm: node.pos.x_mm,
                z_mm: node.pos.z_mm,
            },
        )?)
        .await?;
    loop {
        if let Frame::Snapshot {
            players,
            last_seq: 2,
            ..
        } = combat::read(&mut client).await?
            && node.distance_in_reach(players[0].pos).is_some()
        {
            break;
        }
    }
    dir.fail_inserts("character_milestones")?;
    let harvest = Intent::HarvestNode(node.id);
    assert!(
        matches!(combat::action(&mut client, 3, harvest.clone()).await?,
        Frame::Rejected { reason,.. } if reason == "accounts_unavailable")
    );
    dir.restore_writes()?;
    client.send(world_message(4, harvest.clone())?).await?;
    let Frame::Snapshot {
        satchel,
        last_seq: 4,
        ..
    } = combat::read(&mut client).await?
    else {
        return Err("missing committed satchel".into());
    };
    assert_eq!(satchel, [1, 0, 0]);
    assert!(matches!(combat::action(&mut client, 5, harvest).await?,
        Frame::Rejected { reason,.. } if reason == "harvest_cooldown"));
    client.close(None).await?;
    listener.abort();
    tokio::time::resume();
    drop(app);
    let saved = request(
        &dir.app()?,
        SESSION,
        &guest.authorization()?,
        &Value::Null,
        200,
    )
    .await?;
    let hero = &saved.body["characters"][0];
    assert_eq!(hero["inventory"]["mat_ley_herb"], 1);
    assert_eq!(hero["milestones"]["harvest_total"], 1);
    Ok(())
}

#[tokio::test]
async fn a_delayed_world_write_keeps_health_and_other_players_ticks_live() -> TestResult {
    use futures_util::SinkExt;
    use proto::{WorldClientIntent as Intent, WorldServerEnvelope as Frame};
    let dir = TestDir::create()?;
    let auth = Arc::new(Auth::new(dir.db()?, b"test", None));
    let app = crate::routes_with_auth(auth.clone());
    let a = request(&app, GUEST, "", &Value::Null, 200).await?;
    let b = request(&app, GUEST, "", &Value::Null, 200).await?;
    let (mut viewer, first) = bound_socket(app.clone(), &a).await?;
    let (mut editor, second) = bound_socket(app.clone(), &b).await?;
    verify_saved_join(&mut viewer, "Guest", [1, 1, 0, 0]).await?;
    let join = Intent::Join {
        name: "Guest".into(),
        class: ClassId::AEGISWARDEN,
        appearance: [0; 12],
        equipment: None,
        locale: i18n::Locale::En,
    };
    assert!(matches!(
        combat::action(&mut editor, 1, join).await?,
        Frame::Welcome { .. }
    ));
    let lock = rusqlite::Connection::open(dir.0.join("data/solvane.db"))?;
    lock.execute_batch("BEGIN IMMEDIATE")?;
    let edit = Intent::SetAppearance {
        name: "Mira".into(),
        appearance: LOOK,
        equipment: [1, 1, 0, 0],
    };
    editor.send(world_message(2, edit)?).await?;
    tokio::time::timeout(std::time::Duration::from_secs(2), async {
        while auth.accounts.queued_writes() == 0 {
            tokio::task::yield_now().await;
        }
    })
    .await?;
    let health = request(&app, "GET /health", "", &Value::Null, 200).await?;
    assert_eq!(health.body["db"]["queued_writes"], 1);
    let Frame::Snapshot { tick, .. } = combat::read(&mut viewer).await? else {
        return Err("missing initial tick".into());
    };
    let Frame::Snapshot {
        tick: next,
        players,
        ..
    } = combat::read(&mut viewer).await?
    else {
        return Err("ticks stopped during a write".into());
    };
    assert!(next > tick);
    assert!(players.iter().all(|hero| hero.name == "Guest"));
    lock.execute_batch("ROLLBACK")?;
    loop {
        if let Frame::Snapshot {
            last_seq: 2,
            players,
            ..
        } = combat::read(&mut editor).await?
        {
            assert_eq!(players[0].name, "Mira");
            break;
        }
    }
    assert_eq!(auth.accounts.queued_writes(), 0);
    first.abort();
    second.abort();
    Ok(())
}

#[tokio::test]
async fn spells_and_owned_deck_round_trip_through_sqlite() -> TestResult {
    const POST: &str = "POST /api/character/deck";
    let dir = TestDir::create()?;
    let app = dir.app()?;
    let book = request(&app, "GET /api/spells", "", &Value::Null, 200)
        .await?
        .body;
    assert_eq!(book["empty"], 255);
    let rows = book["spells"].as_array().ok_or("spells")?;
    assert_eq!(rows.len(), 72);
    assert_eq!(book["passives"].as_array().map(Vec::len), Some(12));
    for (i, row) in rows.iter().enumerate() {
        assert_eq!(row["id"], 32 + i);
        assert!(row["summary"].as_str().is_some_and(|s| !s.is_empty()));
    }
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    let auth = guest.authorization()?;
    let mut body =
        json!({"character_id":1,"slots":[33,34,255,255,255,255,255,255,255,32],"passive_id":0});
    let saved = request(&app, POST, &auth, &body, 200).await?.body;
    assert_eq!(saved["deck"]["slots"], body["slots"]);
    let other = request(&app, GUEST, "", &Value::Null, 200).await?;
    request(&app, POST, &other.authorization()?, &body, 404).await?;
    for bad in [32, 35, 44, 128, 255] {
        body["slots"][0] = json!(bad);
        request(&app, POST, &auth, &body, 400).await?;
    }
    body["slots"][0] = json!(33);
    body["passive_id"] = json!(128);
    request(&app, POST, &auth, &body, 400).await?;
    drop(app);
    let read = request(&dir.app()?, SESSION, &auth, &Value::Null, 200)
        .await?
        .body;
    assert_eq!(read["characters"][0]["deck"], saved["deck"]);
    Ok(())
}
