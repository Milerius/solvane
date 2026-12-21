//! Stabilize the light projection on whole shadow texels as the orbit target moves.
use super::{Chunk, Gl, JsResult, Mat4, Program, State, Uniform, Vec3, matrix, shaders};
use web_sys::WebGlFramebuffer;
const SIZE: i32 = 2048;

pub struct Shadow {
    fb: WebGlFramebuffer,
    program: Program,
    vp: Uniform,
    model: Uniform,
    mode: Uniform,
    keeper: Uniform,
    time: Uniform,
    wind: super::Wind,
}

impl Shadow {
    pub fn new(gl: &Gl) -> JsResult<Self> {
        let tex = gl.create_texture().ok_or("depth texture")?;
        let fb = gl.create_framebuffer().ok_or("shadow map")?;
        gl.bind_texture(Gl::TEXTURE_2D, Some(&tex));
        gl.tex_storage_2d(Gl::TEXTURE_2D, 1, Gl::DEPTH_COMPONENT24, SIZE, SIZE);
        for (key, value) in [
            (Gl::TEXTURE_COMPARE_MODE, Gl::COMPARE_REF_TO_TEXTURE),
            (Gl::TEXTURE_MIN_FILTER, Gl::LINEAR),
            (Gl::TEXTURE_MAG_FILTER, Gl::LINEAR),
            (Gl::TEXTURE_WRAP_S, Gl::CLAMP_TO_EDGE),
            (Gl::TEXTURE_WRAP_T, Gl::CLAMP_TO_EDGE),
        ] {
            gl.tex_parameteri(
                Gl::TEXTURE_2D,
                key,
                i32::try_from(value).map_err(|_| "GL enum")?,
            );
        }
        gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&fb));
        gl.framebuffer_texture_2d(
            Gl::FRAMEBUFFER,
            Gl::DEPTH_ATTACHMENT,
            Gl::TEXTURE_2D,
            Some(&tex),
            0,
        );
        gl.draw_buffers(&js_sys::Array::of1(&Gl::NONE.into()));
        gl.read_buffer(Gl::NONE);
        if gl.check_framebuffer_status(Gl::FRAMEBUFFER) != Gl::FRAMEBUFFER_COMPLETE {
            return Err("incomplete shadow map".into());
        }

        let program = Program::new(gl, &shaders::world()?, shaders::DEPTH)?;
        gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
        Ok(Self {
            fb,
            vp: program.uniform(gl, "u_vp")?,
            model: program.uniform(gl, "u_model")?,
            mode: program.uniform(gl, "u_fx_mode")?,
            keeper: program.uniform(gl, "keeper")?,
            time: program.uniform(gl, "u_time")?,
            wind: super::Wind::new(gl, &program)?,
            program,
        })
    }

    pub fn render(
        &self,
        gl: &Gl,
        chunks: &[Chunk],
        s: &State,
        heroes: &super::hero::Heroes,
        time: f32,
        plants: Option<&super::botanical::Plants>,
    ) -> Mat4 {
        let inside = crate::zone_view::interior(s.zone.space);
        // Leave a two-meter border for filtering beyond the 22 m caster cutoff.
        let radius = if inside {
            7.
        } else if s.combat.battle.is_some() || s.hero.preview.is_some() {
            13.
        } else {
            24.
        };
        let target = s.camera.target;
        let mut view = glam::camera::rh::view::look_at_mat4(
            target + Vec3::new(-0.46, 0.93, 0.58) * 20.,
            target,
            Vec3::Y,
        );
        let texel = radius / 1024.;
        view.w_axis.x = (view.w_axis.x / texel).round() * texel;
        view.w_axis.y = (view.w_axis.y / texel).round() * texel;
        let light = glam::camera::rh::proj::opengl::orthographic(
            -radius, radius, -radius, radius, 0.1, 50.,
        ) * view;
        gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&self.fb));
        gl.use_program(Some(&self.program.0));
        gl.viewport(0, 0, SIZE, SIZE);
        gl.clear(Gl::DEPTH_BUFFER_BIT);
        matrix(gl, &self.vp, light);
        gl.uniform1f(Some(&self.time), time);
        let (phase, weight, look) = s.resident_motion(0);
        gl.uniform3f(Some(&self.keeper), phase, weight, look);
        self.wind.set(gl, super::Wind::sample(s));
        for c in chunks {
            for o in &c.objects {
                if o.hidden(s) || o.motion == super::Motion::Bay {
                    continue;
                }
                if let Some(mesh) = c.nodes[o.index].mesh {
                    matrix(gl, &self.model, o.model);
                    for draw in &c.meshes[mesh] {
                        if !c.materials[draw.material].blend {
                            gl.uniform1i(Some(&self.mode), draw.mode(o.mode));
                            draw.submit(gl);
                        }
                    }
                }
            }
        }
        heroes.depth(gl, light);
        if let Some(p) = plants {
            p.draw(gl, s, time, light, None);
        }
        gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
        light
    }
}
