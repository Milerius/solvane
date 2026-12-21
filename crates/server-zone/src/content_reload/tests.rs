use super::*;
use std::fs;

pub(super) fn valid_files() -> [String; 3] {
    watcher::read(&ContentStore::fixture().path).unwrap()
}

fn changed(files: &[String; 3], i: usize, old: &str, new: &str) -> [String; 3] {
    let mut result = files.clone();
    result[i] = result[i].replacen(old, new, 1);
    assert_ne!(files[i], result[i], "test fixture did not exercise {old}");
    result
}

pub(super) struct Scratch(pub(super) PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(super) fn isolated() -> Scratch {
    use std::sync::atomic::{AtomicU64, Ordering};
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!(
        "solvane-content-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&path).unwrap();
    let scratch = Scratch(path);
    for (name, file) in FILES.into_iter().zip(valid_files()) {
        fs::write(scratch.0.join(name), file).unwrap();
    }
    scratch
}

#[tokio::test]
async fn manual_activation_reports_busy_invalid_and_unavailable_without_swapping()
-> std::result::Result<(), Box<dyn std::error::Error>> {
    let scratch = isolated();
    let mut auth = crate::auth_http::Auth::in_memory();
    let db = auth.accounts.db.clone();
    let store = ContentStore::open_at(&db, scratch.0.clone(), false).await?;
    auth.accounts.content = store.clone();
    let state = State(Arc::new(auth));
    let first = store.current();
    let writer = store.manual.lock().await;
    assert_eq!(
        reload(state.clone()).await.unwrap_err(),
        (StatusCode::CONFLICT, "reload in progress")
    );
    drop(writer);
    let spells = scratch.0.join(FILES[0]);
    fs::write(&spells, "invalid header")?;
    assert_eq!(
        reload(state.clone()).await.unwrap_err(),
        (StatusCode::UNPROCESSABLE_ENTITY, "invalid spells.toml")
    );
    fs::write(spells, &valid_files()[0])?;
    db.close().await?;
    assert_eq!(
        reload(state).await.unwrap_err(),
        (StatusCode::SERVICE_UNAVAILABLE, "archive unavailable")
    );
    assert!(Arc::ptr_eq(&first, &store.current()));
    Ok(())
}

#[test]
fn three_tables_round_trip_every_rule_and_public_contract() {
    let files = valid_files();
    let mut spells: Spells = toml::from_str(&files[0]).unwrap();
    let rows = spells.lower().unwrap();
    for (id, row) in (32..104).zip(&rows) {
        assert_eq!(sim_core::spell_rule(id), Some(row));
    }
    let snapshot = ContentSnapshot::build(&files, 7, true).unwrap();
    assert!(snapshot.rules.parity());
    let book: Value = serde_json::from_slice(&snapshot.book).unwrap();
    let guide: Value = serde_json::from_slice(&snapshot.guide).unwrap();
    assert_eq!(guide["content_id"], book["content_id"]);
    assert_eq!(guide["content_version"], 7);
    assert_eq!(book["spells"].as_array().unwrap().len(), 72);
    assert_eq!(book["passives"].as_array().unwrap().len(), 12);
    let (baseline, catalog) = crate::auth_http::base_guide();
    let cached: Value = serde_json::from_slice(&snapshot.catalog).unwrap();
    for (key, value) in catalog.as_object().unwrap() {
        assert_eq!(cached[key], *value, "catalog divergence in {key}");
    }
    for (key, value) in baseline.as_object().unwrap() {
        assert_eq!(guide[key], *value, "divergence in {key}");
    }
    let comments = changed(&files, 0, "schema = 1", "schema = 1 # author notes");
    let next = ContentSnapshot::build(&comments, 8, true).unwrap();
    assert_eq!(next.rules.digest(), snapshot.rules.digest());
    assert_ne!(next.source, snapshot.source);
}

#[tokio::test]
async fn inconsistent_inputs_worker_cancellation_and_unserializable_values_fail_closed() {
    let scratch = isolated();
    let files = valid_files();
    let original = ContentSnapshot::build(&files, 1, false).unwrap();
    original.verify_source(&scratch.0).unwrap();
    let edited = changed(&files, 0, "Cinder Bell", "Summer Bell");
    fs::write(scratch.0.join(FILES[0]), &edited[0]).unwrap();
    assert_eq!(
        original.verify_source(&scratch.0),
        Err("content changed during validation")
    );
    let malformed = std::collections::BTreeMap::from([((1, 2), true)]);
    assert_eq!(json_bytes(&malformed), Err("invalid content"));
    for (old, new) in [
        ("id = 32", "id = 0"),
        ("order_index = 0", "order_index = 255"),
    ] {
        let bad = changed(&files, 0, old, new);
        let book: Spells = toml::from_str(&bad[0]).unwrap();
        assert!(book.catalog(&original.rules).is_err());
    }
    let task = tokio::spawn(std::future::pending::<Result<()>>());
    task.abort();
    assert_eq!(worker(task).await, Err("reload worker failed"));
}

#[test]
fn validation_rejects_bad_schema_effects_rosters_and_rewards() {
    let files = valid_files();
    for (index, old, new) in [
        (0, "schema = 1", "schema = 2"),
        (0, "revision = 1", "revision = 0"),
        (0, "id = 32", "id = 33"),
        (0, "id = 32", ""),
        (0, "ap = 2", "ap = 0"),
        (0, "lp = 0", "lp = 7"),
        (0, "range = [1, 4]", "range = [6, 4]"),
        (0, "range = [1, 4]", "range = [0, 0]"),
        (0, "range = [1, 4]", "range = [1, 13]"),
        (0, "Cinder Bell", "<b>bad</b>"),
        (0, "Solar", "Entropy"),
        (0, "Burned", "Missing"),
        (0, "Damage", "Heal"),
        (0, "amount = 20", "amount = 101"),
        (0, "target = \"recipient\"", "target = \"other\""),
        (0, "unlock_slot = 0", "unlock_slot = 255"),
        (0, "amount = 20", "amount = 20, flag = \"Wet\""),
        (0, "amount = 20", "amount = 20, typo = 1"),
        (0, "order_index = 0", "order_index = 5"),
        (1, "revision = 1", "revision = 2"),
        (1, "id = 0", "id = 1"),
        (1, "level_range = [15, 25]", "level_range = [0, 201]"),
        (1, "drop_ids = [5]", "drop_ids = [11]"),
        (1, "power = 18", "power = 19"),
        (2, "mat_tally_brass", "not_an_item"),
        (2, "id = 1\n", "id = 2\n"),
        (2, "qty = 1", "qty = -1"),
        (2, "percent = 100.0", "percent = -1.0"),
        (2, "percent = 100.0", "percent = nan"),
        (2, "percent = 100.0", "percent = 99.999"),
        (2, "chance_bp = 10000", "chance_bp = 10001"),
        (2, "chance_bp = 10000", "chance_bp = 0"),
        (2, "no_drop_bp = 0", "no_drop_bp = 65535"),
    ] {
        let bad = changed(&files, index, old, new);
        assert!(
            ContentSnapshot::build(&bad, 2, false).is_err(),
            "accepted {new}"
        );
    }
    for i in 0..3 {
        let mut bad = files.clone();
        bad[i].truncate(bad[i].rfind("[[").unwrap());
        assert!(ContentSnapshot::build(&bad, 2, false).is_err());
    }
}

#[test]
fn source_and_spell_counts_are_strict_during_build_and_recovery() {
    let files = valid_files();
    let mut broken = files.clone();
    let first = broken[1]
        .lines()
        .find(|line| line.contains("Bell Bite"))
        .unwrap()
        .to_owned();
    broken[1] = broken[1].replacen(&first, "", 1);
    assert!(matches!(
        ContentSnapshot::build(&broken, 2, false),
        Err("wrong monster spell count")
    ));
    assert_eq!(
        bestiary::rates(&json!({"equipment_sources":[]})),
        Err("invalid source count")
    );
    let (mut guide, _) = crate::auth_http::base_guide();
    for invalid in [json!(0), json!(-1), json!(10_001), json!(0.1), Value::Null] {
        guide["equipment_sources"][0]["chance_bp"] = invalid;
        assert_eq!(bestiary::rates(&guide), Err("invalid drop probability"));
    }
}

#[tokio::test]
async fn bounded_reload_publishes_once_and_preserves_exact_old_handle_on_failure() {
    let scratch = isolated();
    let db = DbReactor::in_memory().unwrap();
    let store = ContentStore::open_at(&db, scratch.0.clone(), false)
        .await
        .unwrap();
    let spells = scratch.0.join(FILES[0]);
    assert!(
        store
            .reload(&db, Some(store.current().source))
            .await
            .unwrap()
            .is_none()
    );
    let before = store.current();
    let writer = store.manual.lock().await;
    assert!(store.reload(&db, None).await.is_err());
    drop(writer);
    let files = valid_files();
    let tuned = changed(&files, 0, "amount = 20", "amount = 26");
    assert!(ContentSnapshot::build(&tuned, 1, true).is_err());
    fs::write(&spells, &tuned[0]).unwrap();
    let receipt = store.reload(&db, None).await.unwrap().unwrap();
    assert_eq!(receipt.content_version, 2);
    assert!(receipt.reload_ms < 5.0, "{receipt:?}");
    let after = store.current();
    assert_ne!(before.rules.digest(), after.rules.digest());
    let spell = sim_core::way_spell(32).unwrap();
    assert_eq!(before.rules.tune(spell).damage, 20);
    assert_eq!(after.rules.tune(spell).damage, 26);
    for broken in [b"[[broken".to_vec(), vec![0xff], vec![0; 262_145]] {
        fs::write(&spells, broken).unwrap();
        assert!(store.reload(&db, None).await.is_err());
        assert!(Arc::ptr_eq(&after, &store.current()));
    }
    fs::remove_file(spells).unwrap();
    assert!(store.reload(&db, None).await.is_err());
    assert!(Arc::ptr_eq(&after, &store.current()));
}

#[tokio::test]
async fn manual_validation_waits_for_watcher_and_bounds_concurrent_requests() {
    let scratch = isolated();
    let db = DbReactor::in_memory().unwrap();
    let store = ContentStore::open_at(&db, scratch.0.clone(), false)
        .await
        .unwrap();
    let before = store.current();
    let watcher = store.writer.lock().await;
    let first = store.reload(&db, None);
    tokio::pin!(first);
    tokio::select! {
        biased;
        result = &mut first => panic!("unexpected early result {result:?}"),
        () = std::future::ready(()) => {}
    }
    assert_eq!(
        store.reload(&db, None).await.unwrap_err(),
        "reload in progress"
    );
    fs::remove_file(scratch.0.join(FILES[1])).unwrap();
    drop(watcher);
    assert_eq!(first.await.unwrap_err(), "missing content table");
    assert!(Arc::ptr_eq(&before, &store.current()));
}

#[test]
fn publication_p99_under_five_ms_with_live_readers() {
    let store = ContentStore::fixture();
    let a = store.current();
    let b = Arc::new(ContentSnapshot::build(&valid_files(), 2, false).unwrap());
    std::thread::scope(|scope| {
        let reader = scope.spawn(|| {
            for _ in 0..10_000 {
                let v = store.current();
                assert!(matches!(v.rules.version(), 1 | 2));
            }
        });
        let mut times = (0..10_000)
            .map(|i| store.publish(if i % 2 == 0 { b.clone() } else { a.clone() }))
            .collect::<Vec<_>>();
        reader.join().unwrap();
        times.sort_by(f64::total_cmp);
        eprintln!("10,000 ArcSwap publications p99 = {:.6} ms", times[9899]);
        assert!(times[9899] < 5.0);
    });
}

#[tokio::test]
async fn restart_reuses_identical_activation_and_validates_the_original_rules_after_rollback()
-> std::result::Result<(), Box<dyn std::error::Error>> {
    let scratch = isolated();
    let db = DbReactor::open(scratch.0.join("archive.db"), None)?;
    let open = || ContentStore::open_at(&db, scratch.0.clone(), false);
    let first = open().await?.current();
    assert_eq!(first.rules.version(), 1);
    let files = valid_files();
    let tuned = changed(&files, 0, "amount = 20", "amount = 26");
    let path = scratch.0.join(FILES[0]);
    fs::write(&path, &tuned[0])?;
    let next = open().await?.current();
    assert_eq!(next.rules.version(), 2);
    assert_eq!(open().await?.current().rules, next.rules);
    fs::write(path, &files[0])?;
    let store = open().await?;
    assert_eq!(store.current().rules.version(), 3);
    assert_eq!(store.current().rules.digest(), first.rules.digest());
    store.verify_pin(&db, &first.rules).await?;
    store.verify_pin(&db, &next.rules).await?;
    store.verify_pin(&db, &BattleRules::default()).await?;
    let mut fake = serde_json::to_value(&next.rules)?;
    fake["changes"] = json!([]);
    let corrupt = serde_json::from_value(fake.clone())?;
    assert_eq!(
        store.verify_pin(&db, &corrupt).await,
        Err("invalid content archive")
    );
    fake["version"] = json!(999);
    let unknown = serde_json::from_value(fake)?;
    assert_eq!(
        store.verify_pin(&db, &unknown).await,
        Err("archive unavailable")
    );
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn failed_sqlite_activation_never_swaps_and_corrupt_history_fails_closed()
-> std::result::Result<(), Box<dyn std::error::Error>> {
    let scratch = isolated();
    let path = scratch.0.join("history.db");
    let db = DbReactor::open(path.clone(), None)?;
    let store = ContentStore::open_at(&db, scratch.0.clone(), false).await?;
    let before = store.current();
    let conn = rusqlite::Connection::open(path)?;
    conn.execute_batch(
        "CREATE TRIGGER stop_publish BEFORE INSERT ON content_versions
        BEGIN SELECT RAISE(ABORT,'test full disk'); END;",
    )?;
    let files = valid_files();
    let changed = changed(&files, 0, "Cinder Bell", "End Bell");
    fs::write(scratch.0.join(FILES[0]), &changed[0])?;
    assert!(store.reload(&db, Some([0; 32])).await?.is_none());
    assert_eq!(
        store.reload(&db, None).await.unwrap_err(),
        "archive unavailable"
    );
    assert!(Arc::ptr_eq(&before, &store.current()));
    let n: i64 = conn.query_row("SELECT count(*) FROM content_archives", [], |r| r.get(0))?;
    assert_eq!(n, 1);
    conn.execute_batch("DROP TRIGGER stop_publish")?;
    let release = store
        .reload(&db, Some(fingerprint(&changed)))
        .await?
        .ok_or("missing release")?;
    assert_eq!(release.content_version, 2);
    conn.execute("UPDATE content_archives SET canonical=x'00'", [])?;
    assert_eq!(
        store.verify_pin(&db, &before.rules).await,
        Err("invalid content archive")
    );
    assert!(matches!(
        ContentStore::open_at(&db, scratch.0.clone(), false).await,
        Err("invalid content archive")
    ));
    conn.execute(
        "UPDATE content_archives SET canonical=CAST('[\"future\",1,[],{},{}]' AS BLOB)",
        [],
    )?;
    assert_eq!(
        store.verify_pin(&db, &before.rules).await,
        Err("invalid content archive")
    );
    conn.execute_batch("PRAGMA foreign_keys=OFF; DELETE FROM content_archives;")?;
    assert!(matches!(
        ContentStore::open_at(&db, scratch.0.clone(), false).await,
        Err("archive unavailable")
    ));
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn archived_encounters_recover_their_original_cosmetic_scripts_after_reload()
-> std::result::Result<(), Box<dyn std::error::Error>> {
    use crate::luau_host::{Input, LEGACY_ABI};
    use std::collections::BTreeMap;
    let db = DbReactor::in_memory()?;
    let path = ContentStore::fixture().path.clone();
    let files = valid_files();
    let sources = Sources::read(&path)?;
    let hashes = BTreeMap::from([
        ("act1_quests_and_npcs.luau".to_owned(), [3; 32]),
        ("dawnbreak_ambient.luau".to_owned(), [1; 32]),
        ("belfry_boss_cues.luau".to_owned(), [2; 32]),
        ("flavor_and_challenges.luau".to_owned(), [4; 32]),
    ]);
    let prior = ContentSnapshot::bundle(&files, 1, false, &sources, sources.bind(hashes)?)?;
    prior.persist(&db).await?;
    let fresh = Arc::new(ContentSnapshot::build(&files, 2, false)?);
    fresh.persist(&db).await?;
    let store = ContentStore::new(path, fresh, Host::default());
    let cue = Input::Belfry { from: 1, to: 2 };
    assert!(store.current().scripts.get(cue).is_none());
    let (_, scripts) = store.recover_pin(&db, &prior.rules).await?;
    assert_eq!(scripts.get(cue), prior.scripts.get(cue));
    assert_eq!(scripts.get(cue).ok_or("lost prior artifact")?.1, [2; 32]);
    // A run saved by the previous release keeps its rules and native cues. Any
    // other script ABI is still refused.
    let rows = toml::from_str::<Spells>(&files[0])?.lower()?;
    let text = std::str::from_utf8(&prior.canonical)?;
    for (version, abi, readable) in [(3, LEGACY_ABI, true), (4, "future-9", false)] {
        let bytes = text.replace(ABI, abi).into_bytes();
        let pin = BattleRules::compile(version, sha256(&bytes), &rows)?;
        db.record_content(version, pin.digest(), bytes).await?;
        let recovered = store.recover_pin(&db, &pin).await;
        assert_eq!(recovered.is_ok(), readable, "{abi}");
        assert!(recovered.is_err() || recovered?.1.get(cue).is_none());
    }
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn content_publication_swaps_all_http_tags_together_after_validation()
-> std::result::Result<(), Box<dyn std::error::Error>> {
    use crate::auth_http::tests::wire;
    let scratch = isolated();
    let mut auth = crate::auth_http::Auth::in_memory();
    let db = auth.accounts.db.clone();
    let store = ContentStore::open_at(&db, scratch.0.clone(), false).await?;
    auth.accounts.content = store.clone();
    let app = crate::routes_with_auth(Arc::new(auth));
    let mut versions = Vec::new();
    for path in [
        "GET /api/encyclopedia",
        "GET /api/spells",
        "GET /api/catalog",
    ] {
        let first = wire(&app, path, "", &Value::Null, 200).await?;
        let json: Value = serde_json::from_slice(&first.body)?;
        assert_eq!(json["content_version"], 1);
        versions.push((path, format!("If-None-Match: {}\r\n", first.tag())));
    }
    let spells = scratch.0.join(FILES[0]);
    fs::write(&spells, "invalid header")?;
    assert!(store.reload(&db, None).await.is_err());
    for (path, tag) in &versions {
        let reply = wire(&app, path, tag, &Value::Null, 304).await?;
        assert_eq!(reply.body, [] as [u8; 0]);
    }
    fs::write(spells, &valid_files()[0])?;
    assert!(store.reload(&db, None).await?.is_some());
    for (path, tag) in &versions {
        let next = wire(&app, path, tag, &Value::Null, 200).await?;
        let json: Value = serde_json::from_slice(&next.body)?;
        assert_eq!(json["content_version"], 2);
        let fresh = format!("If-None-Match: {}\r\n", next.tag());
        assert_ne!(&fresh, tag);
        let same = wire(&app, path, &fresh, &Value::Null, 304).await?;
        assert_eq!(same.tag(), next.tag());
    }
    Ok(())
}
