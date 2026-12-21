//! No script state survives an invocation. The only reachable objects are the
//! frozen input table and an empty, frozen environment. Bytecode never crosses IPC.
//!
//! Two guards stop a script. Fuel counts VM safepoints, so its verdict on a loop
//! is the same on an idle and on an overloaded host. The clock bounds real time
//! and only ever says "late", which is not evidence against a script.
use super::{Input, Proposal, Script};
use mlua::{
    Function, Lua, LuaOptions, MultiValue, StdLib, Value, VmState,
    chunk::{ChunkMode, Compiler},
};
use std::{
    cell::Cell,
    rc::Rc,
    time::{Duration, Instant},
};

pub(super) const MEMORY: usize = 4 * 1024 * 1024;
/// In-VM limit for one live hook, inside the supervisor's 5 ms.
pub(super) const INTERRUPT: Duration = Duration::from_millis(2);
/// Safepoints are calls, returns and loop edges. Checked hooks pass under ten.
const FUEL: u32 = 1_000;
const MAX_OPS: usize = 50_000;
/// Fresh-state runs that time a script and confirm that it is pure.
const SAMPLES: usize = 8;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Fault {
    /// Outside the grammar, or refused by the compiler.
    Forbidden(String),
    /// A runtime error, or an answer that Rust does not accept.
    Invalid(String),
    Memory,
    /// Out of fuel. Deterministic.
    Interrupted,
    /// Out of time. Says nothing about the script.
    Deadline,
    /// The module does not define this hook, so Rust keeps its default.
    Absent,
}

impl std::fmt::Display for Fault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Forbidden(reason) | Self::Invalid(reason) => reason,
            Self::Memory => "exceeded the 4 MiB memory limit",
            Self::Interrupted => "exceeded the instruction budget",
            Self::Deadline => "ran out of time",
            Self::Absent => "module does not define this hook",
        })
    }
}

type Result<T> = std::result::Result<T, Fault>;

impl From<mlua::Error> for Fault {
    fn from(error: mlua::Error) -> Self {
        if matches!(error, mlua::Error::MemoryError(_)) {
            Self::Memory
        } else {
            let text = error.to_string();
            Self::Invalid(text.lines().next().unwrap_or_default().to_owned())
        }
    }
}

mod check;
pub(super) use check::check;

pub(super) fn compile(source: &str, script: Script, contexts: &[Input]) -> Result<Vec<u8>> {
    check(source, script, contexts).map_err(Fault::Forbidden)?;
    let code = Compiler::new()
        .set_debug_level(1)
        .compile(source)
        .map_err(|e| Fault::Forbidden(e.to_string()))?;
    // Acyclic, call-free hooks and one module initialization. Every opcode occupies
    // at least one 32-bit word. Charge the complete artifact, including metadata.
    if code.len().div_ceil(4) > MAX_OPS {
        return Err(Fault::Forbidden("compiles to too many instructions".into()));
    }
    Ok(code)
}

struct Guard {
    fuel: Cell<u32>,
    start: Instant,
    limit: Duration,
    tripped: Cell<bool>,
}

struct Sandbox {
    lua: Lua,
    guard: Rc<Guard>,
}

impl Sandbox {
    fn new(fuel: u32, limit: Duration) -> Result<Self> {
        let lua = Lua::new_with(StdLib::NONE, LuaOptions::default())?;
        if lua.used_memory() > MEMORY {
            return Err(Fault::Memory);
        }
        lua.set_memory_limit(MEMORY)?;
        lua.sandbox(true)?;
        // The clock starts here. Building the VM is the host's cost.
        let guard = Rc::new(Guard {
            fuel: Cell::new(fuel),
            start: Instant::now(),
            limit,
            tripped: Cell::new(false),
        });
        let meter = guard.clone();
        lua.set_interrupt(move |_| {
            let left = meter.fuel.get().saturating_sub(1);
            meter.fuel.set(left);
            if left == 0 || meter.start.elapsed() >= meter.limit {
                meter.tripped.set(true);
                return Err(mlua::Error::runtime("stopped"));
            }
            Ok(VmState::Continue)
        });
        Ok(Self { lua, guard })
    }

    /// Prefer the guard's own account over whatever error it caused.
    fn verdict<T>(&self, result: Result<T>) -> Result<T> {
        if self.guard.tripped.get() && self.guard.fuel.get() == 0 {
            Err(Fault::Interrupted)
        } else if self.guard.tripped.get() || self.guard.start.elapsed() >= self.guard.limit {
            Err(Fault::Deadline)
        } else {
            result
        }
    }

    fn load(&self, code: &[u8]) -> Result<Value> {
        let env = self.lua.create_table()?;
        env.set_readonly(true);
        let chunk = self.lua.load(code).set_mode(ChunkMode::Binary);
        self.verdict(chunk.set_environment(env).eval().map_err(Fault::from))
    }

    fn call(&self, module: &Value, input: Input) -> Result<Proposal> {
        self.verdict(self.invoke(module, input))
    }

    fn invoke(&self, module: &Value, input: Input) -> Result<Proposal> {
        let (script, name) = input.hook();
        let hook: Function = match module {
            Value::Function(f) if script.hooks()[0] == name => f.clone(),
            Value::Function(_) => return Err(Fault::Absent),
            Value::Table(t) if t.metatable().is_none() => {
                t.raw_get::<Option<_>>(name)?.ok_or(Fault::Absent)?
            }
            _ => return Err(Fault::Invalid("module is not a set of hooks".into())),
        };
        let ctx = self.lua.create_table()?;
        for (field, value) in input.fields() {
            match (value.as_u64(), value.as_str()) {
                (Some(n), _) => ctx.raw_set(field, n)?,
                (_, Some(word)) => ctx.raw_set(field, word)?,
                _ => return Err(Fault::Invalid("unsupported input field".into())),
            }
        }
        ctx.set_readonly(true);
        let results: MultiValue = hook.call(ctx)?;
        let [answer] = results.as_slices().0 else {
            return Err(Fault::Invalid("returned no single answer".into()));
        };
        let table = check::plain(answer, 0).map_err(Fault::Invalid)?;
        input.decode(table).map_err(Fault::Invalid)
    }
}

/// Run one hook in a new VM. This is the only path that answers the room.
pub(super) fn execute(code: &[u8], input: Input, limit: Duration) -> Result<(Proposal, usize)> {
    let vm = Sandbox::new(FUEL, limit)?;
    let proposal = vm.call(&vm.load(code)?, input)?;
    Ok((proposal, vm.lua.used_memory()))
}

/// Try a batch of the input domain before a script can be published, including
/// branches that would otherwise first run hours later. Returns the number of
/// inputs answered and the median time of a fresh-state hook.
pub(super) fn rehearse(
    code: &[u8],
    contexts: &[Input],
    limit: Duration,
) -> Result<(u32, Duration)> {
    let start = Instant::now();
    let vm = Sandbox::new(FUEL, limit)?;
    let module = vm.load(code)?;
    let mut answers = Vec::with_capacity(contexts.len());
    for &input in contexts {
        // Hooks are pure, so one state can serve them all. Each gets full fuel.
        vm.guard.fuel.set(FUEL);
        match vm.call(&module, input) {
            Ok(answer) => answers.push((input, answer)),
            Err(Fault::Absent) => {}
            Err(Fault::Invalid(reason)) => {
                let name = input.hook().1;
                return Err(Fault::Invalid(format!("hook `{name}`: {reason}")));
            }
            Err(fault) => return Err(fault),
        }
    }
    let mut times = Vec::with_capacity(SAMPLES);
    for &(input, answer) in answers
        .iter()
        .step_by(answers.len().div_ceil(SAMPLES).max(1))
    {
        let sample = Instant::now();
        let left = limit.saturating_sub(start.elapsed());
        if execute(code, input, left)?.0 != answer {
            return Err(Fault::Invalid("answered differently in a new VM".into()));
        }
        times.push(sample.elapsed());
    }
    times.sort_unstable();
    let median = times.get(times.len() / 2).copied().unwrap_or_default();
    Ok((u32::try_from(answers.len()).unwrap_or(u32::MAX), median))
}

/// Loops that only the VM guards can stop, bypassing the author's grammar.
pub(super) fn probe_code() -> Result<Vec<u8>> {
    Compiler::new()
        .compile("return function(ctx) while true do end end")
        .map_err(|e| Fault::Forbidden(e.to_string()))
}

/// Prove both guards on the real VM: fuel with ample time, then time with ample fuel.
pub(super) fn probe(code: &[u8], ample: Duration) -> bool {
    let stop = |fuel, limit| {
        let vm = Sandbox::new(fuel, limit)?;
        vm.call(&vm.load(code)?, Input::Ambient { cycle: 0, crowd: 0 })
    };
    stop(FUEL, ample) == Err(Fault::Interrupted)
        && stop(u32::MAX, INTERRUPT) == Err(Fault::Deadline)
}

#[cfg(test)]
mod tests;
