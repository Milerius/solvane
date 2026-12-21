//! Stabilize the light projection on whole shadow texels as the orbit target moves.
use super::{Chunk, Gl, GlStateCache, JsResult, Mat4, State, Vec3, program::WorldPass, shaders};
use web_sys::WebGlFramebuffer;
const SIZE: i32 = 2048;

pub struct Shadow {
    fb: WebGlFramebuffer,
    pass: WorldPass,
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

        let pass = WorldPass::new(gl, shaders::DEPTH)?;
        gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
        Ok(Self { fb, pass })
    }

    pub fn render(
        &self,
        gl: &GlStateCache,
        chunks: &[Chunk],
        s: &State,
        heroes: &super::hero::Heroes,
        time: f32,
        plants: Option<&super::botanical::Plants>,
    ) -> Mat4 {
        let inside = crate::zone_view::interior(s.zone.space);
        // A 13 by 13 board needs 9.2 m through its diagonal plus the guard band.
        let radius = if inside {
            7.
        } else if s.combat.battle.is_some() || s.hero.preview.is_some() {
            11.
        } else if s.camera.close_up() {
            5.
        } else {
            15.
        };
        let target = s.camera.target;
        let mut view = glam::camera::rh::view::look_at_mat4(
            target + super::environment::sun_axis(super::environment::climate(s)[0]) * 22.,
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
        gl.viewport(0, 0, SIZE, SIZE);
        gl.clear(Gl::DEPTH_BUFFER_BIT);
        self.pass.begin(gl, s, time, light);
        for c in chunks {
            for (node, model, mode) in c.draws(super::layer::SHADOW) {
                if let Some(mesh) = node.mesh {
                    self.pass.model.set(gl, model);
                    for draw in &c.meshes[mesh] {
                        if !c.materials[draw.material].blend {
                            self.pass.mode.set(gl, draw.mode(mode));
                            draw.submit(gl);
                        }
                    }
                }
            }
        }
        heroes.depth(gl, light);
        if let Some(p) = plants {
            p.draw(gl, time, light, None);
        }
        gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
        light
    }
}
