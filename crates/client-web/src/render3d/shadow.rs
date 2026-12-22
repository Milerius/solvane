//! Stabilize the light projection on whole shadow texels as the orbit target moves.
use super::{Gl, GlStateCache, JsResult, Mat4, State, Vec3, program::WorldPass, shaders};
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

    pub fn matrix(s: &State) -> Mat4 {
        // Keep the entire 26 by 22 m hall in one stable light volume. A
        // moving 7 m radius used to leave the opposite wing unshadowed.
        let (target, radius) = if crate::zone_view::interior(s.zone.space) {
            (Vec3::new(0., 3.36, -1.), 15.)
        } else if let Some(battle) = &s.combat.battle {
            // The board needs 9.2 m through its diagonal plus a guard band.
            (crate::world_state::arena_center(battle), 11.)
        } else {
            let radius = if s.hero.preview.is_some() {
                11.
            } else if s.camera.close_up() {
                5.
            } else {
                15.
            };
            (s.camera.target, radius)
        };
        let mut view = glam::camera::rh::view::look_at_mat4(
            target + super::environment::sun_axis(super::environment::climate(s)[0]) * 22.,
            target,
            Vec3::Y,
        );
        let texel = radius / 1024.;
        view.w_axis.x = (view.w_axis.x / texel).round() * texel;
        view.w_axis.y = (view.w_axis.y / texel).round() * texel;
        glam::camera::rh::proj::opengl::orthographic(-radius, radius, -radius, radius, 0.1, 50.)
            * view
    }

    pub fn render(
        &self,
        gl: &GlStateCache,
        scene: &super::Scene,
        frame: super::FrameView<'_>,
        actors: &super::hero::Programs,
    ) {
        let light = frame.light.sun;
        gl.bind_framebuffer(Gl::FRAMEBUFFER, Some(&self.fb));
        gl.viewport(0, 0, SIZE, SIZE);
        gl.clear(Gl::DEPTH_BUFFER_BIT);
        self.casters(gl, scene, frame, actors, light, false);
        if let Some(p) = scene.botany(frame.state) {
            p.draw(gl, frame.wind, light, None);
        }
        gl.bind_framebuffer(Gl::FRAMEBUFFER, None);
    }

    // The overlay replays the depth of the native scene from the camera. The
    // color shaders cut scenery over a board and fade leaves near the hero.
    // Neither may hide a tile or a path marker.
    pub fn casters(
        &self,
        gl: &GlStateCache,
        scene: &super::Scene,
        frame: super::FrameView<'_>,
        actors: &super::hero::Programs,
        vp: Mat4,
        overlay: bool,
    ) {
        self.pass.begin(gl, frame.state, frame.wind, vp);
        let battle = frame.state.combat.battle.is_some();
        for c in &scene.chunks {
            for (node, model, mode) in c.draws(super::layer::SHADOW) {
                if overlay && (mode == 10 || battle && !matches!(c.index, 6 | 9)) {
                    continue;
                }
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
        actors.depth(gl, &scene.heroes, vp);
    }
}
