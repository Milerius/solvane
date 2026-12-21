//! The installed modules and their finite input domains form the script ABI.
use super::Input;
use auth::crypto::sha256;
use std::{
    collections::BTreeMap,
    fs,
    io::Read,
    path::{Path, PathBuf},
    sync::Arc,
};

const AMBIENT: &str = "dawnbreak_ambient.luau";
const BELFRY: &str = "belfry_boss_cues.luau";
pub(crate) const ABI: &str = "cosmetic-1/mlua-0.12.2/luau740/4194304/50000/2000/5000";
const INVALID: &str = "invalid script bundle";
type Result<T> = std::result::Result<T, &'static str>;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct Sources(BTreeMap<String, String>);

#[derive(Clone, Default)]
pub(crate) struct Scripts {
    ambient: Option<Arc<str>>,
    belfry: Option<Arc<str>>,
    pub artifacts: BTreeMap<String, [u8; 32]>,
}

impl Scripts {
    pub fn get(&self, input: Input) -> Option<(Arc<str>, [u8; 32])> {
        let (name, source) = match input {
            Input::Ambient { .. } => (AMBIENT, self.ambient.as_ref()?),
            Input::Belfry { .. } => (BELFRY, self.belfry.as_ref()?),
        };
        Some((source.clone(), *self.artifacts.get(name)?))
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.artifacts.keys().map(String::as_str)
    }
}

fn contexts(name: &str) -> Vec<Input> {
    if name == AMBIENT {
        (0..3)
            .flat_map(|cycle| (0..3).map(move |crowd| Input::Ambient { cycle, crowd }))
            .collect()
    } else {
        vec![
            Input::Belfry { from: 1, to: 2 },
            Input::Belfry { from: 1, to: 3 },
            Input::Belfry { from: 2, to: 3 },
        ]
    }
}

fn directory(path: &Path) -> PathBuf {
    std::env::var_os("SOLVANE_SCRIPTS_DIR")
        .map_or_else(|| path.with_file_name("scripts"), PathBuf::from)
}

impl Sources {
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
            if !matches!(name, AMBIENT | BELFRY)
                || !fs::symlink_metadata(&path).is_ok_and(|m| m.is_file() && m.len() <= 65536)
            {
                return Err(INVALID);
            }
            let mut source = String::new();
            fs::File::open(&path)
                .map_err(|_| INVALID)?
                .take(65537)
                .read_to_string(&mut source)
                .map_err(|_| INVALID)?;
            if source.len() > 65536 {
                return Err(INVALID);
            }
            sources.insert(name.to_owned(), source);
        }
        if sources.len() != 2 {
            return Err(INVALID);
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

    // Called only during off-tick preparation. Check every possible immutable
    // input, including branches that would otherwise first run hours later.
    pub fn compile(&self, host: &super::Host) -> Result<Scripts> {
        // Reject malformed syntax in either file before scheduling any VM work.
        for (name, source) in &self.0 {
            if !super::vm::permitted(source, contexts(name)[0]) {
                return Err(INVALID);
            }
        }
        let mut artifacts = BTreeMap::new();
        for (name, source) in &self.0 {
            let source: Arc<str> = Arc::from(source.as_str());
            for input in contexts(name) {
                let digest = host.validate(source.clone(), input).ok_or(INVALID)?;
                if artifacts
                    .insert(name.clone(), digest)
                    .is_some_and(|prior| prior != digest)
                {
                    return Err(INVALID);
                }
            }
        }
        if artifacts.is_empty() {
            return Ok(Scripts::default());
        }
        self.bind(artifacts)
    }

    // Archived sources never grant executable authority. Every invocation is
    // checked and compiled inside the child and matched to its pinned digest.
    pub fn bind(&self, artifacts: BTreeMap<String, [u8; 32]>) -> Result<Scripts> {
        if self.0.len() != 2 || artifacts.len() != 2 {
            return Err(INVALID);
        }
        let source = |name| {
            let text = self.0.get(name).ok_or(INVALID)?;
            if text.len() > 65536 || !artifacts.contains_key(name) {
                return Err(INVALID);
            }
            Ok(Arc::from(text.as_str()))
        };
        Ok(Scripts {
            ambient: Some(source(AMBIENT)?),
            belfry: Some(source(BELFRY)?),
            artifacts,
        })
    }
}
