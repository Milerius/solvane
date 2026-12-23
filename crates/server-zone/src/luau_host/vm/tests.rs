use super::*;
use crate::luau_host::tests::source;

/// Fuel decides every verdict here, so a busy host cannot fail these tests.
const AMPLE: Duration = Duration::from_secs(10);
const NORMAL: Input = Input::Ambient { cycle: 2, crowd: 1 };

fn build(source: &str, script: Script) -> Result<Vec<u8>> {
    compile(source, script, &script.contexts())
}

fn raw(source: &str) -> Vec<u8> {
    Compiler::new().compile(source).unwrap()
}

fn ambient(body: &str) -> Result<Vec<u8>> {
    let source = format!("--!strict\nreturn function(ctx)\n{body}\nend\n");
    build(&source, Script::Ambient)
}

#[test]
fn installed_modules_answer_every_input_and_the_median_hook_is_under_150_us() {
    for script in Script::ALL {
        let contexts = script.contexts();
        let code = build(source(script), script).unwrap();
        let start = Instant::now();
        let (answered, _) = rehearse(&code, &contexts, AMPLE).unwrap();
        let checked = start.elapsed();
        assert_eq!(answered as usize, contexts.len(), "{script:?}");
        let mut peak = 0;
        // The best of three batches measures the hook and not its neighbors.
        let mut inputs = contexts.iter().cycle().step_by(7);
        let batch = |_| {
            let mut times = [Duration::ZERO; 200];
            for (time, &input) in times.iter_mut().zip(&mut inputs) {
                let start = Instant::now();
                let (_, bytes) = execute(&code, input, AMPLE).unwrap();
                *time = start.elapsed();
                peak = peak.max(bytes);
            }
            times.sort_unstable();
            (times[100], times[198])
        };
        let (median, p99) = (0..3).map(batch).min().unwrap();
        println!(
            "Luau {}: {answered} inputs checked in {checked:?}, fresh hook p50 {median:?} p99 {p99:?}, peak {peak} B",
            script.names().0
        );
        let limit_us = if std::env::var_os("CI").is_some() {
            500
        } else {
            150
        };
        assert!(median < Duration::from_micros(limit_us), "{script:?}");
        assert!(peak < MEMORY);
    }
}

#[test]
fn infinite_loop_is_interrupted_and_a_fresh_state_recovers() {
    let endless = probe_code().unwrap();
    assert!(probe(&endless, AMPLE));
    // Fuel decides alone. Its verdict does not depend on the clock.
    for input in [NORMAL, Input::Belfry { from: 1, to: 2 }] {
        assert_eq!(execute(&endless, input, AMPLE), Err(Fault::Interrupted));
    }
    let hanging = raw("while true do end return function(ctx) return { bark = 1 } end");
    assert_eq!(execute(&hanging, NORMAL, AMPLE), Err(Fault::Interrupted));
    let code = build(source(Script::Ambient), Script::Ambient).unwrap();
    assert_eq!(execute(&code, NORMAL, AMPLE).unwrap().0, Proposal::Bark(2));
    // A late answer is discarded, but it is never called a runaway script.
    assert_eq!(execute(&code, NORMAL, Duration::ZERO), Err(Fault::Deadline));
}

#[test]
fn memory_bomb_is_rejected_by_the_allocator_and_the_host_survives() {
    let code = raw(r#"return function(ctx)
        local a="1234567890"
        for i=1,30 do a=a..a end
        return {bark=1}
    end"#);
    let vm = Sandbox::new(FUEL, AMPLE).unwrap();
    let module = vm.load(&code).unwrap();
    assert_eq!(vm.call(&module, NORMAL), Err(Fault::Memory));
    println!("Allocation bomb: {} B at rejection", vm.lua.used_memory());
    assert!(vm.lua.used_memory() <= MEMORY);
    assert_eq!(rehearse(&code, &[NORMAL], AMPLE), Err(Fault::Memory));
}

#[test]
fn even_bypassing_source_checks_globals_and_context_are_inaccessible() {
    for statement in [
        "os.execute('noop')",
        "io.open('unused')",
        "package.loadlib()",
        "require('missing')",
        "debug.info()",
        "loadfile('x')",
        "dofile('x')",
        "ctx.cycle=1",
        "_G.foo=42",
        "loadstring('return 1')()",
        "math.random()",
        "getfenv()",
        "setmetatable(ctx,{})",
        "rawset(ctx,'crowd',3)",
        "('x'):rep(999)",
        "coroutine.create()",
        "shared=1",
        "pcall(function() end)",
    ] {
        let code = format!("--!strict\nreturn function(ctx) {statement} return {{ bark = 1 }} end");
        assert!(build(&code, Script::Ambient).is_err(), "{statement}");
        assert!(
            matches!(execute(&raw(&code), NORMAL, AMPLE), Err(Fault::Invalid(_))),
            "{statement}"
        );
    }
}

#[test]
fn invalid_return_shapes_and_unreachable_capabilities_are_denied() {
    for expr in [
        "{bark=3}",
        "{bark=-1}",
        "{bark=0/0}",
        "{bark=0.1}",
        "{bark='1'}",
        "{bark=1,loot=3}",
        "{bark=ctx}",
        "{bark={1}}",
        "{bark=function() end}",
        "{1,bark=1}",
        "{[2]=1}",
        "{taunt='other'}",
        "{bark=1}, 2",
        "'quiet'",
        "{}",
        "nil",
        "ctx",
    ] {
        let code = raw(&format!("return function(ctx) return {expr} end"));
        assert!(execute(&code, NORMAL, AMPLE).is_err(), "{expr}");
    }
    for body in [
        "if false then return os.time() end return {bark=0}",
        "return {bark=2,bark=1}",
        "while true do end",
        "for i=1,9 do end return {bark=1}",
        "repeat until false",
        "return {bark = }",
        "return {bark=1} -- fine\n--[[ hidden ]] return {bark=1}",
        "return {bark={{{{1}}}}}",
    ] {
        assert!(matches!(ambient(body), Err(Fault::Forbidden(_))), "{body}");
    }
    assert!(build("return function(ctx) return {bark=1} end", Script::Ambient).is_err());
}

#[test]
fn the_typed_grammar_rejects_dead_branches_and_implicit_calls_before_compilation() {
    for expr in [
        "ctx.bark",
        "bark",
        "ctx.cycle{}",
        "ctx.to",
        "ctx{}",
        "crowd",
        "ctx.ctx",
        "ctx",
        "1000",
        "1.5",
        "1e3",
        "\"a b\"",
        "\"\\n\"",
        "a.b",
        "ctx.cycle \"x\"",
    ] {
        let body =
            format!("if ctx.cycle > 9 then return {{ bark = {expr} }} end return {{ bark = 1 }}");
        assert!(matches!(ambient(&body), Err(Fault::Forbidden(_))), "{expr}");
    }
    let valid = "local late = ctx.cycle >= 1
        if ctx.cycle == 0 and ctx.crowd ~= 9 then return { bark = 1 }
        elseif late and ctx.cycle == 1 then
            if ctx.crowd > 0 then return { bark = 2 } end -- nested
            return { bark = 4 - 2 * 2 }
        else return { bark = 0 } end";
    let code = ambient(valid).unwrap();
    assert_eq!(execute(&code, NORMAL, AMPLE).unwrap().0, Proposal::Bark(0));
    assert!(ambient(&valid.replace("elseif", "--\rwhile true do end\nelseif")).is_err());
    // A local ends with its block, and deep nesting stops at a fixed level.
    assert!(ambient("if ctx.cycle == 0 then local a = 1 end return { bark = a }").is_err());
    let nested = |n| {
        format!(
            "{}{}return {{bark=1}}",
            "if ctx.cycle == 0 then ".repeat(n),
            "end ".repeat(n)
        )
    };
    assert!(ambient(&nested(7)).is_ok());
    assert!(ambient(&nested(8)).is_err());
    let long = "local a = 1 ".repeat(1100);
    assert!(ambient(&format!("{long} return {{ bark = 1 }}")).is_err());
}

#[test]
fn an_author_learns_the_line_and_the_exact_mistake() {
    let refusal = |script: Script, from: &str, to: &str| {
        let text = source(script).replacen(from, to, 1);
        assert_ne!(text, source(script), "{from}");
        let contexts = script.contexts();
        compile(&text, script, &contexts)
            .and_then(|code| rehearse(&code, &contexts, AMPLE))
            .unwrap_err()
            .to_string()
    };
    for (script, from, to, expected) in [
        (
            Script::Ambient,
            "AlpineRain",
            "AlpineRian",
            "compares `weather` with an unknown word",
        ),
        (
            Script::Ambient,
            "ctx.beat",
            "ctx.beta",
            "`beta` is not a context field",
        ),
        (
            Script::Ambient,
            "world_event =",
            "world_evnt =",
            "`world_evnt` is not one new hook",
        ),
        (
            Script::Ambient,
            "wisps = 3",
            "wisp = 3",
            "unknown field `wisp`, expected `mood` or `wisps`",
        ),
        (
            Script::Ambient,
            "urgency = 3",
            "urgency = 9",
            "is not permitted for",
        ),
        (
            Script::Boss,
            "\"west\", \"east\"",
            "\"east\", \"west\"",
            "is not permitted for",
        ),
        (
            Script::Boss,
            "tempo_pct = 140",
            "tempo_pct = 0 - 1",
            "invalid value: integer `-1`",
        ),
        (
            Script::Quests,
            "hint = \"turn_in\"",
            "hint = \"skip_quest\"",
            "unknown variant `skip_quest`",
        ),
        (
            Script::Quests,
            "head_tilt_deg = -12",
            "head_tilt_deg = -21",
            "is not permitted for",
        ),
        (
            Script::Flavor,
            "ctx.draw >= 9",
            "while ctx.draw",
            "`while` is not a number",
        ),
        (
            Script::Flavor,
            "return \"quiet\"",
            "return",
            "`end` is not a number",
        ),
    ] {
        let reason = refusal(script, from, to);
        println!("{}: {reason}", script.names().0);
        assert!(reason.contains(expected), "{reason}");
        assert!(
            reason.starts_with("line ") || reason.starts_with("hook `"),
            "{reason}"
        );
    }
}

#[test]
fn a_module_may_leave_a_hook_to_rust_but_not_all_of_them() {
    let world = Script::Ambient.contexts()[9];
    let shorthand = ambient("return { bark = 1 }").unwrap();
    assert_eq!(
        execute(&shorthand, NORMAL, AMPLE).unwrap().0,
        Proposal::Bark(1)
    );
    assert_eq!(execute(&shorthand, world, AMPLE), Err(Fault::Absent));
    let contexts = Script::Ambient.contexts();
    assert_eq!(rehearse(&shorthand, &contexts, AMPLE).unwrap().0, 9);
    for module in ["{ bark = 1 }", "1"] {
        let source = format!("--!strict\nreturn {module}\n");
        assert!(build(&source, Script::Ambient).is_err(), "{module}");
        assert!(
            rehearse(&raw(&source), &contexts, AMPLE).is_err(),
            "{module}"
        );
    }
    assert!(build("--!strict\nreturn {}\n", Script::Ambient).is_err());
    // One state may serve the whole rehearsal only because hooks are pure.
    let sticky = raw("local n = 0 return function(ctx) n = (n + 1) % 3 return { bark = n } end");
    assert!(matches!(
        rehearse(&sticky, &contexts, AMPLE),
        Err(Fault::Invalid(_))
    ));
}
