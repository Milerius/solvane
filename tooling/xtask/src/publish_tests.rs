use super::publish::publish_sensory;
use super::*;

struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn refreshes_nested_static_files_and_drops_stale_entries_only_in_managed_trees()
-> Result<(), String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(format!("publish-test-{}", std::process::id()));
    fs::create_dir_all(&path).map_err(|e| e.to_string())?;
    let scratch = Scratch(path);
    let src = scratch.0.join("crates/client-web");
    let dist = scratch.0.join("dist");
    for dir in ["static/js/ui", "static/css"] {
        fs::create_dir_all(src.join(dir)).map_err(|e| e.to_string())?;
    }
    fs::create_dir_all(dist.join("assets")).map_err(|e| e.to_string())?;
    for file in ["index.html", "static/js/ui/app.js", "static/css/app.css"] {
        fs::write(src.join(file), file).map_err(|e| e.to_string())?;
    }
    assert!(publish_frontend(&scratch.0, &src.join("static")).is_err());
    publish_frontend(&scratch.0, &dist)?;
    for file in [
        "js/ui/old.js",
        "css/old.css",
        "assets/keep.glb",
        "client_web.js",
    ] {
        fs::write(dist.join(file), "old").map_err(|e| e.to_string())?;
    }
    publish_frontend(&scratch.0, &dist)?;
    for file in ["js/ui/app.js", "css/app.css"] {
        assert_eq!(
            fs::read_to_string(dist.join(file)).map_err(|e| e.to_string())?,
            format!("static/{file}")
        );
    }
    assert!(dist.join("index.html").is_file());
    assert!(!dist.join("js/ui/old.js").exists());
    assert!(!dist.join("css/old.css").exists());
    assert!(dist.join("assets/keep.glb").is_file());
    assert!(dist.join("client_web.js").is_file());
    Ok(())
}

#[test]
fn sensory_assets_replace_stale_trees_and_publish_only_runtime_textures() -> std::io::Result<()> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(format!("sensory-test-{}", std::process::id()));
    fs::create_dir_all(&path)?;
    let scratch = Scratch(path);
    let src = scratch.0.join("assets/runtime");
    let dst = scratch.0.join("dist/assets");
    for dir in [&src, &dst] {
        fs::create_dir_all(dir.join("textures"))?;
        fs::create_dir_all(dir.join("audio/steps"))?;
    }
    fs::write(dst.join("audio/old.ogg"), "retired")?;
    fs::write(dst.join("textures/stale_preview.png"), "old")?;
    fs::write(src.join("audio/manifest.json"), "{}")?;
    fs::write(src.join("audio/audio_catalog_v2.json"), "v2")?;
    fs::write(src.join("audio/voices_meta.json"), "envelopes")?;
    fs::create_dir_all(src.join("audio/music"))?;
    fs::create_dir_all(src.join("audio/monsters"))?;
    fs::write(src.join("audio/music/theme.ogg"), "loop")?;
    fs::write(src.join("audio/monsters/boss.ogg"), "hit")?;
    fs::write(src.join("audio/monsters/preview.wav"), "studio")?;
    fs::write(src.join("audio/steps/water.ogg"), "water")?;
    fs::write(src.join("textures/nature_v2_showcase.png"), "studio")?;
    fs::write(src.join("textures/vfx_preview.png"), "studio")?;
    let maps = MAPS;
    for name in maps {
        fs::write(src.join("textures").join(name), name)?;
    }
    assert!(publish_sensory(&src, &src).is_err());
    let packs = [
        "world_dawnbreak_v2.glb",
        "dawnbreak_v2_foliage.glb",
        "dawnbreak_v2_meta.json",
        "equipment_sets_pack.glb",
        "equipment_sets_meta.json",
        "equipment_act1_ext_pack.glb",
        "equipment_act1_ext_meta.json",
        "mounts_pack.glb",
        "mounts_meta.json",
        "item_icons_adr27_meta.json",
        "monster_portraits_meta.json",
        "dungeon_belfry.glb",
        "dungeon_belfry_meta.json",
        "act1_cast_pack.glb",
    ];
    for name in packs {
        fs::write(src.join(name), name)?;
    }
    fs::write(src.join("world_preview.png"), "studio")?;
    copy_runtime_assets(&scratch.0, &scratch.0.join("dist")).map_err(std::io::Error::other)?;
    for name in packs {
        assert_eq!(fs::read_to_string(dst.join(name))?, name);
    }
    for name in ["mounts_pack.glb", "equipment_act1_ext_meta.json"] {
        fs::remove_file(src.join(name))?;
        assert!(copy_runtime_assets(&scratch.0, &scratch.0.join("dist")).is_err());
        fs::write(src.join(name), name)?;
    }
    assert!(!dst.join("world_preview.png").exists());
    assert!(!dst.join("audio/old.ogg").exists());
    assert_eq!(
        fs::read_to_string(dst.join("audio/audio_catalog_v2.json"))?,
        "v2"
    );
    assert_eq!(
        fs::read_to_string(dst.join("audio/music/theme.ogg"))?,
        "loop"
    );
    assert_eq!(
        fs::read_to_string(dst.join("audio/monsters/boss.ogg"))?,
        "hit"
    );
    assert!(!dst.join("audio/monsters/preview.wav").exists());
    assert_eq!(
        fs::read_to_string(dst.join("audio/steps/water.ogg"))?,
        "water"
    );
    assert_eq!(fs::read_to_string(dst.join("audio/manifest.json"))?, "{}");
    assert_eq!(fs::read_dir(dst.join("textures"))?.count(), maps.len());
    for name in maps {
        assert_eq!(fs::read_to_string(dst.join("textures").join(name))?, name);
    }
    check_optional_assets(&src, &dst)?;
    Ok(())
}

fn check_optional_assets(src: &Path, dst: &Path) -> std::io::Result<()> {
    let meta = "spells_72_meta.json";
    let atlas = "textures/spells_72_atlas.png";
    let inventory = || fs::read_to_string(dst.join("optional.json"));
    let absent = r#"{"spells":false,"voices":[]}"#;
    assert_eq!(inventory()?, absent);
    assert_eq!(
        fs::read_to_string(dst.join("audio/voices_meta.json"))?,
        "envelopes"
    );
    fs::create_dir(src.join("audio/voices"))?;
    fs::write(src.join("audio/voices/elder_1.m4a"), "speech")?;
    fs::write(src.join("audio/voices/elder.aiff"), "master")?;
    fs::write(src.join("audio/music/local.m4a"), "not a voice")?;
    fs::write(src.join(meta), "{}")?;
    fs::write(src.join(atlas), "paint")?;
    publish_sensory(src, dst)?;
    assert_eq!(
        inventory()?,
        r#"{"spells":true,"voices":["voices/elder_1.m4a"]}"#
    );
    assert_eq!(
        fs::read_to_string(dst.join("audio/voices/elder_1.m4a"))?,
        "speech"
    );
    assert!(!dst.join("audio/voices/elder.aiff").exists());
    assert!(!dst.join("audio/music/local.m4a").exists());
    assert!(dst.join(meta).is_file() && dst.join(atlas).is_file());
    fs::remove_dir_all(src.join("audio/voices"))?;
    fs::remove_file(src.join(atlas))?;
    publish_sensory(src, dst)?;
    assert_eq!(inventory()?, absent);
    assert!(!dst.join("audio/voices/elder_1.m4a").exists());
    assert!(!dst.join(meta).exists() && !dst.join(atlas).exists());
    Ok(())
}

#[test]
fn web_catalog_preserves_all_five_languages_and_rejects_mismatched_keys() -> std::io::Result<()> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(format!("catalog-test-{}", std::process::id()));
    fs::create_dir_all(&path)?;
    let scratch = Scratch(path);
    let src = scratch.0.join("crates/i18n/locales");
    let dst = scratch.0.join("dist");
    fs::create_dir_all(&src)?;
    fs::create_dir_all(dst.join("assets"))?;
    for lang in ["en", "fr", "es", "pt", "ja"] {
        fs::write(
            src.join(format!("{lang}.ftl")),
            format!("z = {lang}\na = 日 = 1\n"),
        )?;
    }
    publish::publish_catalog(&scratch.0, &dst).map_err(std::io::Error::other)?;
    assert_eq!(
        fs::read_to_string(dst.join("assets/locales.tsv"))?,
        "a\t日 = 1\t日 = 1\t日 = 1\t日 = 1\t日 = 1\nz\ten\tfr\tes\tpt\tja\n"
    );
    fs::write(src.join("en.ftl"), "z = en\n")?;
    assert!(publish::publish_catalog(&scratch.0, &dst).is_err());
    Ok(())
}

#[test]
fn runtime_urls_track_the_wasm_and_shader_abi_as_one_revision() -> std::io::Result<()> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(format!("runtime-revision-{}", std::process::id()));
    fs::create_dir_all(&path)?;
    let scratch = Scratch(path);
    let dist = &scratch.0;
    for dir in ["js/gpu", "css", "assets/shaders_wgsl"] {
        fs::create_dir_all(dist.join(dir))?;
    }
    let publish = |wasm: &[u8], shader: &str| -> std::io::Result<String> {
        for (file, text) in [
            ("index.html", "./js/main.js?v=32 ./css/theme.css?v=32"),
            (
                "js/main.js",
                "../client_web.js?v=32 ./gpu/bridge.js?v=32 ./client_web_bg.wasm?v=32",
            ),
            ("js/gpu/bridge.js", "world.wgsl?v=32 rock.png?v=32"),
            ("css/theme.css", "body{}"),
            ("client_web.js", "bindings"),
            ("assets/shaders_wgsl/world.wgsl", shader),
        ] {
            fs::write(dist.join(file), text)?;
        }
        let template = "  const x = `line\n  with spaces`;";
        let continuation = "  const y = 'line\\\n  with spaces';";
        fs::write(dist.join("js/literal.js"), template)?;
        fs::write(dist.join("js/continued.js"), continuation)?;
        fs::write(dist.join("js/indent.js"), "  f();\n    // keep\n\tg();\n")?;
        fs::write(dist.join("client_web_bg.wasm"), wasm)?;
        publish::version_runtime(dist)?;
        assert_eq!(fs::read_to_string(dist.join("js/literal.js"))?, template);
        assert_eq!(
            fs::read_to_string(dist.join("js/continued.js"))?,
            continuation
        );
        assert_eq!(
            fs::read_to_string(dist.join("js/indent.js"))?,
            "f();\n// keep\ng();\n"
        );
        let index = fs::read_to_string(dist.join("index.html"))?;
        let revision = index
            .split_whitespace()
            .next()
            .and_then(|src| src.split_once("?v="))
            .map_or("", |pair| pair.1);
        assert!(revision.ends_with("-32"));
        assert_eq!(index.matches(revision).count(), 2);
        assert_eq!(
            fs::read_to_string(dist.join("js/main.js"))?
                .matches(revision)
                .count(),
            3
        );
        assert_eq!(
            fs::read_to_string(dist.join("js/gpu/bridge.js"))?,
            format!("world.wgsl?v={revision} rock.png?v=32")
        );
        assert_eq!(
            fs::read_to_string(dist.join("assets/shaders_wgsl/world.wgsl"))?,
            shader
        );
        assert_eq!(fs::read(dist.join("client_web_bg.wasm"))?, wasm);
        Ok(revision.to_owned())
    };
    let initial = publish(b"wasm", "world")?;
    assert_eq!(publish(b"wasm", "world")?, initial);
    assert_ne!(publish(b"wasm", "new world")?, initial);
    assert_ne!(publish(b"wasm2", "world")?, initial);
    Ok(())
}

#[test]
fn publishes_all_external_wgsl_sources_and_drops_retired_stages() -> std::io::Result<()> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(format!("wgsl-test-{}", std::process::id()));
    fs::create_dir_all(&path)?;
    let scratch = Scratch(path);
    let dist = scratch.0.join("dist");
    let output = dist.join("assets/shaders_wgsl");
    fs::create_dir_all(&output)?;
    fs::write(output.join("retired.wgsl"), "old")?;
    fs::write(output.join("hero.wgsl"), "stale")?;
    publish::publish_shaders(&repo_root(), &dist).map_err(std::io::Error::other)?;
    let sources = repo_root().join("assets/shaders_wgsl");
    let mut count = 0;
    for file in fs::read_dir(sources)? {
        let file = file?;
        if file.path().extension().is_some_and(|ext| ext == "wgsl") {
            assert_eq!(
                fs::read(output.join(file.file_name()))?,
                fs::read(file.path())?
            );
            count += 1;
        }
    }
    assert_eq!(count, 23);
    assert_eq!(fs::read_dir(output)?.count(), count);
    Ok(())
}

#[test]
fn renderer_assets_are_required_and_a_republish_replaces_stale_shaders() -> std::io::Result<()> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(format!("shader-test-{}", std::process::id()));
    fs::create_dir_all(&path)?;
    let scratch = Scratch(path);
    let dist = scratch.0.join("dist");
    fs::create_dir_all(dist.join("assets"))?;
    let file = dist.join("assets/shaders.bin");
    fs::write(&file, "stale")?;
    assert!(publish::publish_shaders(&scratch.0, &dist).is_err());
    assert!(copy_runtime_assets(&scratch.0, &dist).is_err());
    publish::publish_shaders(&repo_root(), &dist).map_err(std::io::Error::other)?;
    let compiled = fs::read(&file)?;
    assert!(compiled.starts_with(b"#version 300 es"));
    fs::write(&file, "retired")?;
    publish::publish_shaders(&repo_root(), &dist).map_err(std::io::Error::other)?;
    assert_eq!(fs::read(&file)?, compiled);
    Ok(())
}

const MAPS: [&str; 9] = [
    "terrain_albedo.png",
    "terrain_normal_ao.png",
    "cloud_mist.png",
    "vfx_sprites.png",
    "foliage_atlas.png",
    "bark_atlas.png",
    "item_icons_atlas.png",
    "monster_portraits_atlas.png",
    "item_icons_adr27_atlas.png",
];

#[test]
fn graphics_labels_are_complete_deferred_and_exclude_test_sources() -> std::io::Result<()> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(format!("graphics-test-{}", std::process::id()));
    fs::create_dir_all(&path)?;
    let scratch = Scratch(path);
    let root = repo_root();
    publish_frontend(&root, &scratch.0).map_err(std::io::Error::other)?;
    let labels = publish::graphics_catalog(&root).map_err(std::io::Error::other)?;
    assert_eq!(
        fs::read_to_string(scratch.0.join("js/gpu/locales.tsv"))?,
        labels
    );
    assert!(!scratch.0.join("js/cinema_test.mjs").exists());
    assert!(scratch.0.join("js/gpu/pbr_worker.js").exists());
    fs::create_dir_all(scratch.0.join("crates/i18n"))?;
    let table = scratch.0.join("crates/i18n/locales.tsv");
    for invalid in [
        labels.replace("シネマ 4K", ""),
        labels.repeat(2),
        String::new(),
    ] {
        fs::write(&table, invalid)?;
        assert!(publish::graphics_catalog(&scratch.0).is_err());
    }
    Ok(())
}

#[test]
fn pbr_release_publishes_only_versioned_objects_without_a_transcoder() -> std::io::Result<()> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(format!("pbr-test-{}", std::process::id()));
    fs::create_dir_all(&path)?;
    let scratch = Scratch(path);
    let root = repo_root();
    let result = Command::new("python3")
        .arg(root.join("tools/wgsl/publish_pbr.py"))
        .arg(&scratch.0)
        .env("SOLVANE_PBR_BLOCKS", "0")
        .output()?;
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let dir = scratch.0.join("textures/pbr_4k");
    let pointer = fs::read_to_string(dir.join("release.json"))?;
    let revision = pointer
        .split('"')
        .nth(3)
        .ok_or_else(|| std::io::Error::other("missing revision"))?;
    assert!(revision.len() == 64 && revision.bytes().all(|c| c.is_ascii_hexdigit()));
    assert!(pointer.contains(r#""blocks": null"#));
    let release = dir.join(revision);
    assert_eq!(fs::read_dir(&release)?.count(), 36);
    assert_eq!(
        fs::read(release.join("manifest.json"))?,
        fs::read(dir.join("manifest.json"))?
    );
    assert!(!dir.join("limestone_cobbles_1k_ormh.ktx2").exists());
    assert!(release.join("limestone_cobbles_1k_ormh.ktx2").exists());
    let detail = pointer
        .split_once(r#""world": "#)
        .and_then(|(_, data)| data.split('"').nth(3))
        .ok_or_else(|| std::io::Error::other("missing detail revision"))?;
    assert!(detail.len() == 64 && detail.bytes().all(|c| c.is_ascii_hexdigit()));
    assert_ne!(revision, detail);
    let world = dir.join(detail);
    assert_eq!(fs::read_dir(&world)?.count(), 50);
    assert_eq!(fs::metadata(world.join("detail_64.bin"))?.len(), 349_504);
    for file in [
        "couture_twill_1k_ormh.webp",
        "limestone_ashlar_2k_pigment_xy.webp",
        "veined_leaf_blossom_512_ormh.webp",
    ] {
        assert!(world.join(file).exists());
    }
    Ok(())
}

#[test]
fn a_linked_float_formatter_is_found_anywhere_in_the_module() {
    assert!(!crate::publish::links_float_formatter(
        b"\0asm min > max. min = "
    ));
    assert!(crate::publish::links_float_formatter(
        b"\0asm min > max, or either was NaN. min = "
    ));
}
