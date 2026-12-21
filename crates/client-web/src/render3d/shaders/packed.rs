//! Web builds fetch the same compressed sources exercised by the native tests.
const VERSION: (usize, u32) = include!(concat!(env!("OUT_DIR"), "/shader_version.rs"));
const WINDOW: usize = 2048;

fn unpack(bytes: &[u8]) -> Result<String, &'static str> {
    let checksum = bytes
        .iter()
        .fold(0_u32, |s, &b| s.wrapping_mul(31).wrapping_add(b.into()));
    if checksum != VERSION.1 {
        return Err("shader mismatch");
    }
    let mut source = Vec::with_capacity(VERSION.0);
    let mut input = bytes.iter().copied();
    while let Some(hi) = input.next() {
        if hi < 128 {
            source.push(hi);
        } else {
            let lo = input.next().ok_or("short shader")?;
            let code = usize::from(u16::from_be_bytes([hi, lo]));
            let start = source
                .len()
                .checked_sub(code % WINDOW + 1)
                .ok_or("bad shader")?;
            let length = ((code >> 11) & 15) + 3;
            // A match can extend into the bytes it just copied.
            for i in start..start + length {
                source.push(source[i]);
            }
        }
    }
    if source.len() != VERSION.0 {
        return Err("bad shader length");
    }
    String::from_utf8(source).map_err(|_| "invalid shader")
}

#[cfg(target_arch = "wasm32")]
static SHADERS: std::sync::OnceLock<String> = std::sync::OnceLock::new();

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn install_shaders(bytes: &[u8]) -> crate::JsResult {
    SHADERS
        .set(unpack(bytes)?)
        .map_err(|_| "duplicate shaders".into())
}

fn source(index: usize) -> Result<String, &'static str> {
    #[cfg(target_arch = "wasm32")]
    let sources = SHADERS.get().ok_or("missing shaders")?;
    #[cfg(not(target_arch = "wasm32"))]
    let sources = unpack(include_bytes!(concat!(env!("OUT_DIR"), "/shaders.bin")))?;
    sources
        .split('\0')
        .nth(index)
        .map(str::to_owned)
        .ok_or("missing shader")
}

macro_rules! shader {
    ($name:ident, $index:literal) => {
        pub fn $name() -> Result<String, &'static str> {
            source($index)
        }
    };
}
shader!(sky, 0);
shader!(motion, 1);
shader!(botanical, 2);
shader!(plant, 3);
shader!(world, 4);
shader!(lighting, 5);
shader!(hero, 6);
shader!(fx_vertex, 7);
shader!(fx_fragment, 8);

#[test]
fn bundle_matches_all_compiled_sources_and_rejects_stale_bytes() -> Result<(), &'static str> {
    let bytes = include_bytes!(concat!(env!("OUT_DIR"), "/shaders.bin"));
    assert_eq!(
        unpack(bytes)?,
        include_str!(concat!(env!("OUT_DIR"), "/shaders.glsl"))
    );
    assert!(unpack(&bytes[1..]).is_err());
    Ok(())
}

#[test]
fn shaders_round_trip_exactly() -> Result<(), &'static str> {
    let fragment = lighting()?;
    let common = fragment
        .strip_prefix("#version 300 es\n")
        .ok_or("missing version")?;
    assert_eq!(
        super::hero_fragment()?,
        format!("#version 300 es\n#define HERO\n{common}")
    );
    hero()?;
    fx_vertex()?;
    fx_fragment()?;
    Ok(())
}
