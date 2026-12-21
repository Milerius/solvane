use super::{Cached, Gl, GlStateCache, JsResult, Mat4, State, Uniform, WebGlProgram, matrix, wind};
pub(super) struct Program(pub(super) WebGlProgram);
impl Program {
    pub(super) fn new(gl: &Gl, vertex: &str, fragment: &str) -> JsResult<Self> {
        let p = gl.create_program().ok_or("program")?;
        for (kind, src) in [(Gl::VERTEX_SHADER, vertex), (Gl::FRAGMENT_SHADER, fragment)] {
            let shader = gl.create_shader(kind).ok_or("shader")?;
            gl.shader_source(&shader, src);
            gl.compile_shader(&shader);
            if gl
                .get_shader_parameter(&shader, Gl::COMPILE_STATUS)
                .as_bool()
                != Some(true)
            {
                return Err(gl.get_shader_info_log(&shader).unwrap_or_default().into());
            }
            gl.attach_shader(&p, &shader);
            gl.delete_shader(Some(&shader));
        }
        gl.link_program(&p);
        if gl.get_program_parameter(&p, Gl::LINK_STATUS).as_bool() != Some(true) {
            return Err(gl.get_program_info_log(&p).unwrap_or_default().into());
        }
        gl.use_program(Some(&p));
        Ok(Self(p))
    }
    pub(super) fn uniform(&self, gl: &Gl, key: &str) -> JsResult<Uniform> {
        gl.get_uniform_location(&self.0, key)
            .ok_or_else(|| key.into())
    }
}

impl Program {
    // Program setup is the only allocation here. Resolve each table through
    // one checked loop so a missing uniform always reports its own name.
    #[inline(never)]
    fn locations(&self, gl: &Gl, keys: &[&str]) -> JsResult<Vec<Uniform>> {
        let mut locations = Vec::with_capacity(keys.len());
        for key in keys {
            locations.push(self.uniform(gl, key)?);
        }
        Ok(locations)
    }

    pub(super) fn uniforms<const N: usize>(
        &self,
        gl: &Gl,
        keys: &[&str; N],
    ) -> JsResult<[Uniform; N]> {
        self.locations(gl, keys)?
            .try_into()
            .map_err(|_| "uniform count".into())
    }
}

pub(super) struct WorldPass {
    pub shader: Program,
    pub model: Cached<Mat4>,
    pub mode: Cached<i32>,
    vp: Uniform,
    time: Uniform,
    keeper: Cached<[f32; 4]>,
    wind: Cached<[f32; 4]>,
}

impl WorldPass {
    pub fn new(gl: &Gl, fragment: &str) -> JsResult<Self> {
        let shader = Program::new(gl, &super::shaders::world()?, fragment)?;
        let [model, mode, vp, time, keeper, wind] = shader.uniforms(
            gl,
            &[
                "u_model",
                "u_fx_mode",
                "u_vp",
                "u_time",
                "keeper",
                "u_hero_pos",
            ],
        )?;
        Ok(Self {
            shader,
            model: model.into(),
            mode: mode.into(),
            vp,
            time,
            keeper: keeper.into(),
            wind: wind.into(),
        })
    }

    pub fn begin(&self, gl: &GlStateCache, state: &State, time: f32, vp: Mat4) {
        gl.program(&self.shader);
        matrix(gl, &self.vp, vp);
        gl.uniform1f(Some(&self.time), time);
        let (phase, weight, look) = state.resident_motion(0);
        self.keeper
            .set(gl, [phase, weight, look, state.camera.speaker().1]);
        self.wind.set(gl, wind::sample(state));
    }
}
