//! Copy managed static files and allowlisted runtime assets into the WASM bundle.
use std::{
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    path::{Path, PathBuf},
};
#[path = "shader_bundle.rs"]
mod shader_bundle;

pub(super) fn publish_shaders(root: &Path, dist: &Path) -> Result<(), String> {
    let source = shader_bundle::sources(&root.join("crates/client-web/src/render3d"))
        .map_err(|e| format!("assemble shaders: {e}"))?;
    fs::write(
        dist.join("assets/shaders.bin"),
        shader_bundle::pack(source.as_bytes()),
    )
    .map_err(|e| format!("publish shaders: {e}"))?;
    publish_wgsl(root, dist).map_err(|e| format!("publish WGSL: {e}"))
}

// Use an explicit inventory. Retired stages must not survive a republish.
fn publish_wgsl(root: &Path, dist: &Path) -> std::io::Result<()> {
    let src = root.join("assets/shaders_wgsl").canonicalize()?;
    let output = dist.join("assets").canonicalize()?.join("shaders_wgsl");
    if output == src || src.starts_with(&output) || output.starts_with(&src) {
        return Err(std::io::ErrorKind::InvalidInput.into());
    }
    if output.try_exists()? {
        fs::remove_dir_all(&output)?;
    }
    fs::create_dir(&output)?;
    for stage in [
        "common_frame",
        "sky",
        "world",
        "hero",
        "botanical",
        "water_fx",
        "spell_fx",
        "cull_and_particles",
        "cinema_frame",
        "cinema_shadows",
        "cinema_surface",
        "cinema_world",
        "cinema_pbr",
        "cinema_hero",
        "cinema_botanical",
        "cinema_water",
        "cinema_grass",
        "cinema_atmosphere",
        "cinema_depth",
        "cinema_clouds",
        "cinema_reflections",
        "cinema_bloom",
        "cinema_lens",
        "cinema_grade",
    ] {
        let name = format!("{stage}.wgsl");
        fs::copy(src.join(&name), output.join(name))?;
    }
    Ok(())
}

pub(super) fn publish_frontend(root: &Path, dist: &Path) -> Result<(), String> {
    let source = root.join("crates/client-web");
    let frontend = source
        .join("static")
        .canonicalize()
        .map_err(|e| e.to_string())?;
    let parent = dist.canonicalize().map_err(|e| e.to_string())?;
    if parent.starts_with(&frontend) || frontend.parent() == Some(&parent) {
        return Err("frontend output overlaps client source".into());
    }
    for name in ["css", "js"] {
        let input = frontend.join(name);
        let output = dist.join(name);
        if !input.is_dir() {
            return Err(format!("missing static/{name}"));
        }
        if output.try_exists().map_err(|e| e.to_string())? {
            fs::remove_dir_all(&output).map_err(|e| format!("clean {}: {e}", output.display()))?;
        }
        copy_tree(&input, &output).map_err(|e| format!("publish {name}: {e}"))?;
    }
    fs::copy(source.join("index.html"), dist.join("index.html"))
        .map_err(|e| format!("copy index.html: {e}"))?;
    if dist.join("js/gpu/graphics_ui.js").is_file() {
        let labels = graphics_catalog(root)?;
        fs::write(dist.join("js/gpu/locales.tsv"), labels).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn copy_tree(input: &Path, output: &Path) -> std::io::Result<()> {
    fs::create_dir_all(output)?;
    for item in fs::read_dir(input)? {
        let item = item?;
        let kind = item.file_type()?;
        let target = output.join(item.file_name());
        if kind.is_dir() {
            copy_tree(&item.path(), &target)?;
        } else if kind.is_file() && target.extension().is_none_or(|ext| ext != "mjs") {
            fs::copy(item.path(), target)?;
        }
    }
    Ok(())
}

// Recover the small first-frame bridge cost from indentation. Keep every line
// break and comment. Template literals and continued strings can contain
// significant leading spaces, so leave those entire modules alone.
fn unindent_script(source: &str) -> String {
    if source.contains('`') || source.contains("\\\n") || source.contains("\\\r") {
        return source.to_owned();
    }
    source
        .split_inclusive('\n')
        .map(|line| line.trim_start_matches([' ', '\t']))
        .collect()
}

// Versioned scripts are immutable for a year. A cached wasm-bindgen module
// cannot be mixed with a newer binary or a different shader ABI. Give the
// complete published module graph one content revision, including imports in
// unchanged modules. Leave unrelated media URLs and WGSL bytes untouched.
pub(super) fn version_runtime(dist: &Path) -> std::io::Result<()> {
    let mut files = vec![
        dist.join("index.html"),
        dist.join("client_web.js"),
        dist.join("client_web_bg.wasm"),
    ];
    for dir in ["js", "css", "assets/shaders_wgsl"] {
        collect_code(&dist.join(dir), &mut files)?;
    }
    files.sort();
    let mut revision = DefaultHasher::new();
    for path in &files {
        path.strip_prefix(dist)
            .map_err(std::io::Error::other)?
            .hash(&mut revision);
        fs::read(path)?.hash(&mut revision);
    }
    let tag = revision.finish();
    for path in files {
        if !matches!(
            path.extension().and_then(|s| s.to_str()),
            Some("js" | "html")
        ) {
            continue;
        }
        let original = fs::read_to_string(&path)?;
        let mut code = if path.starts_with(dist.join("js")) {
            unindent_script(&original)
        } else {
            original.clone()
        };
        for ext in ["js", "css", "wasm", "wgsl", "tsv"] {
            let prefix = format!(".{ext}?v=");
            code = code.replace(&prefix, &format!("{prefix}{tag:016x}-"));
        }
        if code != original {
            fs::write(path, code)?;
        }
    }
    Ok(())
}

fn collect_code(dir: &Path, files: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let path = entry.path();
        if kind.is_dir() {
            collect_code(&path, files)?;
        } else if kind.is_file()
            && matches!(
                path.extension().and_then(|s| s.to_str()),
                Some("js" | "css" | "wgsl" | "tsv")
            )
        {
            files.push(path);
        }
    }
    Ok(())
}

// Both files are required at bootstrap. Never let a retired copy mask an
// incomplete export, even when building over an existing dist directory.
const ACT_ONE: [&str; 4] = [
    "equipment_act1_ext_pack.glb",
    "equipment_act1_ext_meta.json",
    "mounts_pack.glb",
    "mounts_meta.json",
];

pub(super) fn copy_runtime_assets(root: &Path, dist: &Path) -> Result<(), String> {
    let src_dir = root.join("assets/runtime");
    if !src_dir.is_dir() {
        return Err("missing assets/runtime".to_owned());
    }
    let dst_dir = dist.join("assets");
    fs::create_dir_all(&dst_dir).map_err(|e| format!("mkdir dist/assets: {e}"))?;
    publish_sensory(&src_dir, &dst_dir).map_err(|e| format!("publish audio and textures: {e}"))?;
    if src_dir.join("textures/pbr_4k").is_dir() {
        let status = std::process::Command::new("python3")
            .arg(root.join("tools/wgsl/publish_pbr.py"))
            .arg(dist)
            .status()
            .map_err(|e| format!("publish PBR: {e}"))?;
        if !status.success() {
            return Err(format!("publish PBR: {status}"));
        }
    }
    for name in ACT_ONE {
        fs::copy(src_dir.join(name), dst_dir.join(name))
            .map_err(|e| format!("publish {name}: {e}"))?;
    }
    for entry in fs::read_dir(&src_dir).map_err(|e| format!("read assets/runtime: {e}"))? {
        let path = entry.map_err(|e| e.to_string())?.path();
        let ext = path.extension().and_then(|e| e.to_str());
        if matches!(ext, Some("glb" | "json" | "webp"))
            && let Some(name) = path.file_name()
            && !ACT_ONE.iter().any(|file| name == *file)
            && name != SPELLS
        {
            fs::copy(&path, dst_dir.join(name))
                .map_err(|e| format!("copy {}: {e}", path.display()))?;
        }
    }
    Ok(())
}

const SPELLS: &str = "spells_72_meta.json";

// Keep the published envelope identical to the asset contract. A separate
// inventory avoids probing for absent recordings on a source-only install.
fn publish_optional(src: &Path, dst: &Path) -> std::io::Result<()> {
    let voices = src.join("audio/voices");
    let out = dst.join("audio/voices");
    let mut names = vec![];
    if voices.is_dir() {
        fs::create_dir_all(&out)?;
        for item in fs::read_dir(voices)? {
            let item = item?;
            let name = item.file_name();
            let Some(stem) = name.to_str().and_then(|n| n.strip_suffix(".m4a")) else {
                continue;
            };
            if item.file_type()?.is_file()
                && !stem.is_empty()
                && stem
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
            {
                fs::copy(item.path(), out.join(&name))?;
                names.push(format!(r#""voices/{stem}.m4a""#));
            }
        }
    }
    names.sort();
    let atlas = "textures/spells_72_atlas.png";
    let spells = src.join(SPELLS).is_file() && src.join(atlas).is_file();
    if spells {
        for file in [SPELLS, atlas] {
            fs::copy(src.join(file), dst.join(file))?;
        }
    } else if dst.join(SPELLS).try_exists()? {
        fs::remove_file(dst.join(SPELLS))?;
    }
    fs::write(
        dst.join("optional.json"),
        format!(r#"{{"spells":{spells},"voices":[{}]}}"#, names.join(",")),
    )
}

fn publish_clips(src: &Path, dst: &Path) -> std::io::Result<()> {
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let target = dst.join(entry.file_name());
        if kind.is_dir() {
            fs::create_dir_all(&target)?;
            publish_clips(&entry.path(), &target)?;
        } else if kind.is_file() && entry.path().extension().is_some_and(|ext| ext == "ogg") {
            fs::copy(entry.path(), target)?;
        }
    }
    Ok(())
}

pub(super) fn publish_sensory(src: &Path, dst: &Path) -> std::io::Result<()> {
    let source = src.canonicalize()?;
    let output = dst.canonicalize()?;
    if output.starts_with(&source) || source.starts_with(&output) {
        return Err(std::io::ErrorKind::InvalidInput.into());
    }
    // Replace both managed trees so stale preview sheets and retired clips disappear.
    for name in ["audio", "textures"] {
        let target = dst.join(name);
        if target.try_exists()? {
            fs::remove_dir_all(&target)?;
        }
    }
    let audio = src.join("audio");
    let output = dst.join("audio");
    fs::create_dir_all(&output)?;
    for index in ["manifest.json", "audio_catalog_v2.json", "voices_meta.json"] {
        fs::copy(audio.join(index), output.join(index))?;
    }
    publish_clips(&audio, &output)?;
    let textures = dst.join("textures");
    fs::create_dir_all(&textures)?;
    for file in [
        "terrain_albedo.png",
        "terrain_normal_ao.png",
        "cloud_mist.png",
        "vfx_sprites.png",
        "foliage_atlas.png",
        "bark_atlas.png",
        "item_icons_atlas.png",
        "monster_portraits_atlas.png",
    ] {
        fs::copy(src.join("textures").join(file), textures.join(file))?;
    }
    let agx = "agx_medium_high.rgba16f";
    if src.join("textures").join(agx).try_exists()? {
        fs::copy(src.join("textures").join(agx), textures.join(agx))?;
    }
    let icons = "item_icons_adr27_atlas.png";
    if src.join("item_icons_adr27_meta.json").try_exists()? {
        fs::copy(src.join("textures").join(icons), textures.join(icons))?;
    }
    publish_optional(src, dst)
}

// This optional table is fetched after first paint. Its language order matches
// the boot catalog and it never expands the generated Rust translation table.
pub(super) fn graphics_catalog(root: &Path) -> Result<String, String> {
    let rows =
        fs::read_to_string(root.join("crates/i18n/locales.tsv")).map_err(|e| e.to_string())?;
    let mut keys = std::collections::BTreeSet::new();
    for row in rows.lines() {
        let columns: Vec<_> = row.split('\t').collect();
        if columns.len() != 6
            || !columns[0].starts_with("graphics_")
            || !keys.insert(columns[0])
            || columns.iter().any(|label| label.trim().is_empty())
        {
            return Err(format!("invalid graphics translation {row}"));
        }
    }
    for name in [
        "quality",
        "low",
        "balanced",
        "cinema4k",
        "output",
        "render",
        "materials",
        "atlas",
        "loading",
        "fallback",
        "active",
        "unavailable",
        "native",
        "scaled",
        "frame",
        "shadows",
    ] {
        if !keys.contains(format!("graphics_{name}").as_str()) {
            return Err(format!("missing graphics translation {name}"));
        }
    }
    Ok(rows)
}

// Share each key across the five columns. The web client indexes slices into
// this file once, before the first HUD label or language switch.
pub(super) fn publish_catalog(root: &Path, dist: &Path) -> Result<(), String> {
    let mut rows = std::collections::BTreeMap::<String, [String; 5]>::new();
    for (column, lang) in ["en", "fr", "es", "pt", "ja"].into_iter().enumerate() {
        let path = root.join(format!("crates/i18n/locales/{lang}.ftl"));
        for line in fs::read_to_string(path).map_err(|e| e.to_string())?.lines() {
            if let Some((key, value)) = line.split_once('=') {
                let row = rows.entry(key.trim().to_owned()).or_default();
                if !row[column].is_empty() || line.contains('\t') {
                    return Err(format!("invalid {lang} entry {key}"));
                }
                value.trim().clone_into(&mut row[column]);
            }
        }
    }
    let mut catalog = String::new();
    for (key, values) in rows {
        if values.iter().any(String::is_empty) {
            return Err(format!("missing translation for {key}"));
        }
        catalog.push_str(&key);
        for value in values {
            catalog.push('\t');
            catalog.push_str(&value);
        }
        catalog.push('\n');
    }
    fs::write(dist.join("assets/locales.tsv"), catalog).map_err(|e| e.to_string())
}

/// `f32::clamp` prints both limits when the compiler cannot order them. That
/// message alone keeps the whole float formatter in the module.
pub(super) fn links_float_formatter(module: &[u8]) -> bool {
    const PANIC: &[u8] = b"either was NaN";
    module.windows(PANIC.len()).any(|bytes| bytes == PANIC)
}
