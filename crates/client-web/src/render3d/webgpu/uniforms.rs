//! ADR-0031, group 0 binding 0. No implicit vec3 padding, transmute or JS
//! matrix math. The two clip transforms cross conventions exactly once.
use super::FrameView;
use bevy_math::Mat4;

type Lane = [f32; 4];

#[repr(C, align(16))]
pub(super) struct FrameUniforms {
    view_proj: [f32; 16],
    light_vp: [f32; 16],
    cam_pos: Lane,
    cam_ray_inv_dist: Lane,
    climate: Lane,
    biome: Lane,
    arena: Lane,
    arena_rows: [f32; 32],
    lanterns: [Lane; 6],
    u_time: Lane,
    sun_dir: Lane,
    // Exterior dimming, occluder opacity, tactical mode, x-ray radius (ADR-0037).
    combat_fx: Lane,
}

const _: () = assert!(size_of::<FrameUniforms>() == 480 && align_of::<FrameUniforms>() == 16);

fn clip(matrix: Mat4) -> [f32; 16] {
    let mut cols = matrix.to_cols_array();
    for column in cols.as_chunks_mut::<4>().0 {
        column[2] = column[2].midpoint(column[3]);
    }
    cols
}

impl FrameUniforms {
    pub fn new(input: FrameView<'_>) -> Self {
        let light = input.light;
        let mut eye = light.camera[0];
        eye[3] = 0.;
        let step = if input.state.ui.reduced_motion {
            0.
        } else {
            input.dt.clamp(0., 0.05)
        };
        let axis = super::super::environment::sun_axis(light.climate[0]);
        Self {
            view_proj: clip(input.view.vp),
            light_vp: clip(light.sun),
            cam_pos: eye,
            cam_ray_inv_dist: light.sight.to_array(),
            climate: light.climate,
            biome: light.biome,
            arena: light.arena.to_array(),
            arena_rows: light.rows,
            lanterns: light.lamps,
            u_time: [input.wind, step, input.wind, 0.],
            sun_dir: axis.extend(0.).to_array(),
            combat_fx: light.combat_fx,
        }
    }

    // wasm-bindgen lends this stack array to JS for the duration of submit.
    // Every field is a dense run of floats, so the declared order is the ABI.
    pub fn words(&self) -> [f32; 120] {
        let mut words = [0.; 120];
        let mut out = words.iter_mut();
        for field in [
            &self.view_proj[..],
            &self.light_vp,
            &self.cam_pos,
            &self.cam_ray_inv_dist,
            &self.climate,
            &self.biome,
            &self.arena,
            &self.arena_rows,
            self.lanterns.as_flattened(),
            &self.u_time,
            &self.sun_dir,
            &self.combat_fx,
        ] {
            for (value, word) in field.iter().zip(out.by_ref()) {
                *word = *value;
            }
        }
        words
    }
}

#[cfg(test)]
mod tests;
