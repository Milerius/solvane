use super::*;
use std::{env, fs, process::Command};

#[test]
fn nine_bilinear_taps_have_unit_gain_and_centered_support() -> Result<(), &'static str> {
    let source = lighting()?;
    assert!(source.contains("for(int i=0;i<9;i++)"));
    assert!(source.contains("textureSize(u_shadow,0)") && source.contains("lit/16."));
    let mut total = 0;
    let mut moment = [0, 0];
    for i in 0_i32..9 {
        let (x, y) = (i % 3 - 1, i / 3 - 1);
        let weight = (2 - x.abs()) * (2 - y.abs());
        total += weight;
        moment[0] += weight * x;
        moment[1] += weight * y;
    }
    assert_eq!((total, moment), (16, [0; 2]));
    Ok(())
}

#[test]
fn offline_shader_pairs_compile_and_link() -> Result<(), Box<dyn std::error::Error>> {
    let hero = hero()?;
    let light = lighting()?;
    let actor = hero_fragment()?;
    let effects = fx_vertex()?;
    let sprites = fx_fragment()?;
    let plants = botanical()?;
    let vertex = world()?;
    let foliage = plant()?;
    let sky = sky()?;
    let programs = [
        (foliage.as_str(), plants.as_str()),
        (foliage.as_str(), LEAF_DEPTH),
        (SKY_VERTEX, &sky),
        (&vertex, DEPTH),
        (&vertex, &light),
        (&hero, DEPTH),
        (&hero, &actor),
        (&effects, &sprites),
    ];
    // Use the exact decompressed programs, including the HERO define.
    let compiler = env::var_os("GLSLANG_VALIDATOR");
    let validator = compiler
        .clone()
        .unwrap_or_else(|| "glslangValidator".into());
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(format!(".shader-test-{}", std::process::id()));
    for (vert, frag) in programs {
        for source in [vert, frag] {
            assert!(source.starts_with("#version 300 es\n"));
            assert_eq!(source.matches("void main(").count(), 1);
            assert_eq!(source.matches('{').count(), source.matches('}').count());
        }
        fs::create_dir(&dir)?;
        let vs = dir.join("program.vert");
        let fs = dir.join("program.frag");
        fs::write(&vs, vert)?;
        fs::write(&fs, frag)?;
        let result = Command::new(&validator)
            .args(["-l", "-q"])
            .arg(&vs)
            .arg(&fs)
            .output();
        fs::remove_dir_all(&dir)?;
        if compiler.is_none()
            && result
                .as_ref()
                .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
        {
            eprintln!("Set GLSLANG_VALIDATOR for offline shader linking");
            continue;
        }
        let output = result?;
        let reflection = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success(),
            "{}{}",
            reflection,
            String::from_utf8_lossy(&output.stderr)
        );
        check_uniforms(vert, frag, &reflection, &light, &actor);
    }
    Ok(())
}

fn check_uniforms(vert: &str, frag: &str, reflection: &str, light: &str, actor: &str) {
    // Missing active uniforms fail renderer construction at startup.
    for name in [
        "u_hero_pos",
        "u_hero_speed",
        "u_gait",
        "u_guide",
        "u_bed",
        "u_lanterns",
        "u_shadow",
        "u_target",
        "keeper",
        "leaves",
        "bark",
        "u_tone",
    ] {
        let declared = match name {
            "u_bed" => frag == light,
            "u_tone" => frag == actor,
            "u_target" => frag == light || frag == actor,
            _ => vert.contains(name) || frag.contains(name),
        };
        if declared {
            assert!(
                reflection
                    .lines()
                    .any(|line| line.starts_with(&format!("{name}:"))),
                "{name} optimized out"
            );
        }
    }
}
