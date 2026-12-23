use super::*;

const HEAD: &[u8] = b"\0asm\x01\0\0\0";
const BODY: &[u8] = &[1, 1, 0x7f, 0x01, 0x0b];
const TRAP: &[u8] = &[0, 0x00, 0x0b];

fn wrap(id: u8, body: &[u8]) -> Vec<u8> {
    let mut out = vec![id];
    put(&mut out, body.len());
    out.extend_from_slice(body);
    out
}

fn text(out: &mut Vec<u8>, name: &str) {
    put(out, name.len());
    out.extend_from_slice(name.as_bytes());
}

// One imported function, then one named body each.
fn module(names: &[&str], bodies: &[&[u8]]) -> Vec<u8> {
    let mut import = vec![1];
    text(&mut import, "env");
    text(&mut import, "f");
    import.extend([0, 0]);
    let mut code = vec![];
    put(&mut code, bodies.len());
    for body in bodies {
        put(&mut code, body.len());
        code.extend_from_slice(body);
    }
    let mut table = vec![];
    put(&mut table, names.len());
    for (i, name) in names.iter().enumerate() {
        put(&mut table, i + 1);
        text(&mut table, name);
    }
    let mut custom = vec![];
    text(&mut custom, "name");
    custom.extend(wrap(0, b"\x03web"));
    custom.extend(wrap(1, &table));
    let mut features = vec![];
    text(&mut features, "target_features");
    features.extend([1, b'+', 0]);
    [
        HEAD.to_vec(),
        wrap(2, &import),
        wrap(10, &code),
        wrap(0, &custom),
        wrap(0, &features),
    ]
    .concat()
}

#[test]
fn only_diverging_entry_points_lose_their_body_and_every_section_survives() {
    let names = [
        "core[1a]::panicking::panic_fmt",
        "client_web[2b]::frame",
        "core[1a]::panicking::assert_failed::<usize, usize>",
        "<core[1a]::panicking::AssertKind as core[1a]::fmt::Debug>::fmt",
        "std[3c]::panicking::panic_with_hook",
        "std[3c]::panicking::panic_count::increase",
        "game[4d]::core[1a]::panicking::panic_fmt",
        "alloc[5e]::raw_vec::handle_error",
        "<bevy_ecs[6f]::schedule::error::ScheduleBuildWarning>::to_string",
    ];
    let trapped = [0, 2, 4, 7, 8];
    let expected: Vec<_> = (0..names.len())
        .map(|i| if trapped.contains(&i) { TRAP } else { BODY })
        .collect();
    let (sealed, count) = trap_panics(&module(&names, &[BODY; 9])).unwrap();
    assert_eq!(count, trapped.len());
    assert_eq!(sealed, module(&names, &expected));
    assert_eq!(trap_panics(&sealed), Ok((sealed.clone(), count)));
}

#[test]
fn long_bodies_keep_their_multibyte_sizes() {
    let long = vec![7; 300];
    let names = ["core[1]::panicking::panic", "a"];
    let (sealed, _) = trap_panics(&module(&names, &[&long, &long])).unwrap();
    assert_eq!(sealed, module(&names, &[TRAP, &long]));
}

#[test]
fn a_panic_hook_a_renamed_runtime_or_damage_stops_the_build() {
    for listener in [
        "std[2]::panicking::set_hook",
        "tracing_core[3]::dispatcher::set_global_default",
        "log[4]::set_logger",
    ] {
        let names = ["core[1]::panicking::panic", listener];
        assert!(trap_panics(&module(&names, &[BODY; 2])).is_err());
    }
    assert!(trap_panics(&module(&["a", "b"], &[BODY; 2])).is_err());
    let good = module(&["core[1]::panicking::panic"], &[BODY]);
    for n in 0..good.len() - 1 {
        // A cut inside the trailing custom section, too, must not pass.
        assert!(
            trap_panics(&good[..n]).is_err() || is_boundary(&good, n),
            "{n}"
        );
    }
}

// Two imports, then the exports of a function, the memory and a table.
fn bound(rows: [(&str, &str); 2], exports: [&str; 3], custom: bool) -> Vec<u8> {
    let mut import = vec![2];
    for (from, name) in rows {
        text(&mut import, from);
        text(&mut import, name);
        import.extend([0, 5]);
    }
    let mut export = vec![3];
    for (kind, name) in (0..).zip(exports) {
        text(&mut export, name);
        export.extend([[0, 2, 1][kind], 9]);
    }
    let mut out = [HEAD.to_vec(), wrap(2, &import), wrap(7, &export)].concat();
    if custom {
        out.extend(wrap(0, b"\x09producers\0"));
    }
    out.extend(wrap(11, &[0]));
    out
}

const GLUE: &str = r#"
    const ret = wasm.game_frame(this.__wbg_ptr, now); // wasm.game_frame
    wasm.game_frame_rate(); let m = wasm.memory.buffer;
    __wbg_log_1a: function(arg0) { getObject(arg0); },
    __wbg_log_1ab: function(arg0) { wasm.__wbindgen_free(arg0); },
    "./client_web_bg.js": import0,"#;

#[test]
fn bindings_shrink_in_step_with_their_glue() {
    let path = "./client_web_bg.js";
    let long = bound(
        [(path, "__wbg_log_1a"), (path, "__wbg_log_1ab")],
        ["game_frame", "memory", "__wbindgen_free"],
        true,
    );
    let glue = GLUE.replace("wasm.game_frame_rate(); ", "");
    let (module, text) = shorten(&long, &glue).unwrap();
    assert_eq!(
        module,
        bound([("a", "a"), ("a", "b")], ["a", "memory", "b"], false)
    );
    let expected = glue
        .replace("wasm.game_frame", "wasm.a")
        .replace("wasm.__wbindgen_free", "wasm.b")
        .replace("__wbg_log_1ab: ", "b: ")
        .replace("__wbg_log_1a: ", "a: ")
        .replace("\"./client_web_bg.js\": ", "a: ");
    assert_eq!(text, expected);
    // A binding the module and the glue do not share stops the build.
    assert!(shorten(&long, GLUE).is_err());
    assert!(shorten(&long, &glue.replace("__wbg_log_1a:", "x:")).is_err());
    let foreign = bound([(path, "x"), ("env", "y")], ["a", "memory", "b"], true);
    assert!(shorten(&foreign, &glue).is_err());
}

#[test]
fn generated_names_are_unique_identifiers() {
    let names: BTreeSet<_> = (0..5000).map(short).collect();
    assert_eq!(names.len(), 5000);
    assert!(
        names
            .iter()
            .all(|n| n.bytes().all(|b| b.is_ascii_alphabetic()))
    );
    assert_eq!(
        (short(0), short(51), short(52)),
        ("a".into(), "Z".into(), "aa".into())
    );
}

fn is_boundary(module: &[u8], n: usize) -> bool {
    let mut at = HEAD.len();
    while at < n {
        let mut rest = &module[at + 1..];
        let before = rest.len();
        let size = leb(&mut rest).unwrap();
        at += 1 + before - rest.len() + size;
    }
    at == n
}
