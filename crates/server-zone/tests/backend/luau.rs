use super::support::{Fixture, Result};
use serde_json::{Value, json};
use std::{fs, path::Path};

const MODULES: [&str; 4] = [
    "act1_quests_and_npcs.luau",
    "belfry_boss_cues.luau",
    AMBIENT,
    "flavor_and_challenges.luau",
];
const RELOAD: &str = "/api/dev/reload-content";
pub(super) const AMBIENT: &str = "dawnbreak_ambient.luau";

pub(super) fn scripted() -> Result<Fixture> {
    let dir = Fixture::new()?;
    let path = dir.0.join("data/scripts");
    fs::create_dir(&path)?;
    let installed = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/scripts");
    let mut copied = 0;
    for entry in fs::read_dir(installed)? {
        let entry = entry?;
        fs::copy(entry.path(), path.join(entry.file_name()))?;
        copied += 1;
    }
    assert_eq!(copied, MODULES.len());
    Ok(dir)
}

/// Every input of every module is tried once before a bundle is published.
fn rehearsed(health: &Value) -> Result<u64> {
    let calls = health["luau_calls"].as_u64().ok_or("no calls")?;
    assert!(calls > 3000, "{calls} inputs");
    Ok(calls)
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
    // The clock guard fires after 2 ms. Startup is off-tick, so a busy host may
    // observe it late, but only within the load budget.
    assert!((2000..=500_000).contains(&watchdog));
    assert!(latency < 1000, "hook p50 {latency} us");
    assert!(last < 5000);
    let inputs = rehearsed(&initial)?;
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
        let refused = app.http(RELOAD, "", Some(json!({}))).await?;
        assert_eq!(refused.status(), 422, "{body}");
        assert_eq!(
            refused.text().await?,
            format!("{AMBIENT} rejected, see the server log")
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
        "Luau process startup infinite loop caught in {watchdog} us, {inputs} rehearsed inputs, hook p50 {latency} us, last {last} us, 7 rejected bundles preserved the prior digest"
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
    let inputs = rehearsed(&app.json("/health", "", None).await?)?;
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
    assert_eq!(rehearsed(&health)?, inputs);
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

/// Insert a statement at the top of the first hook.
fn edit(path: &Path, statement: &str) -> Result {
    let source = fs::read_to_string(path)?;
    let edited = source.replacen(
        "function(ctx)\n",
        &format!("function(ctx)\n{statement}\n"),
        1,
    );
    assert_ne!(source, edited);
    fs::write(path, edited)?;
    Ok(())
}

#[tokio::test]
async fn each_module_swaps_live_and_a_broken_one_never_reaches_a_joined_player() -> Result {
    use futures_util::StreamExt;
    let fixture = scripted()?;
    let app = fixture.start(false)?;
    let mut socket = app.socket(&app.guest().await?).await?;
    super::support::join(&mut socket).await?;
    let root = fixture.0.join("data/scripts");
    let mut live = app.json("/api/spells", "", None).await?;
    for name in MODULES {
        let path = root.join(name);
        let good = fs::read_to_string(&path)?;
        for broken in ["local x = ", "while true do end", "return { bark = 9 }"] {
            edit(&path, broken)?;
            let refused = app.http(RELOAD, "", Some(json!({}))).await?;
            assert_eq!(refused.status(), 422, "{name} {broken}");
            assert!(refused.text().await?.starts_with(name));
            assert_eq!(app.json("/api/spells", "", None).await?, live);
            fs::write(&path, &good)?;
        }
        edit(&path, "local tuned = 1")?;
        let receipt = app.json(RELOAD, "", Some(json!({}))).await?;
        let files = receipt["loaded_files"].as_array().ok_or("no files")?;
        assert!(MODULES.iter().all(|m| files.contains(&json!(m))));
        let next = app.json("/api/spells", "", None).await?;
        assert_ne!(next["content_id"], live["content_id"], "{name}");
        assert_eq!(next["content_version"], receipt["content_version"]);
        live = next;
    }
    for (name, reason) in [
        ("extra.luau", "unknown script module"),
        ("flavor_and_challenges.luau", "missing script module"),
    ] {
        let path = root.join(name);
        let saved = fs::read(&path).ok();
        if saved.is_some() {
            fs::remove_file(&path)?;
        } else {
            fs::write(&path, "")?;
        }
        let refused = app.http(RELOAD, "", Some(json!({}))).await?;
        assert_eq!(refused.status(), 422);
        assert_eq!(refused.text().await?, reason);
        match saved {
            Some(source) => fs::write(&path, source)?,
            None => fs::remove_file(&path)?,
        }
    }
    let health = app.json("/health", "", None).await?;
    assert_eq!(health["luau_enabled"], true);
    assert_eq!(health["content_version"], live["content_version"]);
    // The room kept simulating for the same player through sixteen reloads.
    for _ in 0..3 {
        let frame = tokio::time::timeout(std::time::Duration::from_secs(3), socket.next());
        let data = frame.await?.ok_or("socket closed")??.into_data();
        proto::decode_world_server(&data)?;
    }
    Ok(())
}

#[tokio::test]
#[ignore = "saturates every core and starves its neighbors, run it alone"]
async fn real_workers_start_and_reload_reliably_on_a_saturated_host() -> Result {
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    };
    struct Busy(Arc<AtomicBool>);
    impl Drop for Busy {
        fn drop(&mut self) {
            self.0.store(true, Ordering::Relaxed);
        }
    }
    let busy = Busy(Arc::default());
    let cores = std::thread::available_parallelism()?.get();
    for _ in 0..cores + cores / 2 {
        let stop = busy.0.clone();
        std::thread::spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                std::hint::spin_loop();
            }
        });
    }
    start_and_reload_repeatedly().await
}

#[tokio::test]
async fn real_workers_start_and_reload_reliably() -> Result {
    start_and_reload_repeatedly().await
}

async fn start_and_reload_repeatedly() -> Result {
    let fixture = scripted()?;
    let path = fixture.0.join("data/scripts").join(AMBIENT);
    let (mut reloads, mut slowest) = (0, 0.0_f64);
    for boot in 0..4 {
        let app = fixture.start(false)?;
        for round in 0..5 {
            let health = app.json("/health", "", None).await?;
            assert_eq!(health["luau_enabled"], true, "boot {boot} round {round}");
            let line = (boot + round) % 3;
            fs::write(
                &path,
                format!("--!strict\nreturn function(ctx) return {{ bark = {line} }} end\n"),
            )?;
            let receipt = app.json(RELOAD, "", Some(json!({}))).await?;
            slowest = slowest.max(receipt["build_ms"].as_f64().ok_or("no build time")?);
            reloads += 1;
        }
        fs::write(
            &path,
            "--!strict\nreturn function(ctx) while true do end end\n",
        )?;
        assert_eq!(app.http(RELOAD, "", Some(json!({}))).await?.status(), 422);
        let health = app.json("/health", "", None).await?;
        assert_eq!(health["luau_enabled"], true);
    }
    println!(
        "4 real worker startups and {reloads} reloads, 0 spurious, slowest build {slowest:.1} ms"
    );
    Ok(())
}
