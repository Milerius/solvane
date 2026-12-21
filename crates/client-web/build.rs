//! Keep the shared packer in xtask's watched tree so the fast publisher
//! rebuilds on format changes. Cargo also watches it for the client checksum.
#[path = "../../tooling/xtask/src/shader_bundle.rs"]
mod shader_bundle;
use std::{
    env, fs, io,
    path::{Path, PathBuf},
};

fn main() -> io::Result<()> {
    for path in [
        "src/render3d",
        "../../tooling/xtask/src/shader_bundle.rs",
        "build.rs",
    ] {
        println!("cargo:rerun-if-changed={path}");
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or(io::ErrorKind::NotFound)?);
    let sources = shader_bundle::sources(Path::new("src/render3d"))?;
    let packed = shader_bundle::pack(sources.as_bytes());
    fs::write(out.join("shaders.glsl"), &sources)?;
    fs::write(out.join("shaders.bin"), &packed)?;
    let checksum = packed
        .iter()
        .fold(0_u32, |s, &b| s.wrapping_mul(31).wrapping_add(b.into()));
    fs::write(
        out.join("shader_version.rs"),
        format!(
            "({}, u32::from_le_bytes({:?}))",
            sources.len(),
            checksum.to_le_bytes()
        ),
    )
}
