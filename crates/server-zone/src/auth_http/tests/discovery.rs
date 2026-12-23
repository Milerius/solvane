mod atlas;
mod titles;
use super::*;
use kernel::AccountId;

#[tokio::test]
async fn encyclopedia_matches_shared_catalog_and_species() -> TestResult {
    let app = crate::routes();
    let guide = request(&app, "GET /api/encyclopedia", "", &Value::Null, 200)
        .await?
        .body;
    let catalog = request(&app, "GET /api/catalog", "", &Value::Null, 200)
        .await?
        .body;
    for key in [
        "items",
        "panoplies",
        "recipes",
        "workshop_recipes",
        "dungeons",
    ] {
        assert_eq!(guide[key], catalog[key]);
        assert!(!guide[key].is_null());
    }
    assert_eq!(guide["families"].as_array().unwrap().len(), 9);
    assert_eq!(guide["monsters"].as_array().unwrap().len(), 22);
    assert_eq!(guide["zones"][7]["level_range"], json!([110, 200]));
    let audio: Value = serde_json::from_str(include_str!(
        "../../../../../assets/runtime/audio/audio_catalog_v2.json"
    ))?;
    for zone in &guide["zones"].as_array().unwrap()[..4] {
        assert_eq!(
            zone["music_id"],
            audio["music"][zone["id"].as_str().unwrap()]["id"]
        );
    }
    assert_eq!(guide["packs"][4]["level"], 12);
    assert_eq!(guide["packs"][4]["members"].as_array().unwrap().len(), 4);
    for k in sim_core::MobKind::ALL {
        let row = &guide["monsters"][k as usize];
        assert_eq!(
            row["audio_family"],
            audio["mob_kind_ids"][row["audio_kind_id"].to_string()]
        );
        assert_eq!(row["hp"], k.stats(true).0);
        assert_eq!(row["resists"]["solar"], k.resistances()[0]);
    }
    for code in ["en", "fr", "es", "pt", "ja"] {
        let words = request(
            &app,
            &format!("GET /api/locales/{code}.json"),
            "",
            &Value::Null,
            200,
        )
        .await?
        .body;
        for k in sim_core::MobKind::ALL {
            for leader in [true, false] {
                assert_ne!(words[k.name_key(0, leader)].as_str().unwrap(), "");
            }
        }
    }
    Ok(())
}

#[tokio::test]
async fn achievement_claim_is_owner_scoped_and_replays_once() -> TestResult {
    let db = DbReactor::in_memory()?;
    let app = app_with_db(db.clone());
    let a = request(&app, GUEST, "", &Value::Null, 200)
        .await?
        .authorization()?;
    let b = request(&app, GUEST, "", &Value::Null, 200)
        .await?
        .authorization()?;
    let path = "POST /api/achievements/claim";
    let key = json!({"character_id":1,"achievement_id":"skiff"});
    request(&app, path, &a, &key, 409).await?;
    db.record_milestone(AccountId(1), CharId(1), crate::quests::BOARD.into(), 1)
        .await?;
    let get = "GET /api/achievements?character_id=1";
    let list = request(&app, get, &a, &Value::Null, 200).await?.body;
    assert_eq!(list["achievements"].as_array().unwrap().len(), 23);
    assert!(
        db.claim_achievement(AccountId(2), CharId(1), "skiff".into())
            .await
            .is_err()
    );
    assert_ne!(a, b);
    let first = request(&app, path, &a, &key, 200).await?.body;
    let second = request(&app, path, &a, &key, 200).await?.body;
    assert_eq!(first["newly_claimed"], true);
    assert_eq!(second["newly_claimed"], false);
    assert_eq!(first["character"], second["character"]);
    assert_eq!(first["character"]["xp"], 20);
    assert_eq!(first["character"]["kamas"], 10);
    let list = request(&app, get, &a, &Value::Null, 200).await?.body;
    assert_eq!(list["points"], 10);
    assert_eq!(list["titles"], json!(["Skyfarer"]));
    Ok(())
}

fn complete(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::String(s) => !s.trim().is_empty() && s != "undefined",
        Value::Object(m) => m.values().all(complete),
        Value::Array(a) => a.iter().all(complete),
        _ => true,
    }
}

fn verify_drop(row: &Value, items: &[Value]) -> TestResult {
    assert!(complete(row), "{row}");
    let pct = row["percent"].as_f64().ok_or("missing numeric percent")?;
    assert!(pct.is_finite() && pct > 0. && pct <= 100.);
    let label = row["condition"].as_str().ok_or("condition")?;
    assert!(label.starts_with(char::is_uppercase) && !label.contains('_'));
    if let Some(bp) = row["chance_bp"].as_u64() {
        assert_eq!(pct, f64::from(u16::try_from(bp)?) / 100.);
        assert_eq!(
            label,
            match (bp, row["mode"].as_str()) {
                (200, _) => "Tier 3 Unowned",
                (_, Some("replay" | "room")) => "Final Chest",
                (_, Some("lesson")) => "First Victory",
                _ => "Victory",
            }
        );
    }
    let ids = ["rotation", "pick_one"]
        .into_iter()
        .flat_map(|key| row[key].as_array().into_iter().flatten())
        .chain(
            row["items"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|r| &r["id"]),
        )
        .chain(row.get("item_id"))
        .chain(row.get("fallback"));
    for id in ids {
        assert!(
            items
                .iter()
                .any(|i| i["id"] == *id && i["name"].is_string() && i["rarity"].is_string()),
            "unknown drop {id}"
        );
    }
    Ok(())
}

#[tokio::test]
async fn encyclopedia_contract_covers_every_portrait_spell_pack_and_drop() -> TestResult {
    let guide = request(
        &crate::routes(),
        "GET /api/encyclopedia",
        "",
        &Value::Null,
        200,
    )
    .await?
    .body;
    let monsters = guide["monsters"].as_array().ok_or("monsters")?;
    let items = guide["items"].as_array().ok_or("items")?;
    let portraits: Value = serde_json::from_str(include_str!(
        "../../../../../assets/runtime/monster_portraits_meta.json"
    ))?;
    assert_eq!(monsters.len(), 22);
    for item in items {
        assert!(
            item["desc"].as_str().is_some_and(|d| d.len() > 12),
            "{item}"
        );
    }
    let sources = guide["equipment_sources"].as_array().ok_or("sources")?;
    assert_eq!(sources.len(), server_db::SOURCES.len());
    for row in sources {
        verify_drop(row, items)?;
        let kind = row["kind"].as_u64().ok_or("kind")?;
        assert!(
            monsters[usize::try_from(kind)?]["drops"]
                .as_array()
                .ok_or("drops")?
                .contains(row)
        );
    }
    for (id, m) in monsters.iter().enumerate() {
        assert_eq!(m["id"], id);
        assert!(complete(m), "{m}");
        assert_eq!(
            portraits[id.to_string()]["is_archmonster"],
            m["is_archmonster"]
        );
        // Kind 11 is a boss too. No client may guess from one number again.
        assert_eq!(m["is_boss"], id == 11 || id == 12);
        assert_ne!(m["drops"], json!([]), "{id} leaves nothing");
        for k in [
            "name",
            "ai_archetype",
            "zone_id",
            "family_id",
            "lore",
            "lore_blurb",
            "behavior_note",
        ] {
            assert!(m[k].is_string(), "{k}");
        }
        for k in ["kind", "audio_kind_id", "hp", "follower_hp"] {
            assert!(m[k].is_u64(), "{k}");
        }
        assert_eq!(m["level_range"].as_array().map(Vec::len), Some(2));
        for k in ["solar", "tide", "gale", "root"] {
            assert!(m["resists"][k].is_i64());
        }
        let spells = m["spells"].as_array().ok_or("spells")?;
        assert!(spells.len() >= 2);
        for spell in spells {
            for k in ["name", "element", "range", "effect", "effect_summary"] {
                assert!(spell[k].is_string(), "{k}");
            }
            assert!(spell["ap_cost"].is_u64() && spell["power"].is_u64());
            assert!(spell["is_boss_mechanic"].is_boolean());
            assert_eq!(spell["effect"], spell["effect_summary"]);
        }
        for row in m["drops"].as_array().ok_or("drops")? {
            verify_drop(row, items)?;
        }
    }
    verify_packs(&guide, monsters)
}

fn verify_packs(guide: &Value, monsters: &[Value]) -> TestResult {
    require_rows(
        guide,
        "zones",
        "id name level_range unlock_quest quest_id charted_only locked requires",
    )?;
    require_rows(guide, "districts", "id name zone_id level_range")?;
    require_rows(guide, "families", "id name zone_id lore")?;
    let packs = guide["packs"].as_array().ok_or("packs")?;
    // Island and dungeon encounters 6 through 18, then every mainland pack.
    assert_eq!(packs.len(), 13 + sim_core::ROAMING_MOBS.len());
    for (id, p) in packs.iter().enumerate() {
        assert_eq!(p["id"], id);
        if p["dungeon"] == true {
            require_rows(p, "members", "room pack_level")?;
        }
        require_rows(p, "members", "leader level kind name_key")?;
        for k in ["id", "level", "base_xp", "sunmarks"] {
            assert!(p[k].is_u64());
        }
        assert!(p["zone_id"].is_string());
        // Dungeons and the practice ring keep a fixed board. Patrols vary.
        let board = match id {
            6 => 1,
            14 | 15 => 3,
            16 => 7,
            _ => 0,
        };
        assert_eq!(p["board_id"], board, "{id}");
        assert!(
            p["members"]
                .as_array()
                .ok_or("members")?
                .iter()
                .all(|u| u["kind"].is_u64())
        );
        assert!(p["x_mm"].is_i64() && p["z_mm"].is_i64());
        let patrol = u8::try_from(id).ok().and_then(sim_core::mainland_mob);
        assert_eq!(p["one_time"], patrol.is_none(), "{id}");
        assert_eq!(p["max_stars"], if patrol.is_some() { 3 } else { 0 });
        if let Some(spec) = patrol {
            let zone = ["valdoria", "solmere", "aethelwood"][spec.region as usize];
            assert_eq!(p["zone_id"], zone, "{id}");
        }
    }
    for m in monsters {
        let eligible = |p: &Value| {
            if m["is_archmonster"] == true {
                return p["dungeon"] != true && p["members"][0]["kind"] == m["kind"];
            }
            p["members"]
                .as_array()
                .is_some_and(|units| units.iter().any(|u| u["kind"] == m["kind"]))
        };
        assert!(packs.iter().any(eligible), "no spawn for {}", m["name"]);
        for drop in m["drops"].as_array().ok_or("drops")? {
            for id in ["encounter_ids", "pack_ids"]
                .into_iter()
                .flat_map(|key| drop[key].as_array().into_iter().flatten())
            {
                assert!(
                    packs.iter().any(|p| p["id"] == *id && eligible(p)),
                    "invalid source {drop}"
                );
            }
        }
    }
    Ok(())
}

fn require_keys(value: &Value, keys: &str) {
    for key in keys.split_ascii_whitespace() {
        assert!(value.get(key).is_some(), "missing field {key}");
    }
}

fn require_rows(value: &Value, name: &str, keys: &str) -> TestResult {
    let rows = value[name].as_array().ok_or("missing array")?;
    assert!(!rows.is_empty(), "{name}");
    for row in rows {
        require_keys(row, keys);
    }
    Ok(())
}

#[tokio::test]
async fn hud_catalog_and_spell_contract() -> TestResult {
    let app = crate::routes();
    let catalog = request(&app, "GET /api/catalog", "", &Value::Null, 200)
        .await?
        .body;
    require_keys(
        &catalog,
        "professions slots rarities passives equipment_sets reward_policy",
    );
    require_rows(&catalog, "items", "id kind name rarity")?;
    require_rows(
        &catalog,
        "panoplies",
        "id name pieces choice_groups required_count thresholds",
    )?;
    require_rows(
        &catalog,
        "recipes",
        "id kamas_cost name_key region seal_cost stat_bonuses",
    )?;
    require_rows(&catalog, "workshops", "key station_id")?;
    require_rows(
        &catalog,
        "workshop_recipes",
        "recipe_id station_id profession_id minimum_level ingredients output xp hero_level requires_belfry_clear",
    )?;
    require_rows(
        &catalog,
        "dungeons",
        "id name level_range zone_id rooms tiers base_xp herbs rare_pool",
    )?;
    for dungeon in catalog["dungeons"].as_array().ok_or("dungeons")? {
        require_rows(
            dungeon,
            "tiers",
            "tier enemy_pct objective_pct reward_pct tokens",
        )?;
    }
    let book = request(&app, "GET /api/spells", "", &Value::Null, 200)
        .await?
        .body;
    require_keys(&book, "empty");
    require_rows(&book, "passives", "id name order summary unlock_level")?;
    require_rows(
        &book,
        "spells",
        "id name order summary unlock_level aim ap area branch casts_per_turn center cooldown effects element los lp max_range min_range mp",
    )?;
    Ok(())
}

#[tokio::test]
async fn hud_session_dungeon_and_profession_contract() -> TestResult {
    let app = app_with_db(DbReactor::in_memory()?);
    let auth = request(&app, GUEST, "", &Value::Null, 200)
        .await?
        .authorization()?;
    let account = request(&app, SESSION, &auth, &Value::Null, 200).await?.body;
    require_keys(
        &account,
        "session_token account_id is_guest username email preferred_realm active_char_id active_char_by_realm max_characters_per_realm",
    );
    require_rows(
        &account,
        "characters",
        "allocated_stats appearance_bytes char_id deck equipment equipment_bytes equipment_items equipment_sets gear_bonus inventory kamas last_drop_item legacy_access level milestones name offhand_locked processed_txs realm_id seals slots stat_bonuses stats unlocked_charms version worn xp",
    )?;
    let player = &account["characters"][0];
    require_keys(&player["deck"], "slots passive_id");
    require_keys(
        &player["stats"],
        "allocated ap combat_bonus damage_pct dodge gale_pct initiative level lock lp max_hp mp resist root_pct solar_pct tide_pct unspent_points",
    );
    require_keys(
        &player["gear_bonus"],
        "ap dodge elements lock mastery max_hp mp resist riders",
    );
    let jobs = request(
        &app,
        "GET /api/professions?character_id=1",
        &auth,
        &Value::Null,
        200,
    )
    .await?
    .body;
    require_keys(&jobs, "character_id");
    require_rows(&jobs, "professions", "profession_id level xp")?;
    let gate = request(
        &app,
        "GET /api/dungeons?character_id=1",
        &auth,
        &Value::Null,
        200,
    )
    .await?
    .body;
    require_keys(&gate, "character_id policy_version last_chest");
    require_rows(&gate, "dungeons", "mob story max_tier key keys")?;
    require_rows(&gate, "tiers", "tier name enemy_percent reward_percent")?;
    require_rows(&gate, "tonics", "code item heal stock")?;
    Ok(())
}
