use super::support::{Fixture, Result, Server};
use serde_json::{Value, json};
use std::fs;
use std::time::Duration;

const RELOAD: &str = "/api/dev/reload-content";
const SPELLS: &str = "/api/spells";
const GUIDE: &str = "/api/encyclopedia";

fn edit(root: &Fixture, file: &str, old: &str, new: &str) -> Result {
    let path = root.0.join("data/content").join(file);
    let current = fs::read_to_string(&path)?;
    assert!(current.contains(old));
    let next = current.replacen(old, new, 1);
    fs::write(&path, next)?;
    Ok(())
}

async fn version(server: &Server) -> Result<u64> {
    Ok(server.json("/health", "", None).await?["content_version"]
        .as_u64()
        .ok_or("no content version")?)
}

async fn reload(server: &Server) -> Result<Value> {
    let result = server.json(RELOAD, "", Some(json!({}))).await?;
    assert_eq!(
        result["loaded_files"],
        json!(["spells.toml", "monsters.toml", "drops.toml"])
    );
    assert!(result["reload_ms"].as_f64().ok_or("no reload time")? < 5.0);
    assert!(result["build_ms"].is_number());
    Ok(result)
}

#[tokio::test]
async fn dev_reload_updates_all_public_projections_while_invalid_edits_keep_the_old_snapshot()
-> Result {
    let fixture = Fixture::new()?;
    let app = fixture.start(false)?;
    let v = version(&app).await?;
    edit(&fixture, "spells.toml", "Cinder Bell", "Summer Bell")?;
    edit(&fixture, "monsters.toml", "Bell-Hound", "Copper Hound")?;
    edit(
        &fixture,
        "drops.toml",
        "chance_bp = 200\npercent = 2.0\nno_drop_bp = 9800",
        "chance_bp = 125\npercent = 1.25\nno_drop_bp = 9875",
    )?;
    let receipt = reload(&app).await?;
    let active = version(&app).await?;
    assert!(active > v);
    assert_eq!(receipt["content_version"], active);
    let guide = app.json(GUIDE, "", None).await?;
    let book = app.json(SPELLS, "", None).await?;
    assert_eq!(guide["content_version"], active);
    assert_eq!(guide["content_id"], book["content_id"]);
    assert_eq!(book["spells"][0]["name"], "Summer Bell");
    assert_eq!(guide["monsters"][0]["name"], "Copper Hound");
    assert_eq!(guide["monsters"][12]["drops"][2]["percent"], 1.25);
    assert_eq!(guide["equipment_sources"][10]["chance_bp"], 125);
    let catalog = app.json("/api/catalog", "", None).await?;
    assert_eq!(catalog["content_id"], guide["content_id"]);
    assert_eq!(catalog["content_version"], active);
    assert_eq!(catalog["reward_policy"], guide["reward_policy"]);
    assert_eq!(catalog["reward_policy"]["heart_chance_bp"], 125);
    edit(&fixture, "drops.toml", "mat_tally_brass", "missing_item")?;
    assert_eq!(app.http(RELOAD, "", Some(json!({}))).await?.status(), 422);
    assert_eq!(version(&app).await?, active);
    assert_eq!(app.json(GUIDE, "", None).await?, guide);
    assert_eq!(app.json("/api/catalog", "", None).await?, catalog);
    fs::write(fixture.0.join("data/content/spells.toml"), "[[malformed")?;
    assert_eq!(app.http(RELOAD, "", Some(json!({}))).await?.status(), 422);
    assert_eq!(app.json(SPELLS, "", None).await?, book);
    Ok(())
}

#[tokio::test]
async fn watcher_debounces_atomic_file_replacement_and_recovers_after_invalid_content() -> Result {
    let fixture = Fixture::new()?;
    let app = fixture.start(false)?;
    let root = fixture.0.join("data/content");
    let path = root.join("spells.toml");
    let valid = fs::read_to_string(&path)?;
    let first = version(&app).await?;
    fs::write(&path, "[[malformed")?;
    let mut timer = tokio::time::interval(Duration::from_millis(100));
    for _ in 0..8 {
        timer.tick().await;
        assert_eq!(version(&app).await?, first);
    }
    let scratch = root.join("edited");
    fs::write(&scratch, valid.replace("Stone Vow", "Granite Vow"))?;
    fs::rename(scratch, path)?;
    tokio::time::timeout(Duration::from_secs(5), async {
        while version(&app).await? == first {
            timer.tick().await;
        }
        Ok::<_, Box<dyn std::error::Error>>(())
    })
    .await??;
    assert_eq!(
        app.json(SPELLS, "", None).await?["spells"][1]["name"],
        "Granite Vow"
    );
    assert_eq!(version(&app).await?, first + 1);
    Ok(())
}

#[tokio::test]
async fn production_disables_manual_and_background_reload_and_rejects_prediction_skew() -> Result {
    let fixture = Fixture::new()?;
    let app = fixture.start(true)?;
    let before = app.json(SPELLS, "", None).await?;
    edit(&fixture, "spells.toml", "Stone Vow", "Granite Vow")?;
    assert_eq!(app.http(RELOAD, "", Some(json!({}))).await?.status(), 403);
    tokio::time::interval_at(
        tokio::time::Instant::now() + Duration::from_secs(1),
        Duration::from_secs(1),
    )
    .tick()
    .await;
    assert_eq!(app.json(SPELLS, "", None).await?, before);
    drop(app);
    edit(&fixture, "spells.toml", "amount = 20", "amount = 30")?;
    let mut bad = fixture.command();
    let result = bad
        .env("SOLVANE_ENV", "prod")
        .env("SESSION_SECRET", "pXh73C4GaEv0VIFzD8PjSy7LOrx2KVJai1U6u9b")
        .env("BIND_ADDR", "not-a-listener")
        .output()?;
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("protocol v13"));
    Ok(())
}

#[cfg(unix)]
#[tokio::test]
async fn active_battle_pins_content_across_reload_and_restart_and_next_placement_advances() -> Result
{
    use super::{
        drain::{next_battle, placement, signal},
        support::{join, send},
    };
    use proto::{WorldClientIntent as Intent, WorldServerEnvelope as Frame};
    let fixture = Fixture::new()?;
    let mut app = fixture.start(false)?;
    let first = version(&app).await?;
    let (token, mut socket) = placement(&fixture, &app).await?;
    send(&mut socket, 3, Intent::CombatReady).await?;
    let turn = next_battle(&mut socket).await?;
    edit(&fixture, "spells.toml", "amount = 20", "amount = 31")?;
    edit(
        &fixture,
        "drops.toml",
        "chance_bp = 10000\npercent = 100.0\nno_drop_bp = 0",
        "chance_bp = 13\npercent = 0.13\nno_drop_bp = 9987",
    )?;
    let receipt = reload(&app).await?;
    let book = app.json(SPELLS, "", None).await?;
    assert_eq!(book["spells"][0]["effects"][0], "Damage(31)");
    assert_ne!(receipt["content_version"], first);
    signal(&mut app, &mut socket, "-TERM").await?;
    let db = server_db::DbReactor::open(fixture.0.join("test.db"), None)?;
    let (row, _) = db.active_battles().await?.pop().ok_or("no save")?;
    let (_, saved): (u16, sim_core::EncounterCheckpoint) = serde_json::from_str(&row.checkpoint)?;
    assert_eq!(saved.battle().content_version(), first);
    let terms = db.battle_terms(row.key).await?.ok_or("lost drop terms")?;
    assert_eq!((terms.version, terms.rates[0]), (first, 10_000));
    let spell = sim_core::way_spell(32).ok_or("spell")?;
    assert_eq!(saved.battle().rules().tune(spell).damage, 20);
    db.close().await?;

    let app = fixture.start(false)?;
    assert_eq!(version(&app).await?, receipt["content_version"]);
    let mut socket = app.socket(&token).await?;
    let Frame::Welcome {
        battle: Some(b), ..
    } = join(&mut socket).await?
    else {
        return Err("lost fight".into());
    };
    assert_eq!(b.battle_id, turn.battle_id);
    let current = reload(&app).await?;
    send(&mut socket, 2, Intent::CombatRetreat).await?;
    send(&mut socket, 3, Intent::ChallengeMob(0)).await?;
    let fresh = next_battle(&mut socket).await?;
    assert_ne!(fresh.battle_id, turn.battle_id);
    let db = server_db::DbReactor::open(fixture.0.join("test.db"), None)?;
    let (row, _) = db.active_battles().await?.pop().ok_or("no save")?;
    let (_, new): (u16, sim_core::EncounterCheckpoint) = serde_json::from_str(&row.checkpoint)?;
    assert_eq!(current["content_version"], new.battle().content_version());
    let terms = db.battle_terms(row.key).await?.ok_or("lost drop terms")?;
    assert_eq!(
        (terms.version, terms.rates[0]),
        (new.battle().content_version(), 13)
    );
    assert_eq!(new.battle().rules().tune(spell).damage, 31);
    assert_ne!(
        new.battle().rules().digest(),
        saved.battle().rules().digest()
    );
    db.close().await?;
    Ok(())
}
