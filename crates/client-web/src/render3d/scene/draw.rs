use super::{Gl, JsResult, Motion, glb};
use crate::render3d::GlStateCache;
use web_sys::WebGlVertexArrayObject;
pub struct Draw {
    pub(in crate::render3d) vao: Option<WebGlVertexArrayObject>,
    pub(in crate::render3d) count: i32,
    pub material: usize,
}

impl Draw {
    pub fn mode(&self, mode: i32) -> i32 {
        if matches!(mode, 8 | 9) && self.material != 0 {
            0
        } else {
            mode
        }
    }

    pub fn mesh(gl: Option<&Gl>, primitives: &[glb::Primitive]) -> JsResult<Vec<Self>> {
        let mut draws = Vec::with_capacity(primitives.len());
        for p in primitives {
            draws.push(Self {
                vao: gl.map(|ctx| Self::upload(ctx, p)).transpose()?,
                count: p.count,
                material: p.material,
            });
        }
        Ok(draws)
    }

    fn upload(gl: &Gl, p: &glb::Primitive) -> JsResult<WebGlVertexArrayObject> {
        let vao = gl.create_vertex_array().ok_or("no VAO")?;
        gl.bind_vertex_array(Some(&vao));
        for (location, bytes) in (0..).zip(p.attributes) {
            if bytes.is_empty() {
                continue;
            }
            let buffer = gl.create_buffer().ok_or("no GL buffer")?;
            gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&buffer));
            let color =
                location == 2 && matches!(p.layout, glb::Layout::Colored | glb::Layout::Botanical);
            gl.buffer_data_with_u8_array(Gl::ARRAY_BUFFER, bytes, Gl::STATIC_DRAW);
            let components = match location {
                0 | 1 => 3,
                3 => 2,
                _ => 4,
            };
            let kind = if color || location >= 4 {
                Gl::UNSIGNED_BYTE
            } else {
                Gl::FLOAT
            };
            gl.enable_vertex_attrib_array(location);
            gl.vertex_attrib_pointer_with_i32(
                location,
                components,
                kind,
                color || location == 5,
                0,
                0,
            );
        }
        let indices = gl.create_buffer().ok_or("no GL buffer")?;
        gl.bind_buffer(Gl::ELEMENT_ARRAY_BUFFER, Some(&indices));
        gl.buffer_data_with_u8_array(Gl::ELEMENT_ARRAY_BUFFER, p.indices, Gl::STATIC_DRAW);
        gl.bind_vertex_array(None);
        Ok(vao)
    }

    // Half-open triangle runs are shared by both renderers, including depth.
    // WebGL2 takes byte offsets, WebGPU takes the index offset directly.
    pub fn uncovered(&self, hidden: &[(i32, i32)], mut draw: impl FnMut(i32, i32)) {
        let mut start = 0;
        for &(from, to) in hidden {
            if from * 3 > start {
                draw(start, from * 3 - start);
            }
            start = to * 3;
        }
        if self.count > start {
            draw(start, self.count - start);
        }
    }

    pub fn submit_uncovered(&self, gl: &GlStateCache, hidden: &[(i32, i32)]) {
        gl.vao(self.vao.as_ref());
        self.uncovered(hidden, |start, count| {
            gl.draw_elements_with_i32(Gl::TRIANGLES, count, Gl::UNSIGNED_SHORT, start * 2);
        });
    }

    pub fn submit(&self, gl: &GlStateCache) {
        self.submit_uncovered(gl, &[]);
    }
}

// Assign the atlas only to exported ground groups. Within a group material
// zero is the dry pigment layer. The other primitives are trim and lights.
pub(super) fn surface_mode(name: &str, motion: Motion) -> i32 {
    match name {
        "Entrance_SunkenBelfry" | "Entrance_SilentCrypt" => 17,
        "Entrance_SunkenBelfry_Fire" | "Entrance_SilentCrypt_Fire" => 6,
        "Entrance_SunkenBelfry_Flags" | "Entrance_SilentCrypt_Flags" => 25,
        "Sanctuary_Ground"
        | "Limestone_Strata"
        | "Resonance_Floor"
        | "Floating_Limestone"
        | "Driftstone_and_Keel"
        | "Awakening_Dais"
        | "Sun_Dew_Meadow"
        | "Four_Limestone_Ramps"
        | "Resonance_Ring"
        | "Initiate_Tally_Forge"
        | "Sky_Pier_Court"
        | "Env_Island"
        | "Bridge_Valdoria_Solmere"
        | "Sea_Arch_Bridge"
        | "Amber_Glade"
        | "Forest_Floor"
        | "Ritual_Circle"
        | "Watchtower_Terrace"
        | "Abbey_Terrace"
        | "Reef" => 8,
        "Honey_Cedar_West"
        | "Honey_Cedar_East"
        | "Village_Quay"
        | "Sky_Pier"
        | "Timber_Footbridge"
        | "Cedar_Jetty"
        | "Bridge_Valdoria_Aethelwood"
        | "Eastern_Cove_Timber_Pier"
        | "Env_Bridge"
        | "Ferry_Quay" => 9,
        "Anim_Canopy" | "Anim_Aethel_Canopy" | "Anim_Solmere_Foliage" | "Env_FoliageStatic" => 10,
        "Sun_Dew_Brook" => 11,
        "Pond_Cascade" | "Southern_Cleft" => 12,
        _ => match motion {
            Motion::Water => 1,
            Motion::Runes | Motion::Monolith(_) => 2,
            Motion::Lanterns => 3,
            Motion::Bay => 5,
            Motion::Fire => 6,
            Motion::Hall => 15,
            _ => 0,
        },
    }
}
