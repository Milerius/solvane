//! Small Rust source checks for the zero-dependency fast gate.
//! Keep punctuation separate so whitespace and multiline declarations are immaterial.

fn skip_block(mut src: &str) -> &str {
    let mut depth = 1;
    while let Some(i) = src.find(['/', '*']) {
        src = &src[i..];
        if let Some(rest) = src.strip_prefix("*/") {
            depth -= 1;
            if depth == 0 {
                return rest;
            }
            src = rest;
        } else if let Some(rest) = src.strip_prefix("/*") {
            depth += 1;
            src = rest;
        } else {
            src = &src[1..];
        }
    }
    ""
}

fn skip_string(mut src: &str) -> &str {
    while let Some(i) = src.find(['"', '\\']) {
        if src.as_bytes()[i] == b'"' {
            return &src[i + 1..];
        }
        src = &src[i + 1..];
        if let Some(c) = src.chars().next() {
            src = &src[c.len_utf8()..];
        }
    }
    ""
}

pub fn tokens(mut src: &str) -> Vec<&str> {
    let mut out = vec![];
    while let Some(c) = src.chars().next() {
        if c.is_whitespace() {
            src = src.trim_start();
            continue;
        }
        if src.starts_with("//") {
            src = src.split_once('\n').map_or("", |(_, rest)| rest);
            continue;
        }
        if let Some(rest) = src.strip_prefix("/*") {
            src = skip_block(rest);
            continue;
        }
        if let Some(rest) = src.strip_prefix("br").or_else(|| src.strip_prefix('r')) {
            let after = rest.trim_start_matches('#');
            if let Some(content) = after.strip_prefix('"') {
                let end = format!("\"{}", &rest[..rest.len() - after.len()]);
                src = content.split_once(&end).map_or("", |(_, rest)| rest);
                continue;
            }
        }
        if let Some(rest) = src.strip_prefix('"') {
            src = skip_string(rest);
            continue;
        }
        // Skip quoted punctuation, preserving lifetimes such as 'static.
        if c == '\'' && src.as_bytes().get(2) == Some(&b'\'') {
            src = &src[3..];
            continue;
        }
        let len = if c.is_alphanumeric() || c == '_' {
            src.find(|ch: char| !ch.is_alphanumeric() && ch != '_')
                .unwrap_or(src.len())
        } else {
            c.len_utf8()
        };
        out.push(&src[..len]);
        src = &src[len..];
    }
    out
}

// Return the length of one balanced group, including both delimiters.
fn group(input: &[&str]) -> usize {
    let mut depth = 0usize;
    for (i, t) in input.iter().enumerate() {
        match *t {
            "(" | "{" | "[" => depth += 1,
            ")" | "}" | "]" => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return i + 1;
                }
            }
            _ => {}
        }
    }
    input.len()
}

pub fn production<'a>(mut src: &[&'a str]) -> Vec<&'a str> {
    let mut out = vec![];
    while !src.is_empty() {
        if src.starts_with(&["#", "[", "cfg", "(", "test", ")", "]"])
            || src.starts_with(&["#", "[", "test", "]"])
        {
            let Some(i) = src.iter().position(|t| matches!(*t, "{" | ";")) else {
                break;
            };
            let len = if src[i] == ";" { 1 } else { group(&src[i..]) };
            src = &src[i + len..];
        } else {
            out.push(src[0]);
            src = &src[1..];
        }
    }
    out
}

fn fields(mut src: &[&str]) -> usize {
    let mut count = 0;
    let mut angles = 0usize;
    let mut has_field = false;
    while let Some((&token, rest)) = src.split_first() {
        match token {
            "{" | "[" | "(" => {
                has_field = true;
                src = &src[group(src)..];
                continue;
            }
            "<" => angles += 1,
            ">" => angles = angles.saturating_sub(1),
            "," if angles == 0 => {
                count += usize::from(has_field);
                has_field = false;
            }
            _ => has_field = true,
        }
        src = rest;
    }
    count + usize::from(has_field)
}

pub fn ecs_structs<'a>(mut src: &[&'a str]) -> Vec<(&'a str, usize)> {
    let mut result = vec![];
    let mut ecs = false;
    while !src.is_empty() {
        if src.starts_with(&["#", "["]) {
            let end = 1 + group(&src[1..]);
            let attr = &src[2..end];
            ecs |= attr.starts_with(&["derive", "("])
                && attr.iter().any(|t| matches!(*t, "Resource" | "Component"));
            src = &src[end..];
            continue;
        }
        if ecs && src[0] == "struct" && src.len() >= 3 {
            let name = src[1];
            let mut body = &src[2..];
            let mut angles = 0usize;
            while let Some((&t, rest)) = body.split_first() {
                match t {
                    "<" => angles += 1,
                    ">" => angles = angles.saturating_sub(1),
                    "{" | "(" | ";" if angles == 0 => break,
                    _ => {}
                }
                body = rest;
            }
            let count = if body.is_empty() || body[0] == ";" {
                0
            } else {
                fields(&body[1..group(body).saturating_sub(1)])
            };
            result.push((name, count));
        }
        if matches!(src[0], "struct" | "enum" | "union" | "fn" | ";" | "{") {
            ecs = false;
        }
        src = &src[1..];
    }
    result
}

fn function(src: &[&str], name: &str) -> String {
    let Some(i) = src.windows(2).position(|w| w == ["fn", name]) else {
        return String::new();
    };
    let src = &src[i..];
    let Some(body) = src.iter().position(|t| *t == "{") else {
        return String::new();
    };
    src[..body + group(&src[body..])].concat()
}

fn derived(src: &[&str], item: &str, trait_name: &str) -> bool {
    src.windows(2).enumerate().any(|(i, w)| {
        if w != ["enum", item] {
            return false;
        }
        let attrs = src[..i]
            .iter()
            .rev()
            .take_while(|t| !matches!(**t, ";" | "{" | "}"));
        attrs.clone().any(|t| *t == "derive") && attrs.into_iter().any(|t| *t == trait_name)
    })
}

/// Check the actual tick path and its registered systems, excluding imports and test code.
pub fn schedule_and_bus(src: &[&str]) -> bool {
    let build = function(src, "build_world_schedule");
    let install = function(src, "install");
    let step = function(src, "step_free_world");
    let sets = [
        "Ingest",
        "Transport",
        "Ai",
        "Locomotion",
        "Combat",
        "Interest",
        "BusFlush",
    ];
    let chain = sets.map(|set| format!("SimSet::{set}")).join(",");
    let normalized = build.replace(",)", ")");
    let writer = function(src, "combat");
    let reader = function(src, "release_leases");
    derived(src, "SimSet", "SystemSet")
        && derived(src, "WorldEvent", "Message")
        && function(src, "spawn_valdoria_world").contains("spawn_prediction_world()")
        && function(src, "spawn_prediction_world").contains("schedule::install(&mutworld)")
        && install.contains("init_resource::<Messages<WorldEvent>>()")
        && install.contains(".add_schedule(build_world_schedule())")
        && step.ends_with("world.run_schedule(WorldTick);}")
        && !step.contains("return")
        && !step.contains("if")
        && build.contains("Schedule::new(WorldTick)")
        && normalized.contains(&format!(".configure_sets(({chain}).chain())"))
        && build.contains(".add_systems(")
        && sets
            .iter()
            .all(|set| build.contains(&format!(".in_set(SimSet::{set})")))
        && build.contains("combat.in_set(")
        && build.contains("release_leases")
        && writer.contains("MessageWriter<WorldEvent>")
        && writer.contains(".write_batch(")
        && reader.contains("MessageReader<WorldEvent>")
        && reader.contains(".read()")
}

/// Require the frame callback, installed schedule, ordered systems and live message endpoints.
pub fn client_schedule_and_bus(src: &[&str]) -> bool {
    let build = function(src, "build_client_schedule").replace(",)", ")");
    let init = function(src, "with_equipment");
    let run = function(src, "run_client");
    let callbacks = src.concat();
    let stages = [
        ("Input", "apply_input"),
        ("Network", "reconcile_network"),
        ("Predict", "predict_motion"),
        ("ZoneTransition", "zone_transition"),
        ("Presentation", "present_frame"),
        ("BusFlush", "(dispatch,rotate).chain()"),
    ];
    let order = stages.map(|(set, _)| format!("ClientSet::{set}")).join(",");
    let writes = [
        ("zone_transition", "ZoneChanged"),
        ("reconcile_network", "AudioCue"),
        ("present_frame", "VfxSpawn"),
        ("present_frame", "HudDirty"),
    ];
    let reader = function(src, "dispatch");
    derived(src, "ClientSet", "SystemSet")
        && derived(src, "ClientEvent", "Message")
        && init.contains("schedule::install_client(&mutworld,player)")
        && init.contains("schedule:schedule::build_client_schedule()")
        && function(src, "install_client").contains(".init_resource::<Messages<ClientEvent>>()")
        && callbacks.contains("self.world.frame(elapsed)")
        && callbacks.contains(
            "self.world.resource_mut::<Prediction>().seconds=Some(seconds);self.run_client();",
        )
        && run.ends_with("{self.schedule.run(&mutself.world);}")
        && build.contains("Schedule::default()")
        && build.contains(&format!("schedule.configure_sets(({order}).chain())"))
        && build.contains("schedule.add_systems(")
        && stages
            .iter()
            .all(|(set, system)| build.contains(&format!("{system}.in_set(ClientSet::{set})")))
        && writes.iter().all(|(system, variant)| {
            let writer = function(src, system);
            writer.contains("MessageWriter<ClientEvent>")
                && writer.contains(&format!("writer.write(ClientEvent::{variant}"))
                && reader.contains(&format!("ClientEvent::{variant}"))
        })
        && reader.contains("MessageReader<ClientEvent>")
        && reader.contains("reader.read()")
        && function(src, "rotate").contains("events.update()")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_nested_fields_qualified_derives_and_tuple_resources() {
        let src = tokens(
            r##"
            // #[derive(Component)] struct Fake(u8);
            #[derive(Clone, bevy_ecs::prelude::Component)]
            #[component(immutable)]
            pub struct Thing<T> { a: Map<T, (u8,u8)>, b: [i64;2], c: fn(u8,u8) -> T }
            #[derive(Resource)] struct Cache(Vec<(u8,u8)>, i32);
            const TEXT: &str = r#"#[derive(Component)] struct Fake(u8);"#;
        "##,
        );
        assert_eq!(ecs_structs(&src), [("Thing", 3), ("Cache", 2)]);
    }

    #[test]
    fn test_modules_and_comments_cannot_satisfy_runtime_checks() {
        let src = tokens(
            "/* /* x */ SpaceId::Dawnbreak */ #[cfg(test)] mod tests { fn f() {} } fn live() {}",
        );
        assert_eq!(production(&src).concat(), "fnlive(){}");
        assert!(!schedule_and_bus(&src));
    }
}
