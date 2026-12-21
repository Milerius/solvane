//! WebGL ES 3.0 programs. Lighting and material arithmetic use linear RGB.
pub const SKY_VERTEX: &str = r"#version 300 es
out vec2 uv;
void main(){
    uv=vec2((gl_VertexID<<1)&2, gl_VertexID&2);
    gl_Position=vec4(uv*2.-1.,1.,1.);
}";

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

fn animated(mut shader: String) -> Result<String, &'static str> {
    shader.insert_str("#version 300 es\n".len(), &packed::motion()?);
    Ok(shader)
}

pub fn hero_fragment() -> Result<String, &'static str> {
    // Both programs compile the same lighting code. GLSL requires #version first.
    const VERSION: &str = "#version 300 es\n";
    let mut source = lighting()?;
    source.insert_str(VERSION.len(), "#define HERO\n");
    Ok(source)
}

#[cfg(test)]
mod tests;
