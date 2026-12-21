use super::*;
const BARK: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../data/scripts/dawnbreak_ambient.luau"
));
const CUE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../data/scripts/belfry_boss_cues.luau"
));
const NORMAL: Input = Input::Ambient { cycle: 2, crowd: 1 };

#[test]
fn metered_ambient_and_belfry_proposals_are_fast_and_typed() {
    let code = compile(BARK, NORMAL).unwrap();
    let mut samples = Vec::with_capacity(1000);
    let mut peak = 0;
    let mut fallbacks = 0;
    for _ in 0..1000 {
        let start = Instant::now();
        let response = execute(&code, NORMAL);
        let elapsed = start.elapsed();
        // Keep preempted calls in the measured distribution. A deadline must
        // discard all output, never retry the invocation or return a late cue.
        samples.push(elapsed.as_nanos());
        match response {
            Ok((output, bytes)) => {
                assert_eq!(output, Proposal::Bark(2));
                peak = peak.max(bytes);
            }
            Err(Fault::Deadline | Fault::Interrupted) => {
                assert!(elapsed >= INTERRUPT);
                fallbacks += 1;
            }
            Err(other) => panic!("unexpected failure on valid Luau: {other:?}"),
        }
    }
    samples.sort_unstable();
    println!(
        "Luau fresh state + callback (1000): p50 {} ns p99 {} ns max {} ns, max post-call VM {} B, {fallbacks} deadline fallbacks",
        samples[499], samples[989], samples[999], peak
    );
    assert!(samples[989] < 1_000_000);
    assert!(peak < MEMORY);
    let transition = Input::Belfry { from: 2, to: 3 };
    let cue = compile(CUE, transition).unwrap();
    assert_eq!(execute(&cue, transition).unwrap().0, Proposal::Archon);
    let change = Input::Belfry { from: 1, to: 2 };
    assert_eq!(execute(&cue, change).unwrap().0, Proposal::Bellkeeper);
}

#[test]
fn infinite_loop_is_interrupted_and_a_fresh_state_recovers() {
    let loop_code = probe_code().unwrap();
    let start = Instant::now();
    assert!(probe(&loop_code));
    println!(
        "Infinite-loop VM self-test caught in {} us",
        start.elapsed().as_micros()
    );
    let code = compile(BARK, NORMAL).unwrap();
    assert_eq!(execute(&code, NORMAL).unwrap().0, Proposal::Bark(2));
}

#[test]
fn memory_bomb_is_rejected_by_allocator_or_deadline_and_host_survives() {
    let code = Compiler::new()
        .compile(
            r#"return function(ctx)
        local a="1234567890"
        for i=1,30 do a=a..a end
        return {bark=1}
    end"#,
        )
        .unwrap();
    let start = Instant::now();
    let vm = Sandbox::new(start).unwrap();
    let rejection = vm.invoke(&code, NORMAL).unwrap_err();
    println!(
        "Allocation bomb: {rejection:?}, {} B at rejection after {} us",
        vm.lua.used_memory(),
        start.elapsed().as_micros()
    );
    assert!(vm.lua.used_memory() <= MEMORY);
    assert!(rejection == Fault::Memory || vm.interrupted.get());
}

#[test]
fn even_bypassing_source_checks_globals_and_context_are_inaccessible() {
    for statement in [
        "os.execute('noop')",
        "io.open('unused')",
        "package.loadlib()",
        "require('missing')",
        "debug.info()",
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
        assert!(compile(&code, NORMAL).is_err(), "{statement}");
        let bytes = Compiler::new().compile(code).unwrap();
        assert!(execute(&bytes, NORMAL).is_err(), "{statement}");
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
        "{taunt='other'}",
        "{bark=1}, 2",
        "{}",
        "nil",
        "ctx",
    ] {
        let body = format!("return function(ctx) return {expr} end");
        assert!(
            execute(&Compiler::new().compile(body).unwrap(), NORMAL).is_err(),
            "{expr}"
        );
    }
    for body in [
        "--!strict\nreturn function(ctx) if false then return os.time() end return {bark=0} end",
        "--!strict\nreturn function(ctx) return {bark=2,bark=1} end",
        "--!strict\nreturn function(ctx) while true do end end",
        "--!strict\nreturn function(ctx) return {bark = } end",
        "return function(ctx) return {bark=1} end",
    ] {
        assert!(compile(body, NORMAL).is_err());
    }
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
    ] {
        let source = format!(
            "--!strict\nreturn function(ctx) if ctx.cycle > 9 then return {{ bark = {expr} }} end return {{ bark = 1 }} end"
        );
        assert_eq!(compile(&source, NORMAL), Err(Fault::Forbidden), "{expr}");
    }
    let valid = "--!strict\nreturn function(ctx)
        if ctx.cycle == 0 then return { bark = 1 }
        elseif ctx.cycle == 1 then return { bark = 2 }
        else return { bark = 0 } end end";
    let code = compile(valid, NORMAL).unwrap();
    assert_eq!(execute(&code, NORMAL).unwrap().0, Proposal::Bark(0));
    assert!(!permitted(
        &valid.replace("elseif", "--\rwhile true do end\nelseif"),
        NORMAL
    ));
}
