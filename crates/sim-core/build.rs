//! Bake the Blender export without a runtime JSON decoder or a Cargo dependency.

use std::{env, error::Error, process::Command};

fn main() -> Result<(), Box<dyn Error>> {
    let source = "../../assets/runtime/dawnbreak_v2_meta.json";
    println!("cargo:rerun-if-changed={source}");
    println!("cargo:rerun-if-changed=bake_isle.py");
    let status = Command::new("python3")
        .args(["-B", "bake_isle.py", source])
        .arg(env::var("OUT_DIR")?)
        .status()?;
    if !status.success() {
        return Err("invalid Dawnbreak export".into());
    }
    Ok(())
}
