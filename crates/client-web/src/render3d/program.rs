use super::{Gl, JsResult, Uniform, WebGlProgram};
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
