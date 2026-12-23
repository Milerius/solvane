//! The same instances drive visible WebGL effects and Full board coverage.
use super::{Effects, Gl, GlStateCache};
use crate::render3d::FrameView;

impl Effects {
    pub(super) fn spells(&self, gl: &GlStateCache, frame: FrameView<'_>, overlay: bool) {
        // The opaque tactical board would hide the native scene. Cut just
        // the spell coverage out of that layer, without adding its light twice.
        if overlay && !frame.state.combat.tactics.tactical() {
            return;
        }
        let spells = frame.spells;
        if spells.is_empty() {
            return;
        }
        if overlay {
            gl.blend_func(Gl::ZERO, Gl::ONE_MINUS_SRC_ALPHA);
        }
        gl.uniform4fv_with_f32_array(Some(&self.particles), spells.as_flattened());
        self.mode.set(gl, 60);
        let vertices = if frame.state.ui.reduced_motion {
            6
        } else {
            6 * 128
        };
        gl.draw_arrays_instanced(
            Gl::TRIANGLES,
            0,
            vertices,
            i32::try_from(spells.len()).unwrap_or_default(),
        );
        if overlay {
            gl.blend_func_separate(
                Gl::SRC_ALPHA,
                Gl::ONE_MINUS_SRC_ALPHA,
                Gl::ONE,
                Gl::ONE_MINUS_SRC_ALPHA,
            );
        }
    }
}
