//! Context state is shared by the world and turntable. Uniforms belong to
//! individual linked programs and survive program switches.
use super::{Gl, Program, Uniform};
use std::{cell::Cell, ops::Deref, ptr};
use web_sys::WebGlVertexArrayObject;

#[derive(Default)]
struct Last<T: Copy>(Cell<Option<T>>);

impl<T: Copy + PartialEq> Last<T> {
    fn changed(&self, next: T) -> bool {
        if self.0.get() == Some(next) {
            return false;
        }
        self.0.set(Some(next));
        true
    }
}

pub(super) struct Cached<T: Copy> {
    location: Uniform,
    last: Last<T>,
}

impl<T: Copy> From<Uniform> for Cached<T> {
    fn from(location: Uniform) -> Self {
        Self {
            location,
            last: Last(Cell::new(None)),
        }
    }
}

impl Cached<i32> {
    pub fn set(&self, gl: &Gl, value: i32) {
        if self.last.changed(value) {
            gl.uniform1i(Some(&self.location), value);
        }
    }
}

impl Cached<f32> {
    pub fn set(&self, gl: &Gl, value: f32) {
        if self.last.changed(value) {
            gl.uniform1f(Some(&self.location), value);
        }
    }
}

impl Cached<[f32; 2]> {
    pub fn set(&self, gl: &Gl, value: [f32; 2]) {
        if self.last.changed(value) {
            gl.uniform2f(Some(&self.location), value[0], value[1]);
        }
    }
}

impl Cached<[f32; 3]> {
    pub fn set(&self, gl: &Gl, value: [f32; 3]) {
        if self.last.changed(value) {
            gl.uniform3f(Some(&self.location), value[0], value[1], value[2]);
        }
    }
}

impl Cached<[f32; 4]> {
    pub fn set(&self, gl: &Gl, value: [f32; 4]) {
        if self.last.changed(value) {
            gl.uniform4f(Some(&self.location), value[0], value[1], value[2], value[3]);
        }
    }
}

impl Cached<super::Mat4> {
    pub fn set(&self, gl: &Gl, value: super::Mat4) {
        if self.last.changed(value) {
            super::matrix(gl, &self.location, value);
        }
    }
}

impl Cached<super::Dyes> {
    pub fn set(&self, gl: &Gl, value: &super::Dyes) {
        if self.last.changed(*value) {
            gl.uniform3fv_with_f32_array(Some(&self.location), value.as_flattened());
        }
    }
}

#[derive(Default)]
struct Bindings {
    program_id: Last<usize>,
    vao_id: Last<usize>,
    depth_mask: Last<bool>,
    blend_enabled: Last<bool>,
    cull_enabled: Last<bool>,
}

impl Bindings {
    // Program and VAO handles never move during a draw pass. Invalidate
    // addresses across public calls (asset uploads, turntable resets, moves).
    fn begin(&self) {
        self.program_id.0.take();
        self.vao_id.0.take();
    }
}

pub(super) struct GlStateCache {
    raw: Gl,
    state: Bindings,
}

impl Deref for GlStateCache {
    type Target = Gl;

    fn deref(&self) -> &Gl {
        &self.raw
    }
}

impl GlStateCache {
    pub fn new(raw: Gl) -> Self {
        Self {
            raw,
            state: Bindings::default(),
        }
    }

    pub fn begin(&self) {
        self.state.begin();
    }

    pub fn program(&self, program: &Program) {
        if self.state.program_id.changed(ptr::from_ref(program).addr()) {
            self.raw.use_program(Some(&program.0));
        }
    }

    pub fn vao(&self, vao: Option<&WebGlVertexArrayObject>) {
        if self
            .state
            .vao_id
            .changed(vao.map_or(0, |v| ptr::from_ref(v).addr()))
        {
            self.raw.bind_vertex_array(vao);
        }
    }

    pub fn depth_mask(&self, write: bool) {
        if self.state.depth_mask.changed(write) {
            self.raw.depth_mask(write);
        }
    }

    fn toggle(&self, last: &Last<bool>, cap: u32, on: bool) {
        if last.changed(on) {
            if on {
                self.raw.enable(cap);
            } else {
                self.raw.disable(cap);
            }
        }
    }

    pub fn cull(&self, on: bool) {
        self.toggle(&self.state.cull_enabled, Gl::CULL_FACE, on);
    }

    pub fn blend(&self, on: bool) {
        self.toggle(&self.state.blend_enabled, Gl::BLEND, on);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_differences_cross_the_gl_boundary() {
        let state = Bindings::default();
        let colors: [Last<[f32; 4]>; 2] = Default::default();
        let mut calls = 0;
        for _ in 0..2 {
            state.begin();
            for draw in 0..64 {
                let program = (draw / 16) % 2;
                let changes = [
                    state.program_id.changed(program),
                    state.vao_id.changed(draw / 4),
                    state.depth_mask.changed(true),
                    state.blend_enabled.changed(false),
                    state.cull_enabled.changed(program == 0),
                    colors[program].changed([0.75; 4]),
                ];
                calls += changes.into_iter().filter(|v| *v).count();
            }
        }
        // Per frame: four programs, sixteen VAOs and four culling switches.
        // Depth and blend initialize once, as does each program's material.
        assert_eq!(calls, 2 * (4 + 16 + 4) + 2 + 2);
        assert!(colors[0].changed([0.5; 4]));
        assert!(!colors[1].changed([0.75; 4]));
        assert!(state.depth_mask.changed(false));
        assert!(state.blend_enabled.changed(true));
        assert!(state.vao_id.changed(0));
        assert!(!state.vao_id.changed(0));
    }
}
