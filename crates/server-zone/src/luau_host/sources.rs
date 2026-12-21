//! The installed modules and their finite input domains form the script ABI.
use super::{Host, Input, Refusal, Script, vm};
use crate::content_reload::WORKER_FAILED;
use auth::crypto::sha256;
use std::{
    collections::BTreeMap,
    fs,
    io::Read,
    path::{Path, PathBuf},
    sync::Arc,
};

/// Schema, VM, memory, instruction words, fuel, then hook and load budgets in us.
pub(crate) const ABI: &str = "proposal-2/mlua-0.12.2/luau740/4194304/50000/1000/2000/5000/500000";
/// Archives written before typed gameplay proposals. Their rules stay valid,
/// their cosmetic cues fall back to Rust.
pub(crate) const LEGACY_ABI: &str = "cosmetic-1/mlua-0.12.2/luau740/4194304/50000/2000/5000";
const INVALID: &str = "invalid script bundle";
const MAX_SCRIPT: u64 = 65_536;
type Result<T> = std::result::Result<T, &'static str>;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Sources(BTreeMap<String, String>);

#[derive(Clone, Default)]
pub(crate) struct Scripts {
    sources: BTreeMap<String, Arc<str>>,
    pub artifacts: BTreeMap<String, [u8; 32]>,
}

impl Scripts {
    /// Installed sources under one digest, without compiling them.
    #[cfg(test)]
    pub fn fixture(digest: [u8; 32]) -> Self {
        let named = |s: Script| s.names().0.to_owned();
        Self {
            sources: Script::ALL
                .map(|s| (named(s), super::tests::source(s).into()))
                .into(),
            artifacts: Script::ALL.map(|s| (named(s), digest)).into(),
        }
    }

    pub fn get(&self, input: Input) -> Option<(Arc<str>, [u8; 32])> {
        let (file, _) = input.hook().0.names();
        Some((self.sources.get(file)?.clone(), *self.artifacts.get(file)?))
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.artifacts.keys().map(String::as_str)
    }
}

fn directory(path: &Path) -> PathBuf {
    std::env::var_os("SOLVANE_SCRIPTS_DIR")
        .map_or_else(|| path.with_file_name("scripts"), PathBuf::from)
}

fn read(path: &Path) -> Option<String> {
    let info = fs::symlink_metadata(path).ok()?;
    if !info.is_file() || info.len() > MAX_SCRIPT {
        return None;
    }
    let mut source = String::new();
    let mut file = fs::File::open(path).ok()?.take(MAX_SCRIPT + 1);
    file.read_to_string(&mut source).ok()?;
    (source.len() as u64 <= MAX_SCRIPT).then_some(source)
}

/// Tell the author where and why, and the caller which file.
fn rejected(script: Script, reason: &str) -> &'static str {
    let (file, summary) = script.names();
    eprintln!("Luau rejected {file}: {reason}. The live bundle is unchanged");
    summary
}

impl Sources {
    /// Every `*.luau` file in the directory must be a known module, and every
    /// module must be present. A half-saved directory is not a bundle.
    pub fn read(path: &Path) -> Result<Self> {
        if std::env::var("SOLVANE_LUAU").as_deref() == Ok("off") {
            return Ok(Self::default());
        }
        let root = directory(path);
        match fs::symlink_metadata(&root) {
            Err(e)
                if e.kind() == std::io::ErrorKind::NotFound
                    && std::env::var_os("SOLVANE_SCRIPTS_DIR").is_none() =>
            {
                return Ok(Self::default());
            }
            Ok(m) if m.is_dir() => {}
            _ => return Err(INVALID),
        }
        let mut sources = BTreeMap::new();
        for entry in fs::read_dir(root).map_err(|_| INVALID)? {
            let path = entry.map_err(|_| INVALID)?.path();
            if path.extension().is_none_or(|e| e != "luau") {
                continue;
            }
            let name = path.file_name().and_then(|n| n.to_str()).ok_or(INVALID)?;
            Script::named(name).ok_or("unknown script module")?;
            sources.insert(name.to_owned(), read(&path).ok_or("unreadable script")?);
        }
        if sources.len() != Script::ALL.len() {
            return Err("missing script module");
        }
        Ok(Self(sources))
    }

    pub fn fingerprint(&self, tables: [u8; 32]) -> [u8; 32] {
        if self.0.is_empty() {
            return tables;
        }
        let mut bytes = tables.to_vec();
        for (name, source) in &self.0 {
            bytes.extend(sha256(name.as_bytes()));
            bytes.extend(sha256(source.as_bytes()));
        }
        sha256(&bytes)
    }

    // Called only during off-tick preparation. One bad module refuses the whole
    // bundle, so the four files can never be mixed across generations.
    pub fn compile(&self, host: &Host) -> Result<Scripts> {
        let mut modules = Vec::new();
        // Reject malformed syntax in any file before scheduling any VM work.
        for (name, source) in &self.0 {
            let script = Script::named(name).ok_or(INVALID)?;
            vm::check(source, script, &script.contexts())
                .map_err(|reason| rejected(script, &reason))?;
            modules.push((script, source));
        }
        let mut artifacts = BTreeMap::new();
        for (script, source) in modules {
            let digest = host
                .validate(script, Arc::from(source.as_str()))
                .map_err(|refusal| match refusal {
                    Refusal::Script(reason) => rejected(script, &reason),
                    Refusal::Lost => rejected(script, "the script worker is unavailable"),
                    // Transient. The watcher backs off and tries again.
                    Refusal::Busy => WORKER_FAILED,
                })?;
            artifacts.insert(script.names().0.to_owned(), digest);
        }
        if artifacts.is_empty() {
            return Ok(Scripts::default());
        }
        self.bind(artifacts)
    }

    // Archived sources never grant executable authority. The worker checks and
    // compiles them again, and only the pinned digest may answer.
    pub fn bind(&self, artifacts: BTreeMap<String, [u8; 32]>) -> Result<Scripts> {
        let complete = self.0.len() == Script::ALL.len()
            && self.0.keys().eq(artifacts.keys())
            && self.0.iter().all(|(name, source)| {
                Script::named(name).is_some() && source.len() as u64 <= MAX_SCRIPT
            });
        if !complete {
            return Err(INVALID);
        }
        let sources = self
            .0
            .iter()
            .map(|(name, source)| (name.clone(), Arc::from(source.as_str())))
            .collect();
        Ok(Scripts { sources, artifacts })
    }
}
