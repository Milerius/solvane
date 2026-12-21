//! No VM state survives an invocation. The only reachable objects are the frozen
//! input table and an empty, frozen environment. Bytecode never crosses IPC.
use super::{Input, Proposal};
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
const INTERRUPT: Duration = Duration::from_millis(2);
const MAX_OPS: usize = 50_000;

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Fault {
    Forbidden,
    Compile,
    Invalid,
    Memory,
    Interrupted,
    Deadline,
}

type Result<T> = std::result::Result<T, Fault>;

impl From<mlua::Error> for Fault {
    fn from(error: mlua::Error) -> Self {
        if matches!(error, mlua::Error::MemoryError(_)) {
            Self::Memory
        } else {
            Self::Invalid
        }
    }
}

mod check;
pub(super) use check::permitted;

pub(super) fn compile(source: &str, input: Input) -> Result<Vec<u8>> {
    if !permitted(source, input) {
        return Err(Fault::Forbidden);
    }
    let code = Compiler::new()
        .set_debug_level(0)
        .compile(source)
        .map_err(|_| Fault::Compile)?;
    // Acyclic, call-free body and one module initialization. Every opcode occupies
    // at least one 32-bit word. Charge the complete artifact, including metadata.
    if code.len().div_ceil(4) > MAX_OPS {
        return Err(Fault::Forbidden);
    }
    Ok(code)
}

struct Sandbox {
    lua: Lua,
    interrupted: Rc<Cell<bool>>,
}

impl Sandbox {
    fn new(start: Instant) -> Result<Self> {
        let lua = Lua::new_with(StdLib::NONE, LuaOptions::default())?;
        if lua.used_memory() > MEMORY {
            return Err(Fault::Memory);
        }
        lua.set_memory_limit(MEMORY)?;
        lua.sandbox(true)?;
        let interrupted = Rc::new(Cell::new(false));
        let flag = interrupted.clone();
        lua.set_interrupt(move |_| {
            if start.elapsed() >= INTERRUPT {
                flag.set(true);
                return Err(mlua::Error::runtime("deadline"));
            }
            Ok(VmState::Continue)
        });
        Ok(Self { lua, interrupted })
    }

    fn invoke(&self, code: &[u8], input: Input) -> Result<Proposal> {
        let env = self.lua.create_table()?;
        env.set_readonly(true);
        let ctx = self.lua.create_table()?;
        match input {
            Input::Ambient { cycle, crowd } => {
                ctx.raw_set("cycle", cycle)?;
                ctx.raw_set("crowd", crowd)?;
            }
            Input::Belfry { from, to } => {
                ctx.raw_set("from", from)?;
                ctx.raw_set("to", to)?;
            }
        }
        ctx.set_readonly(true);
        let hook: Function = self
            .lua
            .load(code)
            .set_mode(ChunkMode::Binary)
            .set_environment(env)
            .eval()?;
        let results: MultiValue = hook.call(ctx)?;
        if results.len() != 1 {
            return Err(Fault::Invalid);
        }
        let Some(Value::Table(t)) = results.front() else {
            return Err(Fault::Invalid);
        };
        if t.metatable().is_some() {
            return Err(Fault::Invalid);
        }
        let mut fields = t.pairs::<Value, Value>();
        let (key, value) = fields.next().ok_or(Fault::Invalid)??;
        if fields.next().is_some() {
            return Err(Fault::Invalid);
        }
        let Value::String(key) = key else {
            return Err(Fault::Invalid);
        };
        match (input, key.as_bytes().as_ref(), value) {
            (Input::Ambient { .. }, b"bark", Value::Integer(v @ 0..=2)) => {
                Ok(Proposal::Bark(u8::try_from(v).map_err(|_| Fault::Invalid)?))
            }
            (Input::Belfry { .. }, b"taunt", Value::String(s)) => match s.as_bytes().as_ref() {
                b"npc_ambient_bellkeeper" => Ok(Proposal::Bellkeeper),
                b"mob_bell_archon" => Ok(Proposal::Archon),
                _ => Err(Fault::Invalid),
            },
            _ => Err(Fault::Invalid),
        }
    }
}

pub(super) fn execute(code: &[u8], input: Input) -> Result<(Proposal, usize)> {
    let started = Instant::now();
    let vm = Sandbox::new(started)?;
    let result = vm.invoke(code, input);
    if vm.interrupted.get() {
        return Err(Fault::Interrupted);
    }
    let proposal = result?;
    if started.elapsed() >= INTERRUPT {
        return Err(Fault::Deadline);
    }
    Ok((proposal, vm.lua.used_memory()))
}

// Exercise the real VM interrupt, bypassing only the author's acyclic grammar.
pub(super) fn probe_code() -> Result<Vec<u8>> {
    Compiler::new()
        .compile("return function(ctx) while true do end end")
        .map_err(|_| Fault::Compile)
}

pub(super) fn probe(code: &[u8]) -> bool {
    execute(code, Input::Ambient { cycle: 0, crowd: 0 }) == Err(Fault::Interrupted)
}

#[cfg(test)]
mod tests;
