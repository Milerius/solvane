//! Fast zero-dependency repo gatekeeper (`game-xtask`).
//!
//! Enforces `ratchets.toml`, workspace dependency laws, i18n completeness, and WASM build budgets.

#![forbid(unsafe_code)]

mod architecture;
mod publish;
use publish::{copy_runtime_assets, publish_frontend};
#[cfg(test)]
mod publish_tests;
mod rust_source;
mod web_module;

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::Instant;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let cmd = args.first().map_or("pr-ready", String::as_str);
    let root = repo_root();
    let res = match cmd {
        "check-ratchets" => check_ratchets(&root),
        "workspace-laws" => check_workspace_laws(&root),
        "i18n-check" => check_i18n(&root),
        "wasm-build" => wasm_build(&root),
        "pr-ready" => run_pr_ready(&root),
        other => Err(format!("unknown xtask command: {other}")),
    };
    match res {
        Ok(msg) => {
            println!("{msg}");
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("xtask FAIL: {err}");
            ExitCode::FAILURE
        }
    }
}

fn repo_root() -> PathBuf {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest
        .parent()
        .and_then(Path::parent)
        .map(Path::to_path_buf)
        .unwrap_or(manifest)
}

fn run_pr_ready(root: &Path) -> Result<String, String> {
    let start = Instant::now();
    let checks = [
        check_ratchets(root),
        check_workspace_laws(root),
        check_i18n(root),
    ];
    let fmt = Command::new("cargo")
        .args(["fmt", "--all", "--check"])
        .current_dir(root)
        .status()
        .map_err(|e| format!("failed to run cargo fmt: {e}"))?;
    let passed = fmt.success() && checks.iter().all(Result::is_ok);
    let status = if passed { "PASS" } else { "FAIL" };
    let mut results = checks.map(|r| r.unwrap_or_else(|e| e)).join("\n- ");
    results.push_str(if fmt.success() {
        "\n- cargo fmt OK"
    } else {
        "\n- cargo fmt --all --check failed"
    });
    let report = format!(
        "pr-ready {status} ({} ms)\n- {results}",
        start.elapsed().as_millis()
    );
    if passed { Ok(report) } else { Err(report) }
}

fn parse_ratchets(root: &Path) -> Result<BTreeMap<String, u64>, String> {
    let raw = fs::read_to_string(root.join("ratchets.toml"))
        .map_err(|e| format!("read ratchets.toml: {e}"))?;
    let mut map = BTreeMap::new();
    for line in raw.lines() {
        let trimmed = line.split('#').next().unwrap_or("").trim();
        if let Some((k, v)) = trimmed.split_once('=')
            && let Ok(num) = v.trim().parse::<u64>()
        {
            map.insert(k.trim().to_string(), num);
        }
    }
    Ok(map)
}

fn check_ratchets(root: &Path) -> Result<String, String> {
    let cfg = parse_ratchets(root)?;
    let mut failures = Vec::new();

    let architecture = architecture::check(root, &cfg, &mut failures)?;
    let agents_bytes = fs::metadata(root.join("AGENTS.md"))
        .map(|m| m.len())
        .map_err(|e| format!("stat AGENTS.md: {e}"))?;
    let max_bytes = cfg.get("root_agent_bytes_max").copied().unwrap_or(4096);
    if agents_bytes > max_bytes {
        failures.push(format!("AGENTS.md is {agents_bytes} B > {max_bytes} B"));
    }

    let mut bare_allows = 0u64;
    let mut prod_unwraps = 0u64;
    let mut test_sleeps = 0u64;
    let mut rs_files = Vec::new();
    collect_rs_files(&root.join("crates"), &mut rs_files)?;
    collect_rs_files(&root.join("testing"), &mut rs_files)?;

    for path in &rs_files {
        let src = fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
        let is_test_file = path.ends_with("tests.rs") || path.iter().any(|part| part == "tests");
        let mut in_test_mod = is_test_file;
        for line in src.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("#[cfg(test)]") {
                in_test_mod = true;
            }
            if trimmed.starts_with("#[allow(") || trimmed.starts_with("#![allow(") {
                bare_allows += 1;
            }
            if !in_test_mod
                && !trimmed.starts_with("//")
                && (trimmed.contains(".unwrap()") || trimmed.contains(".expect("))
            {
                prod_unwraps += 1;
            }
            if in_test_mod
                && (trimmed.contains("thread::sleep(") || trimmed.contains("time::sleep("))
            {
                test_sleeps += 1;
            }
        }
    }

    check_ceiling("bare_allow_max", bare_allows, &cfg, &mut failures);
    check_ceiling("unwrap_in_prod_max", prod_unwraps, &cfg, &mut failures);
    check_ceiling("test_sleep_calls_max", test_sleeps, &cfg, &mut failures);

    let long_recipes = count_long_just_recipes(root)?;
    check_ceiling("just_long_recipes_max", long_recipes, &cfg, &mut failures);

    if failures.is_empty() {
        Ok(format!(
            "ratchets OK (AGENTS.md={agents_bytes}B, bare_allow={bare_allows}, prod_unwrap={prod_unwraps}, test_sleep={test_sleeps}, long_just={long_recipes})\n- {architecture}"
        ))
    } else {
        Err(format!("{architecture}\n- {}", failures.join("\n- ")))
    }
}

fn check_ceiling(key: &str, actual: u64, cfg: &BTreeMap<String, u64>, failures: &mut Vec<String>) {
    let limit = cfg.get(key).copied().unwrap_or(0);
    if actual > limit {
        failures.push(format!("{key}: measured {actual} > ceiling {limit}"));
    }
}

fn count_long_just_recipes(root: &Path) -> Result<u64, String> {
    let mut files = vec![root.join("justfile")];
    let just_dir = root.join("just");
    if just_dir.is_dir() {
        for entry in fs::read_dir(&just_dir).map_err(|e| format!("read just/: {e}"))? {
            let p = entry.map_err(|e| e.to_string())?.path();
            if p.extension().is_some_and(|ext| ext == "just") {
                files.push(p);
            }
        }
    }
    let mut violations = 0u64;
    for file in files {
        let text =
            fs::read_to_string(&file).map_err(|e| format!("read {}: {e}", file.display()))?;
        let mut body_lines = 0u64;
        for line in text.lines() {
            if line.starts_with("    ") || line.starts_with('\t') {
                body_lines += 1;
            } else {
                if body_lines > 10 {
                    violations += 1;
                }
                body_lines = 0;
            }
        }
        if body_lines > 10 {
            violations += 1;
        }
    }
    Ok(violations)
}

fn check_workspace_laws(root: &Path) -> Result<String, String> {
    let mut failures = Vec::new();
    // Law 1: sim-math has ZERO dependencies in [dependencies]
    let sim_math_toml = fs::read_to_string(root.join("crates/sim-math/Cargo.toml"))
        .map_err(|e| format!("read sim-math Cargo.toml: {e}"))?;
    if has_nonempty_deps(&sim_math_toml) {
        failures.push("crates/sim-math must have zero [dependencies] for Kani/Anneal".into());
    }
    // Law 2: sim-core never imports IO, wall-clock, unseeded RNG, or rendering
    let banned = [
        "tokio",
        "axum",
        "web_sys",
        "std::time::Instant",
        "std::time::SystemTime",
        "rand::thread_rng",
        "bevy_render",
    ];
    let mut sim_files = Vec::new();
    collect_rs_files(&root.join("crates/sim-core/src"), &mut sim_files)?;
    for f in sim_files {
        let src = fs::read_to_string(&f).map_err(|e| e.to_string())?;
        for b in banned {
            if src.contains(b) {
                failures.push(format!("sim-core banned import '{b}' in {}", f.display()));
            }
        }
    }
    // Law 3: client-web never depends on server-zone and vice versa
    for (a, forbidden) in [
        ("crates/client-web/Cargo.toml", "server-zone"),
        ("crates/server-zone/Cargo.toml", "client-web"),
        ("crates/server-zone/Cargo.toml", "web-sys"),
    ] {
        let p = root.join(a);
        if p.exists() {
            let txt = fs::read_to_string(&p).map_err(|e| e.to_string())?;
            if txt.contains(forbidden) {
                failures.push(format!("{a} must not depend on {forbidden}"));
            }
        }
    }
    if failures.is_empty() {
        Ok(
            "workspace-laws OK (sim-math zero-dep, sim-core deterministic, client/server split)"
                .into(),
        )
    } else {
        Err(failures.join("; "))
    }
}

fn has_nonempty_deps(toml_text: &str) -> bool {
    let mut in_deps = false;
    for line in toml_text.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            in_deps = t == "[dependencies]";
            continue;
        }
        if in_deps && !t.is_empty() && !t.starts_with('#') {
            return true;
        }
    }
    false
}

fn check_i18n(root: &Path) -> Result<String, String> {
    let locales_dir = root.join("crates/i18n/locales");
    let langs = ["en", "fr", "es", "pt", "ja"];
    let mut key_sets: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for lang in langs {
        let p = locales_dir.join(format!("{lang}.ftl"));
        let txt = fs::read_to_string(&p).map_err(|e| format!("read {}: {e}", p.display()))?;
        let mut keys: Vec<String> = txt
            .lines()
            .filter_map(|l| {
                let s = l.trim();
                if s.is_empty() || s.starts_with('#') {
                    None
                } else {
                    s.split_once('=').map(|(k, _)| k.trim().to_string())
                }
            })
            .collect();
        keys.sort();
        key_sets.insert(lang, keys);
    }
    let Some(base) = key_sets.get("en") else {
        return Err("missing en.ftl".into());
    };
    let mut missing = Vec::new();
    for (lang, keys) in &key_sets {
        for k in base {
            if !keys.contains(k) {
                missing.push(format!("{lang}.ftl missing key '{k}'"));
            }
        }
    }
    if missing.is_empty() {
        let graphics = publish::graphics_catalog(root)?.lines().count();
        Ok(format!(
            "i18n OK (5 locales, {} keys each, {graphics} deferred)",
            base.len() + graphics
        ))
    } else {
        Err(missing.join("; "))
    }
}

fn wasm_build(root: &Path) -> Result<String, String> {
    // Verification can build the complete bundle without replacing a running client's files.
    let dist =
        env::var_os("GAME_WASM_OUT_DIR").map_or_else(|| root.join("dist"), |path| root.join(path));
    fs::create_dir_all(&dist).map_err(|e| format!("mkdir dist: {e}"))?;
    run_cmd(
        root,
        "cargo",
        &[
            "build",
            "-p",
            "client-web",
            "--target",
            "wasm32-unknown-unknown",
            "--profile",
            "web",
        ],
    )?;
    let raw_wasm = root.join("target/wasm32-unknown-unknown/web/client_web.wasm");
    run_cmd(
        root,
        "wasm-bindgen",
        &[
            "--target",
            "web",
            "--no-typescript",
            "--out-dir",
            dist.to_str().ok_or("invalid dist path")?,
            raw_wasm.to_str().ok_or("invalid wasm path")?,
        ],
    )?;
    let bg_wasm = dist.join("client_web_bg.wasm");
    web_module::seal(&bg_wasm)?;
    shrink_web(root, &bg_wasm)?;
    web_module::rename(&bg_wasm, &dist.join("client_web.js"))?;
    publish_frontend(root, &dist)?;
    copy_runtime_assets(root, &dist)?;
    publish::publish_catalog(root, &dist)?;
    publish::publish_shaders(root, &dist)?;
    publish::version_runtime(&dist).map_err(|e| format!("version runtime: {e}"))?;

    let module = fs::read(&bg_wasm).map_err(|e| format!("read WASM: {e}"))?;
    if publish::links_float_formatter(&module) {
        return Err(
            "a clamp with runtime bounds linked the float formatter (22 KiB). \
             Use constant bounds, or min and max"
                .into(),
        );
    }
    let bytes = module.len() as u64;
    let cfg = parse_ratchets(root)?;
    let max_kib = cfg
        .get("wasm_gzip_kib_max")
        .copied()
        .ok_or("missing WASM ceiling")?;
    let limit = max_kib * 1024;
    if bytes > limit {
        return Err(format!(
            "client_web_bg.wasm is {bytes} bytes > {limit} bytes"
        ));
    }
    let output = bg_wasm.strip_prefix(root).unwrap_or(&bg_wasm);
    Ok(format!(
        "wasm-build OK ({} = {bytes} bytes <= {max_kib} KiB)",
        output.display()
    ))
}

// Converge first. Relooping exposes more shared ECS code after argument
// elimination. Two rounds saved 788 extra bytes on Binaryen 134. A third
// grew the module. Keep only smaller results on every Binaryen version.
fn shrink_web(root: &Path, wasm: &Path) -> Result<(), String> {
    let temp = wasm.with_extension("opt.wasm");
    let input = wasm.to_str().ok_or("bad bg wasm")?;
    let output = temp.to_str().ok_or("bad opt wasm")?;
    let size = |path: &Path| {
        fs::metadata(path)
            .map(|m| m.len())
            .map_err(|e| e.to_string())
    };
    let reloop: &[&str] = &[
        "--flatten",
        "--rereloop",
        "-Oz",
        "--dae-optimizing",
        "--merge-similar-functions",
        "-Oz",
    ];
    let passes: &[&[&str]] = &[
        &[
            "-Oz",
            "--merge-similar-functions",
            "--code-folding",
            "--converge",
        ],
        reloop,
        reloop,
        // Fold small constants into load offsets. rustc links the 1 MiB stack
        // first, so only an overflowing stack could ever touch bytes 0..1024.
        &[
            "--low-memory-unused",
            "--optimize-added-constants-propagate",
            "-Oz",
        ],
        // The folded offsets expose more to share: 1.6 KiB on Binaryen 134.
        &["--low-memory-unused", "--converge", "-Oz"],
    ];
    for pass in passes {
        let mut args = pass.to_vec();
        args.extend([input, "-o", output]);
        run_cmd(root, "wasm-opt", &args)?;
        if size(&temp)? < size(wasm)? {
            fs::rename(&temp, wasm).map_err(|e| format!("replace opt wasm: {e}"))?;
        } else {
            fs::remove_file(&temp).map_err(|e| format!("clean opt wasm: {e}"))?;
        }
    }
    Ok(())
}

// Keep source locations useful without embedding a developer's absolute registry
// path in every panic site. Preserve caller-provided flags and cargo's host tools.
fn web_paths(cmd: &mut Command) {
    let home = env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|p| PathBuf::from(p).join(".cargo")));
    let mut flags = env::var("CARGO_ENCODED_RUSTFLAGS").unwrap_or_else(|_| {
        env::var("RUSTFLAGS")
            .unwrap_or_default()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join("\x1f")
    });
    let mut paths = Vec::new();
    if let Some(home) = home
        && let Ok(sources) = fs::read_dir(home.join("registry/src"))
    {
        paths.extend(
            sources
                .flatten()
                .map(|e| format!("{}=dep", e.path().display())),
        );
    }
    paths.sort_unstable();
    for path in paths
        .iter()
        .map(String::as_str)
        .chain(["crates/client-web/src=web", "crates/sim-core/src=sim"])
    {
        if !flags.is_empty() {
            flags.push('\x1f');
        }
        flags.push_str("--remap-path-prefix=");
        flags.push_str(path);
    }
    cmd.env("CARGO_ENCODED_RUSTFLAGS", flags);
}

fn run_cmd(root: &Path, bin: &str, args: &[&str]) -> Result<(), String> {
    let mut command = Command::new(bin);
    if bin == "cargo" {
        web_paths(&mut command);
    }
    let status = command
        .args(args)
        .current_dir(root)
        .status()
        .map_err(|e| format!("spawn {bin}: {e}"))?;
    if !status.success() {
        return Err(format!("{bin} {args:?} failed with {status}"));
    }
    Ok(())
}

fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    if !dir.exists() {
        return Ok(());
    }
    for entry in fs::read_dir(dir).map_err(|e| format!("read {}: {e}", dir.display()))? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n == "target") {
                continue;
            }
            collect_rs_files(&path, out)?;
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
    Ok(())
}
