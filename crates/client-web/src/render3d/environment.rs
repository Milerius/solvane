use super::{Gl, JsResult, Mat4, Material, Program, State, Uniform, matrix, position};
pub(super) fn palette<'a>(s: &'a State) -> &'a [f32; 4] {
    if s.combat.room.is_some() || super::vfx::crypt(s) || s.belfry().is_some() {
        &[0., 0., 0., 1.]
    } else {
        &s.zone.biome
    }
}

pub(super) struct Environment {
    eye: Uniform,
    target: Uniform,
    arena: Uniform,
    rows: Uniform,
    time: Uniform,
    finish: Uniform,
    emissive: Uniform,
    biome: Uniform,
    light: Uniform,
    lamps: Uniform,
}

impl Environment {
    pub(super) fn new(gl: &Gl, shader: &Program) -> JsResult<Self> {
        let u = |key| shader.uniform(gl, key);
        gl.uniform1i(Some(&u("u_shadow")?), 0);
        Ok(Self {
            eye: u("u_cam_pos")?,
            target: u("u_target")?,
            arena: u("arena")?,
            rows: u("arenaRows[0]")?,
            time: u("u_time")?,
            finish: u("u_rough_metal")?,
            emissive: u("u_emissive")?,
            light: u("u_light")?,
            lamps: u("u_lanterns[0]")?,
            biome: u("biome")?,
        })
    }

    pub(super) fn set(&self, gl: &Gl, state: &State, t: f32, sun: Mat4) {
        let a = state
            .combat
            .battle
            .as_ref()
            .map_or_else(Default::default, |b| {
                // Thirteen exact bitfields per layer, padded to four vec4s.
                let mut rows = [0.; 32];
                for i in 0..13 {
                    rows[i] = f32::from(b.walkable_mask[i] | b.pillar_mask[i] | b.pit_mask[i]);
                    rows[i + 16] = f32::from(b.pit_mask[i]);
                }
                gl.uniform4fv_with_f32_array(Some(&self.rows), &rows);
                crate::world_state::tile(b, kernel::CellCoord::new(6, 6))
                    .extend(1. + f32::from(state.combat.tactics.tactical()))
            });
        gl.uniform4fv_with_f32_array(Some(&self.arena), &a.to_array());
        gl.uniform3fv_with_f32_array(Some(&self.eye), &state.camera.eye().to_array());
        gl.uniform3fv_with_f32_array(Some(&self.target), &state.camera.target.to_array());
        gl.uniform1f(Some(&self.time), t);
        matrix(gl, &self.light, sun);
        self.lamps(gl, state);
        gl.uniform4fv_with_f32_array(Some(&self.biome), palette(state));
    }

    pub(super) fn portrait(&self, gl: &Gl, eye: bevy_math::Vec3, focus: bevy_math::Vec3, t: f32) {
        gl.uniform3fv_with_f32_array(Some(&self.eye), &eye.to_array());
        gl.uniform3fv_with_f32_array(Some(&self.target), &focus.to_array());
        gl.uniform4f(Some(&self.arena), 0., 0., 0., 0.);
        gl.uniform4f(Some(&self.biome), 0.62, 0.38, 0., 0.);
        gl.uniform1f(Some(&self.time), t);
        gl.uniform3fv_with_f32_array(Some(&self.lamps), [[0., -100., 0.]; 6].as_flattened());
        // The studio sits outside the field's projected shadow map.
        matrix(
            gl,
            &self.light,
            Mat4::from_translation(bevy_math::Vec3::X * 5.),
        );
    }

    pub(super) fn surface(&self, gl: &Gl, m: &Material) {
        gl.uniform2fv_with_f32_array(Some(&self.finish), &m.rough_metal);
        gl.uniform3fv_with_f32_array(Some(&self.emissive), &m.emission);
    }
}

impl Environment {
    fn lamps(&self, gl: &Gl, s: &State) {
        // Keep the six nearest fixtures, including bridge lamps near a border.
        let mut nearest = [(f32::INFINITY, [0., -100., 0.]); 6];
        let inside = crate::zone_view::interior(s.zone.space);
        let fixtures = sim_core::LANTERN_POSITIONS
            .iter()
            .enumerate()
            .filter(|(i, _)| crate::zone_view::has_lamps(s.zone.space, *i))
            .flat_map(|(_, lights)| lights.iter().copied().map(position));
        for v in fixtures.chain(s.zone.view.lamps.iter().copied()) {
            let mut candidate = (v.distance_squared(s.camera.target), v.to_array());
            for slot in &mut nearest {
                if candidate.0 < slot.0 {
                    std::mem::swap(slot, &mut candidate);
                }
            }
        }
        let mut lamps = nearest.map(|(_, v)| v);
        if let Some(v) = &s.combat.room {
            let span = if s.walking_tower() { 8. } else { 12. };
            let origin = position(v.origin);
            for (lamp, (x, z)) in
                lamps
                    .iter_mut()
                    .zip([(0., 0.), (0., span), (span, 0.), (span, span)])
            {
                *lamp = (origin + bevy_math::Vec3::new(x, 1.6, z)).to_array();
            }
            lamps[4] = (position(v.point(v.door.cell)) + bevy_math::Vec3::Y).to_array();
        } else if let Some(b) = s.belfry() {
            let center = position(b.origin) + bevy_math::Vec3::new(6., 1.47, 6.);
            lamps = [[0., -100., 0.]; 6];
            for (lamp, (x, z)) in
                lamps
                    .iter_mut()
                    .zip([(-4.67, 4.48), (-4.67, -3.13), (4.67, 4.48), (4.67, -3.13)])
            {
                *lamp = (center + bevy_math::Vec3::new(x, 0., z)).to_array();
            }
            if let Some(p) = b.active_pillar {
                lamps[4] = (crate::world_state::tile(b, p) + bevy_math::Vec3::Y).to_array();
            }
        } else if super::vfx::crypt(s) {
            for (i, lamp) in lamps.iter_mut().take(4).enumerate() {
                *lamp = super::vfx::brazier(i).to_array();
            }
        } else if inside {
            lamps[5] = position(sim_core::AUDIO_ANCHORS[3].1).to_array();
        }
        gl.uniform3fv_with_f32_array(Some(&self.lamps), lamps.as_flattened());
    }
}
