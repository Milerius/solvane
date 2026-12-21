//! ADR-0022 source budgets and wiring checks for both ECS worlds.

use super::{BTreeMap, Path, PathBuf, fs, rust_source};

type Limits = BTreeMap<String, u64>;
const RUST: &str = "max_rust_file_lines";
const SIM: &str = "sim_core_max_file_lines";
const FRONTEND: &str = "max_frontend_file_lines";
const FIELDS: &str = "sim_core_max_ecs_struct_fields";
const CLIENT_FIELDS: &str = "client_web_max_ecs_struct_fields";
const CLIENT_LEAKS: &str = "client_web_zone_leak_matches_max";
const WASM: &str = "wasm_gzip_kib_max";
const DASHES: &str = "forbidden_dashes_max";
const BUS: &str = "ecs_schedule_and_bus_required";
const LEAKS: &str = "sim_core_zone_leak_matches_max";

#[derive(Default)]
struct Scan {
    maxima: BTreeMap<&'static str, u64>,
    dashes: u64,
    leaks: u64,
    production: String,
    client_production: String,
    client_leaks: u64,
}

fn collect(dir: &Path, files: &mut Vec<PathBuf>) -> Result<(), String> {
    for entry in fs::read_dir(dir).map_err(|e| format!("read {}: {e}", dir.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        let kind = entry.file_type().map_err(|e| e.to_string())?;
        if kind.is_dir() {
            if !matches!(
                entry.file_name().to_str(),
                Some("target" | "node_modules" | ".git")
            ) {
                collect(&path, files)?;
            }
        } else if kind.is_file() {
            files.push(path);
        }
    }
    Ok(())
}

impl Scan {
    fn measure(
        &mut self,
        key: &'static str,
        actual: usize,
        path: &Path,
        limits: &Limits,
        errors: &mut Vec<String>,
    ) {
        let n = actual as u64;
        let max = self.maxima.entry(key).or_default();
        *max = (*max).max(n);
        if n > limits[key] {
            errors.push(format!("{}: {key} {n} > {}", path.display(), limits[key]));
        }
    }

    fn file(&mut self, path: &Path, src: &str, limits: &Limits, errors: &mut Vec<String>) {
        let ext = path.extension().and_then(|e| e.to_str());
        let count = src.matches(['\u{2013}', '\u{2014}']).count() as u64;
        self.dashes += count;
        if count > limits[DASHES] {
            errors.push(format!("{}: {count} forbidden dashes", path.display()));
        }
        if matches!(
            ext,
            Some("html" | "htm" | "js" | "css" | "mjs" | "ts" | "tsx" | "jsx")
        ) {
            self.measure(FRONTEND, src.lines().count(), path, limits, errors);
        }
        if ext != Some("rs") {
            return;
        }
        let lines = src.lines().count();
        self.measure(RUST, lines, path, limits, errors);
        let client = path.starts_with("crates/client-web");
        let project = if client {
            "crates/client-web"
        } else {
            "crates/sim-core"
        };
        let Ok(relative) = path.strip_prefix(project) else {
            return;
        };
        if !client && relative.starts_with("src") {
            self.measure(SIM, lines, path, limits, errors);
        }
        let tokens = rust_source::tokens(src);
        let fields = if client { CLIENT_FIELDS } else { FIELDS };
        for (name, count) in rust_source::ecs_structs(&tokens) {
            self.measure(fields, count, &path.join(name), limits, errors);
        }
        if !relative.starts_with("src") {
            return;
        }
        let tests = relative.ends_with("tests.rs") || relative.iter().any(|part| part == "tests");
        if client {
            self.client_source(path, relative, &tokens, tests, errors);
            return;
        }
        if tests {
            return;
        }
        let code = rust_source::production(&tokens);
        if !matches!(
            relative.to_str(),
            Some(
                "src/zone_registry.rs"
                    | "src/continent_map.rs"
                    | "src/valdoria_map.rs"
                    | "src/dawnbreak_map.rs"
                    | "src/world/spawn.rs"
                    | "src/world/transport.rs"
                    | "src/world/travel.rs"
            )
        ) {
            // Also catch grouped imports, aliases and unqualified matches.
            let count = code
                .iter()
                .filter(|t| matches!(**t, "Dawnbreak" | "ShrineInterior"))
                .count();
            self.leaks += count as u64;
            if count > 0 {
                errors.push(format!(
                    "{}: {count} zone-specific references",
                    path.display()
                ));
            }
        }
        self.production.push_str(&code.join(" "));
        self.production.push('\n');
    }
    fn client_source(
        &mut self,
        path: &Path,
        relative: &Path,
        tokens: &[&str],
        tests: bool,
        errors: &mut Vec<String>,
    ) {
        if relative != Path::new("src/zone_view.rs") {
            let count = tokens
                .iter()
                .filter(|t| matches!(**t, "Dawnbreak" | "ShrineInterior" | "Exterior"))
                .count();
            self.client_leaks += count as u64;
            if count > 0 {
                errors.push(format!(
                    "{}: {count} zone-specific references outside zone_view.rs",
                    path.display()
                ));
            }
        }
        if !tests {
            self.client_production
                .push_str(&rust_source::production(tokens).join(" "));
            self.client_production.push('\n');
        }
    }
}

pub fn check(root: &Path, limits: &Limits, errors: &mut Vec<String>) -> Result<String, String> {
    for (key, cap) in [
        (RUST, 500),
        (SIM, 500),
        (FRONTEND, 450),
        (FIELDS, 14),
        (CLIENT_FIELDS, 14),
        (CLIENT_LEAKS, 0),
        (WASM, 768),
        (DASHES, 0),
        (LEAKS, 0),
        (BUS, 1),
    ] {
        let Some(&limit) = limits.get(key) else {
            return Err(format!("missing ratchet {key}"));
        };
        if limit > cap || (key == BUS && limit != 1) {
            errors.push(format!("invalid ADR-0022 ratchet {key}={limit}"));
        }
    }
    let mut scan = Scan::default();
    let mut files = vec![];
    for dir in ["crates", "testing", "tooling", "docs", "tools"] {
        collect(&root.join(dir), &mut files)?;
    }
    files.sort();
    for file in files {
        let path = file.strip_prefix(root).map_err(|e| e.to_string())?;
        let bytes = fs::read(&file).map_err(|e| format!("read {}: {e}", path.display()))?;
        if let Ok(src) = std::str::from_utf8(&bytes) {
            scan.file(path, src, limits, errors);
        } else if matches!(
            path.extension().and_then(|e| e.to_str()),
            Some("rs" | "md" | "js" | "html" | "css" | "mjs" | "ts" | "tsx" | "jsx")
        ) {
            errors.push(format!("{}: invalid source encoding", path.display()));
        }
    }
    let code = scan.production.split_ascii_whitespace().collect::<Vec<_>>();
    let sim_bus = rust_source::schedule_and_bus(&code);
    let code = scan
        .client_production
        .split_ascii_whitespace()
        .collect::<Vec<_>>();
    let client_bus = rust_source::client_schedule_and_bus(&code);
    let bus = u64::from(sim_bus && client_bus);
    if !client_bus {
        errors.push(format!(
            "{BUS}: client-web missing ordered frame or typed bus wiring"
        ));
    }
    if !sim_bus {
        errors.push(format!(
            "{BUS}: sim-core missing ordered world tick or typed bus wiring"
        ));
    }
    let mut stats = scan.maxima;
    stats.insert(DASHES, scan.dashes);
    stats.insert(LEAKS, scan.leaks);
    stats.insert(CLIENT_LEAKS, scan.client_leaks);
    stats.insert(BUS, bus);
    Ok(stats
        .into_iter()
        .map(|(key, value)| format!("{key}={value}/{}", limits[key]))
        .collect::<Vec<_>>()
        .join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_schedule_bypasses_and_unwired_bus_parameters() {
        let world = include_str!("../../../crates/sim-core/src/world.rs");
        let schedule = include_str!("../../../crates/sim-core/src/world/schedule.rs");
        let source = format!("{world}\n{schedule}");
        let wired = |s: &str| {
            let code = rust_source::tokens(s);
            rust_source::schedule_and_bus(&rust_source::production(&code))
        };
        assert!(wired(&source));
        for removed in [
            "world.run_schedule(WorldTick);",
            "world.add_schedule(build_world_schedule());",
            "MessageWriter<WorldEvent>",
            "MessageReader<WorldEvent>",
            "reader.read()",
            "SimSet::Interest",
            "SystemSet",
            "schedule.configure_sets",
            "writer.write_batch",
        ] {
            let changed = source.replace(removed, "");
            assert!(!wired(&format!("{changed}\n// {removed}")), "{removed}");
        }
    }

    #[test]
    fn rejects_disconnected_client_callbacks_and_bus() {
        let source = concat!(
            include_str!("../../../crates/client-web/src/world_state/resources.rs"),
            include_str!("../../../crates/client-web/src/world_state/schedule.rs"),
            include_str!("../../../crates/client-web/src/runtime.rs"),
        );
        let wired = |s: &str| {
            let code = rust_source::tokens(s);
            rust_source::client_schedule_and_bus(&rust_source::production(&code))
        };
        assert!(wired(source));
        for removed in [
            "self.schedule.run",
            "self.run_client();",
            "self.world.frame(elapsed)",
            "SystemSet",
            "Schedule::default",
            "ClientSet::Predict",
            "schedule.configure_sets",
            "install_client(&mut world, player)",
            "Messages<ClientEvent>",
            "MessageWriter<ClientEvent>",
            "MessageReader<ClientEvent>",
            "reader.read()",
            "writer.write(",
            "dispatch, rotate",
            "ClientEvent::VfxSpawn",
            "ClientEvent::AudioCue",
            "ClientEvent::HudDirty",
            "events.update()",
        ] {
            let changed = source.replace(removed, "");
            assert!(!wired(&format!("{changed}\n// {removed}")), "{removed}");
        }
    }

    #[test]
    fn catches_each_overrun_and_only_exempts_explicit_zone_modules() {
        let mut scan = Scan::default();
        let mut errors = Vec::new();
        let limits = [
            (RUST, 500),
            (SIM, 500),
            (FRONTEND, 450),
            (DASHES, 0),
            (FIELDS, 14),
            (CLIENT_FIELDS, 14),
            (CLIENT_LEAKS, 0),
            (WASM, 768),
            (LEAKS, 0),
        ]
        .map(|(key, n)| (key.to_string(), n))
        .into_iter()
        .collect();
        let mut check =
            |file: &str, source: &str| scan.file(Path::new(file), source, &limits, &mut errors);
        let leak = "match space { SpaceId :: ShrineInterior => (), _ => () }";
        check("crates/sim-core/src/world/transport.rs", leak);
        check("crates/sim-core/src/world/motion.rs", leak);
        check(
            "crates/sim-core/src/new.rs",
            &format!("#[derive(Component)] struct New({});", "u16,".repeat(15)),
        );
        check("crates/sim-core/src/tall.rs", &"\n".repeat(501));
        check("crates/other/src/tall.rs", &"\n".repeat(951));
        for path in ["index.html", "static/js/ui/tall.js", "static/css/tall.css"] {
            check(&format!("crates/client-web/{path}"), &"\n".repeat(451));
        }
        check("crates/client-web/src/zone_view.rs", leak);
        check("crates/client-web/src/camera.rs", leak);
        check(
            "crates/client-web/src/render3d/scene.rs",
            "use kernel::SpaceId::{Exterior, Dawnbreak as Isle};",
        );
        check(
            "crates/client-web/src/game.rs",
            &format!("#[derive(Resource)] struct Cache({});", "u8,".repeat(15)),
        );
        check("docs/test.md", "\u{2013} and \u{2014}");
        check("tooling/xtask/src/example.rs", "// \u{2013}");
        assert_eq!(scan.dashes, 3);
        assert_eq!(scan.leaks, 1);
        assert_eq!(scan.maxima[FIELDS], 15);
        assert_eq!(scan.client_leaks, 3);
        assert_eq!(scan.maxima[CLIENT_FIELDS], 15);
        assert_eq!(errors.len(), 13, "{errors:?}");
    }
}
