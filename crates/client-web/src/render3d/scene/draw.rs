use super::{Gl, JsResult, glb};
use web_sys::WebGlVertexArrayObject;
pub struct Draw {
    pub(in crate::render3d) vao: WebGlVertexArrayObject,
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

    pub fn mesh(gl: &Gl, primitives: &[glb::Primitive]) -> JsResult<Vec<Self>> {
        let mut draws = Vec::with_capacity(primitives.len());
        for p in primitives {
            draws.push(Self::upload(gl, p)?);
        }
        Ok(draws)
    }

    fn upload(gl: &Gl, p: &glb::Primitive) -> JsResult<Self> {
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
        Ok(Self {
            vao,
            count: p.count,
            material: p.material,
        })
    }

    pub fn submit_uncovered(&self, gl: &Gl, hidden: &[(i32, i32)]) {
        gl.bind_vertex_array(Some(&self.vao));
        let mut start = 0;
        // Triangle offsets become index counts and byte offsets for u16 indices.
        for &(from, to) in hidden {
            if from * 3 > start {
                gl.draw_elements_with_i32(
                    Gl::TRIANGLES,
                    from * 3 - start,
                    Gl::UNSIGNED_SHORT,
                    start * 2,
                );
            }
            start = to * 3;
        }
        if self.count > start {
            gl.draw_elements_with_i32(
                Gl::TRIANGLES,
                self.count - start,
                Gl::UNSIGNED_SHORT,
                start * 2,
            );
        }
    }

    pub fn submit(&self, gl: &Gl) {
        gl.bind_vertex_array(Some(&self.vao));
        gl.draw_elements_with_i32(Gl::TRIANGLES, self.count, Gl::UNSIGNED_SHORT, 0);
    }
}
