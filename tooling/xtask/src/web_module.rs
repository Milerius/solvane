//! Binary edits around Binaryen: end diagnostics that nobody can read, then
//! shorten the binding names.
//!
//! The page installs no panic hook, so core formats a message, discards it and
//! traps. Trapping at the entry point keeps that behavior and lets Binaryen drop
//! the texts, the source locations and their formatters.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

/// Module path of every wasm-bindgen import.
const BINDINGS: &str = "./client_web_bg.js";

/// Runtime functions declared `-> !`, plus all of `core::panicking`.
const DIVERGING: [&str; 17] = [
    "alloc::alloc::handle_alloc_error",
    "alloc::raw_vec::capacity_overflow",
    "alloc::raw_vec::handle_error",
    "core::cell::lazy::panic_poisoned",
    "core::cell::panic_already_borrowed",
    "core::cell::panic_already_mutably_borrowed",
    "core::num::imp::int_sqrt::panic_for_negative_argument",
    "core::option::expect_failed",
    "core::option::unwrap_failed",
    "core::result::unwrap_failed",
    "core::slice::copy_from_slice_impl::len_mismatch_fail",
    "core::slice::index::slice_index_fail",
    "core::slice::sort::shared::smallsort::panic_on_ord_violation",
    "core::str::slice_error_fail",
    "core::str::slice_error_fail_rt",
    "std::panicking::panic_with_hook",
    "std::panicking::resume_unwind",
];
/// Text for a panic, or for a log line without a listener. Their only callers
/// are the panic in `Schedule::run`, the `B0001` and `B0002` panics and one
/// `warn!`, which evaluates its arguments only for a subscriber.
const UNREAD: [&str; 3] = [
    "<bevy_ecs::query::access::AccessConflicts>::format_conflict_list",
    "<bevy_ecs::schedule::error::ScheduleBuildError>::to_string",
    "<bevy_ecs::schedule::error::ScheduleBuildWarning>::to_string",
];
/// Linking one of these gives the text a reader.
const LISTENERS: [&str; 4] = [
    "log::set_logger",
    "log::set_logger_racy",
    "std::panicking::set_hook",
    "tracing_core::dispatcher::set_global_default",
];
/// No locals, `unreachable`, `end`.
const TRAP: [u8; 3] = [0, 0x00, 0x0b];

fn leb(input: &mut &[u8]) -> Option<usize> {
    let mut value = 0;
    for shift in (0..35).step_by(7) {
        let (&byte, rest) = input.split_first()?;
        *input = rest;
        value |= usize::from(byte & 127) << shift;
        if byte < 128 {
            return Some(value);
        }
    }
    None
}

fn put(out: &mut Vec<u8>, mut n: usize) {
    while n > 127 {
        out.push(n.to_le_bytes()[0] | 128);
        n >>= 7;
    }
    out.push(n.to_le_bytes()[0]);
}

fn take<'a>(input: &mut &'a [u8], n: usize) -> Option<&'a [u8]> {
    let (head, tail) = input.split_at_checked(n)?;
    *input = tail;
    Some(head)
}

fn vector<'a>(input: &mut &'a [u8]) -> Option<&'a [u8]> {
    let n = leb(input)?;
    take(input, n)
}

/// Section or name map: an ID byte, then a sized body.
fn sections(mut input: &[u8]) -> Option<Vec<(u8, &[u8])>> {
    let mut list = vec![];
    while !input.is_empty() {
        let id = take(&mut input, 1)?[0];
        list.push((id, vector(&mut input)?));
    }
    Some(list)
}

/// wasm-bindgen imports functions only. They take the first indices.
fn imports(mut body: &[u8]) -> Option<usize> {
    let count = leb(&mut body)?;
    for _ in 0..count {
        vector(&mut body)?;
        vector(&mut body)?;
        if take(&mut body, 1)? != [0] {
            return None;
        }
        leb(&mut body)?;
    }
    Some(count)
}

/// `core[1a2b]::option::unwrap_failed` without the crate disambiguators.
fn path(name: &[u8]) -> String {
    let name = String::from_utf8_lossy(name);
    let mut parts = name.split('[');
    let mut path = parts.next().unwrap_or_default().to_owned();
    path.extend(parts.map(|part| part.split_once(']').map_or(part, |(_, rest)| rest)));
    path
}

fn names(mut body: &[u8]) -> Option<Vec<(usize, String)>> {
    if vector(&mut body)? != b"name" {
        return Some(vec![]);
    }
    let mut list = vec![];
    for (id, mut map) in sections(body)? {
        if id == 1 {
            for _ in 0..leb(&mut map)? {
                list.push((leb(&mut map)?, path(vector(&mut map)?)));
            }
        }
    }
    Some(list)
}

fn patch(mut code: &[u8], targets: &BTreeSet<usize>) -> Option<Vec<u8>> {
    let count = leb(&mut code)?;
    let mut out = vec![];
    put(&mut out, count);
    for i in 0..count {
        let body = vector(&mut code)?;
        let body = if targets.contains(&i) { &TRAP } else { body };
        write_vector(&mut out, body);
    }
    Some(out)
}

/// `a` to `Z`, then `aa`. No reserved word is a hazard, all uses are properties.
fn short(mut n: usize) -> String {
    const LETTERS: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
    let mut name = String::new();
    loop {
        name.insert(0, LETTERS[n % 52].into());
        if n < 52 {
            return name;
        }
        n = n / 52 - 1;
    }
}

/// Replace the body of every panic entry point and count them.
pub fn trap_panics(module: &[u8]) -> Result<(Vec<u8>, usize), &'static str> {
    const DAMAGED: &str = "damaged WASM module";
    let (magic, rest) = module.split_at_checked(8).ok_or(DAMAGED)?;
    let sections = sections(rest).ok_or(DAMAGED)?;
    let mut first = 0;
    let mut targets = BTreeSet::new();
    for &(id, body) in &sections {
        match id {
            0 => {
                for (index, path) in names(body).ok_or(DAMAGED)? {
                    let path = path.as_str();
                    if LISTENERS.contains(&path) {
                        return Err("a panic hook or logger reads the texts, remove the trap");
                    }
                    if path.starts_with("core::panicking::")
                        || DIVERGING.contains(&path)
                        || UNREAD.contains(&path)
                    {
                        targets.insert(index.checked_sub(first).ok_or(DAMAGED)?);
                    }
                }
            }
            2 => first = imports(body).ok_or("the page must import functions only")?,
            _ => {}
        }
    }
    if targets.is_empty() {
        return Err("no panic entry point found, was the runtime renamed?");
    }
    let mut out = magic.to_vec();
    for (id, body) in sections {
        out.push(id);
        if id == 10 {
            write_vector(&mut out, &patch(body, &targets).ok_or(DAMAGED)?);
        } else {
            write_vector(&mut out, body);
        }
    }
    Ok((out, targets.len()))
}

/// Give every import and export except the memory a short name, in the module
/// and in its glue, and drop the custom sections. wasm-bindgen repeats a module
/// path and a hashed name for each import.
pub fn shorten(module: &[u8], glue: &str) -> Result<(Vec<u8>, String), &'static str> {
    const DAMAGED: &str = "damaged WASM module";
    let (magic, rest) = module.split_at_checked(8).ok_or(DAMAGED)?;
    let mut out = magic.to_vec();
    let mut glue = glue.to_owned();
    for (id, body) in sections(rest).ok_or(DAMAGED)? {
        let body = match id {
            0 => continue,
            2 => shorten_imports(body, &mut glue)?,
            7 => {
                let (body, names) = shorten_exports(body).ok_or(DAMAGED)?;
                glue = rename_uses(&glue, &names).ok_or("the glue calls an unknown export")?;
                body
            }
            _ => body.to_vec(),
        };
        out.push(id);
        write_vector(&mut out, &body);
    }
    Ok((out, glue))
}

fn write_vector(out: &mut Vec<u8>, body: &[u8]) {
    put(out, body.len());
    out.extend_from_slice(body);
}

fn shorten_imports(mut body: &[u8], glue: &mut String) -> Result<Vec<u8>, &'static str> {
    const MISMATCH: &str = "module and glue disagree on an import";
    let mut replace = |old: String, new: String| {
        (glue.matches(&old).count() == 1).then(|| *glue = glue.replace(&old, &new))
    };
    let count = leb(&mut body).ok_or(MISMATCH)?;
    let mut out = vec![];
    put(&mut out, count);
    for i in 0..count {
        let from = vector(&mut body).ok_or(MISMATCH)?;
        let name = vector(&mut body).and_then(|name| str::from_utf8(name).ok());
        let name = name.ok_or(MISMATCH)?;
        if from != BINDINGS.as_bytes() || take(&mut body, 1) != Some(&[0]) {
            return Err("the page must import binding functions only");
        }
        replace(format!(" {name}: "), format!(" {}: ", short(i))).ok_or(MISMATCH)?;
        write_vector(&mut out, b"a");
        write_vector(&mut out, short(i).as_bytes());
        out.push(0);
        put(&mut out, leb(&mut body).ok_or(MISMATCH)?);
    }
    replace(format!("\"{BINDINGS}\": "), "a: ".into()).ok_or(MISMATCH)?;
    Ok(out)
}

fn shorten_exports(mut body: &[u8]) -> Option<(Vec<u8>, BTreeMap<&str, String>)> {
    let count = leb(&mut body)?;
    let mut names = BTreeMap::new();
    let mut out = vec![];
    put(&mut out, count);
    for _ in 0..count {
        let name = str::from_utf8(vector(&mut body)?).ok()?;
        // Hosts read the memory from the instance.
        let new = if name == "memory" {
            name.into()
        } else {
            short(names.len())
        };
        write_vector(&mut out, new.as_bytes());
        if new != name {
            names.insert(name, new);
        }
        out.extend(take(&mut body, 1)?);
        put(&mut out, leb(&mut body)?);
    }
    Some((out, names))
}

/// Rename each `wasm.name` of the glue.
fn rename_uses(glue: &str, names: &BTreeMap<&str, String>) -> Option<String> {
    let mut parts = glue.split("wasm.");
    let mut out = parts.next()?.to_owned();
    for part in parts {
        let end = part.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'));
        let (name, rest) = part.split_at(end.unwrap_or(part.len()));
        out.push_str("wasm.");
        out.push_str(if name == "memory" {
            name
        } else {
            names.get(name)?
        });
        out.push_str(rest);
    }
    Some(out)
}

/// Rewrite the optimized module and its glue in place.
pub fn rename(wasm: &Path, glue: &Path) -> Result<(), String> {
    let module = fs::read(wasm).map_err(|e| format!("read WASM: {e}"))?;
    let text = fs::read_to_string(glue).map_err(|e| format!("read glue: {e}"))?;
    let (module, text) = shorten(&module, &text)?;
    fs::write(wasm, module).map_err(|e| format!("write WASM: {e}"))?;
    fs::write(glue, text).map_err(|e| format!("write glue: {e}"))
}

/// Rewrite the module in place, before any optimization.
pub fn seal(wasm: &Path) -> Result<(), String> {
    let module = fs::read(wasm).map_err(|e| format!("read WASM: {e}"))?;
    let (sealed, count) = trap_panics(&module)?;
    println!("panic entry points trapped: {count}");
    fs::write(wasm, sealed).map_err(|e| format!("write WASM: {e}"))
}

#[cfg(test)]
mod tests;
