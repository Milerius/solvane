//! WebGL ES 3.0 programs. Lighting and material arithmetic use linear RGB.
pub const DEPTH: &str = r"#version 300 es
precision highp float;
void main(){}";

pub const LEAF_DEPTH: &str = r"#version 300 es
precision highp float;
in vec2 uv;
uniform highp int material;
uniform highp sampler2D leaves;
void main(){
    if(material==1 && texture(leaves,uv).a<.45)discard;
}";
mod packed;
pub use packed::{botanical, fx_fragment, fx_vertex, lighting, plant, sky};

pub fn hero() -> Result<String, &'static str> {
    animated(packed::hero()?)
}

pub fn world() -> Result<String, &'static str> {
    animated(packed::world()?)
}

fn animated(shader: String) -> Result<String, &'static str> {
    Ok(variant(shader, &packed::motion()?))
}

fn variant(mut source: String, define: &str) -> String {
    // All variants retain #version on the first line.
    source.insert_str("#version 300 es\n".len(), define);
    source
}

pub fn sky_vertex() -> Result<String, &'static str> {
    Ok(variant(sky()?, "#define SKY_VERTEX\n"))
}

pub fn hero_fragment() -> Result<String, &'static str> {
    Ok(variant(lighting()?, "#define HERO\n"))
}

#[cfg(test)]
mod tests;
