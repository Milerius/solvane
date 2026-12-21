use super::support::{Fixture, Result};
use serde_json::json;
use std::fs;

const RELOAD: &str = "/api/dev/reload-content";
pub(super) const AMBIENT: &str = "dawnbreak_ambient.luau";

pub(super) fn scripted() -> Result<Fixture> {
    let dir = Fixture::new()?;
    let path = dir.0.join("data/scripts");
    fs::create_dir(&path)?;
    for name in [AMBIENT, "belfry_boss_cues.luau"] {
        let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../data/scripts")
            .join(name);
        fs::copy(file, path.join(name))?;
    }
    Ok(dir)
}

#[tokio::test]
async fn reload_rejects_broken_or_forbidden_code_and_replaces_only_a_valid_pair() -> Result {
    let fixture = scripted()?;
    let app = fixture.start(false)?;
    let path = fixture.0.join("data/scripts").join(AMBIENT);
    let initial = app.json("/health", "", None).await?;
    assert_eq!(initial["luau_enabled"], true);
    let watchdog = initial["luau_watchdog_us"].as_u64().ok_or("no probe")?;
    let latency = initial["luau_p50_us"].as_u64().ok_or("no invocation")?;
    let last = initial["luau_last_us"].as_u64().ok_or("no last sample")?;
    assert!((2000..=5000).contains(&watchdog));
    assert!(latency < 1000, "hook p50 {latency} us");
    assert!(last < 5000);
    assert_eq!(initial["luau_calls"], 12);
    let prior = app.json("/api/spells", "", None).await?;
    for body in [
        "if ctx.crowd == 0 then return { bark = } end",
        "while true do end",
        "if ctx.crowd == 2 then os.exit() end",
        "return io.open('file')",
        "return { bark = string.rep('a',5000000) }",
        "ctx.crowd = 1",
        "if ctx.cycle == 2 then return { bark = 3 } end return { bark = 1 }",
    ] {
        fs::write(
            &path,
            format!("--!strict\nreturn function(ctx)\n{body}\nend\n"),
        )?;
        assert_eq!(
            app.http(RELOAD, "", Some(json!({}))).await?.status(),
            422,
            "{body}"
        );
        assert_eq!(app.json("/api/spells", "", None).await?, prior);
        assert_eq!(app.json("/health", "", None).await?["luau_enabled"], true);
    }
    fs::write(
        &path,
        "--!strict\nreturn function(ctx) return { bark = 2 } end\n",
    )?;
    let receipt = app.json(RELOAD, "", Some(json!({}))).await?;
    assert!(
        receipt["loaded_files"]
            .as_array()
            .is_some_and(|v| v.iter().any(|f| f == AMBIENT))
    );
    let updated = app.json("/api/spells", "", None).await?;
    assert_ne!(updated["content_id"], prior["content_id"]);
    assert_eq!(
        updated["content_version"],
        prior["content_version"].as_u64().ok_or("no generation")? + 1
    );
    println!(
        "Luau process startup infinite loop caught in {watchdog} us, 12 end-to-end hooks p50 {latency} us, last {last} us, 7 rejected bundles preserved the prior digest"
    );
    drop(app);
    let boot = fixture.start(false)?;
    assert_eq!(boot.json("/api/spells", "", None).await?, updated);
    Ok(())
}

#[cfg(unix)]
#[tokio::test]
async fn frozen_worker_is_killed_and_the_room_keeps_serving_the_native_snapshot() -> Result {
    use std::{process::Command, time::Instant};
    let fixture = scripted()?;
    let app = fixture.start(false)?;
    let child = Command::new("pgrep")
        .args(["-P", &app.child.id().to_string()])
        .output()?;
    assert!(child.status.success());
    let pid = std::str::from_utf8(&child.stdout)?.trim().parse::<u32>()?;
    let signal = |flag: &str| Command::new("kill").args([flag, &pid.to_string()]).output();
    let before = app.json("/api/spells", "", None).await?;
    assert!(signal("-STOP")?.status.success());
    let path = fixture.0.join("data/scripts").join(AMBIENT);
    fs::write(
        &path,
        "--!strict\nreturn function(ctx) return { bark = 0 } end\n",
    )?;
    let now = Instant::now();
    assert_eq!(app.http(RELOAD, "", Some(json!({}))).await?.status(), 422);
    println!(
        "Supervised stopped child, rejection including HTTP and catalog build in {} us",
        now.elapsed().as_micros()
    );
    let health = app.json("/health", "", None).await?;
    assert_eq!(health["luau_enabled"], false);
    assert_eq!(health["luau_faults"], 1);
    assert_eq!(app.json("/api/spells", "", None).await?, before);
    let mut socket = app.socket(&app.guest().await?).await?;
    super::support::join(&mut socket).await?;
    assert!(!signal("-0")?.status.success());
    Ok(())
}

#[tokio::test]
async fn broken_edit_survives_a_restart_without_replacing_the_committed_program() -> Result {
    let fixture = scripted()?;
    let app = fixture.start(false)?;
    let path = fixture.0.join("data/scripts").join(AMBIENT);
    let initial = app.json("/api/spells", "", None).await?;
    fs::write(
        &path,
        "--!strict\nreturn function(ctx) while true do end end",
    )?;
    assert_eq!(app.http(RELOAD, "", Some(json!({}))).await?.status(), 422);
    drop(app);
    let boot = fixture.start(false)?;
    assert_eq!(boot.json("/api/spells", "", None).await?, initial);
    let health = boot.json("/health", "", None).await?;
    assert_eq!(health["luau_enabled"], true);
    assert_eq!(health["luau_calls"], 12);
    fs::write(
        &path,
        "--!strict\nreturn function(ctx) return { bark = 1 } end\n",
    )?;
    let new = boot.json(RELOAD, "", Some(json!({}))).await?;
    assert_eq!(new["content_version"], 2);
    Ok(())
}

#[tokio::test]
async fn native_kill_switch_bypasses_scripts_and_keeps_table_reload_and_join_available() -> Result {
    let fixture = scripted()?;
    let root = fixture.0.join("data/scripts");
    fs::write(root.join(AMBIENT), "invalid")?;
    fs::write(root.join("unknown.luau"), "invalid")?;
    let app = fixture.start_with(false, &[("SOLVANE_LUAU", "off")])?;
    let health = app.json("/health", "", None).await?;
    assert_eq!(health["luau_enabled"], false);
    assert_eq!(health["luau_calls"], 0);
    let receipt = app.json(RELOAD, "", Some(json!({}))).await?;
    assert_eq!(receipt["loaded_files"].as_array().map(Vec::len), Some(3));
    let mut socket = app.socket(&app.guest().await?).await?;
    super::support::join(&mut socket).await?;
    Ok(())
}
