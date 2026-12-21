//! Shared by the native shader tests and the web publisher. GLSL remains an
//! independently cacheable art asset. One separator survives the LZSS pass.
use std::{fs, io, path::Path};

pub fn sources(root: &Path) -> io::Result<String> {
    let mut sources = Vec::new();
    let read = |file: &str| {
        let path = root.join(file);
        fs::read_to_string(path)
    };
    let visibility = read("visibility.glsl")?;
    let shore = read("shore.glsl")?;
    let climate = read("climate.glsl")?;
    for name in [
        "sky.frag",
        "motion.glsl",
        "botanical.frag",
        "botanical.vert",
        "world.vert",
        "light.frag",
        "hero.vert",
        "fx.vert",
        "fx.frag",
    ] {
        let mut shader = String::new();
        let source = if name == "motion.glsl" {
            read("wind.glsl")? + "\n" + &read("stroll.glsl")?
        } else {
            read(name)?
        };
        for line in source
            .replace(r#"#include "visibility.glsl""#, &visibility)
            .replace(r#"#include "shore.glsl""#, &shore)
            .replace(r#"#include "climate.glsl""#, &climate)
            .lines()
        {
            let code = line.split_once("//").map_or(line, |(src, _)| src).trim();
            if code.is_empty() {
                continue;
            }
            // Join statements only at unambiguous delimiters. Keep preprocessor
            // directives (especially #version and the HERO branch) on their own lines.
            if code.starts_with('#') && !shader.is_empty() && !shader.ends_with('\n') {
                shader.push('\n');
            }
            shader.push_str(code);
            if code.starts_with('#') || !code.ends_with([';', '{', '}', ',']) {
                shader.push('\n');
            }
        }
        sources.push(shader);
    }
    Ok(sources.join("\0"))
}

// LZSS, four-bit lengths 3..=18 and eleven-bit distances 1..=2048.
const WINDOW: usize = 2048;
const BUCKETS: usize = 4096;

const fn bucket(src: &[u8], i: usize) -> usize {
    let pair = src[i] as usize * 31 + src[i + 1] as usize;
    (pair * 31 + src[i + 2] as usize) % BUCKETS
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "Source position and packed fields fit u16 by construction"
)]
pub fn pack(src: &[u8]) -> Vec<u8> {
    assert!(src.len() < u16::MAX as usize && src.is_ascii());
    // Each bucket points to the latest three-byte prefix. Follow a bounded
    // chain of earlier candidates, using one-based offsets so zero ends it.
    let mut latest = [0_u16; BUCKETS];
    let mut previous = [0_u16; WINDOW];
    let mut out = vec![0; src.len()];
    let (mut i, mut used) = (0, 0);
    while i < src.len() {
        let mut length = 1;
        let mut distance = 0;
        if i + 2 < src.len() {
            let mut next = latest[bucket(src, i)] as usize;
            let mut attempts = 0;
            while next > 0 && i + 1 - next <= WINDOW && attempts < 16 {
                let j = next - 1;
                let mut n = 0;
                while n < 18 && i + n < src.len() && src[j + n] == src[i + n] {
                    n += 1;
                }
                if n >= 3 && n > length {
                    length = n;
                    distance = i - j;
                }
                next = previous[j % WINDOW] as usize;
                attempts += 1;
            }
        }
        if length == 1 {
            out[used] = src[i];
            used += 1;
        } else {
            let code = 0x8000 | ((length - 3) << 11) | (distance - 1);
            let [hi, lo] = (code as u16).to_be_bytes();
            out[used] = hi;
            out[used + 1] = lo;
            used += 2;
        }
        let end = i + length;
        while i < end {
            if i + 2 < src.len() {
                let key = bucket(src, i);
                previous[i % WINDOW] = latest[key];
                latest[key] = (i + 1) as u16;
            }
            i += 1;
        }
    }
    out.truncate(used);
    out
}
