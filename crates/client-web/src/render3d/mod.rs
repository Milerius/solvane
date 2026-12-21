//! WebGL2 renderer with a moving directional shadow map and forward lighting.
mod botanical;
mod cache;
mod columns;
use cache::{Cached, GlStateCache};
mod fx;
mod hero;
pub(crate) use hero::visual_equipment;
mod scene;
mod shaders;
mod shadow;
mod textures;
mod vfx;
mod wind;

use crate::{
    JsResult,
    camera::Frustum,
    glb::{Material, Node},
    world_state::{State, position},
};
use bevy_math::{Mat4, Vec3};
use kernel::{ClassId, DyePalette, dye_catalog::resolve_dye_linear};
#[cfg(test)]
pub(crate) use scene::validate;
use scene::{Chunk, layer};
use wasm_bindgen::JsCast;
use web_sys::{
    HtmlCanvasElement, WebGl2RenderingContext as Gl, WebGlContextAttributes, WebGlProgram,
    WebGlUniformLocation as Uniform,
};

use program::Program;
mod environment;
mod program;
use environment::Environment;
struct Lighting {
    pass: program::WorldPass,
    env: Environment,
    focus: Uniform,
    clearance: Cached<f32>,
    base: Cached<[f32; 4]>,
    has_tide: Cached<i32>,
}

impl Lighting {
    fn new(gl: &Gl) -> JsResult<Self> {
        let pass = program::WorldPass::new(gl, &shaders::lighting()?)?;
        let shader = &pass.shader;
        for (unit, name) in [4, 5, 6, 8].into_iter().zip([
            "terrain_albedo",
            "terrain_normal_ao",
            "cloud_mist",
            "u_bed",
        ]) {
            gl.uniform1i(Some(&shader.uniform(gl, name)?), unit);
        }
        let [focus, clearance, base, has_tide] = shader.uniforms(
            gl,
            &["u_focus", "u_clearance", "u_base_color", "u_has_tide"],
        )?;
        Ok(Self {
            env: Environment::new(gl, shader)?,
            focus,
            clearance: clearance.into(),
            base: base.into(),
            has_tide: has_tide.into(),
            pass,
        })
    }
}

fn palette(look: [u8; 12]) -> Dyes {
    resolve_dye_linear(DyePalette {
        skin: look[5],
        hair: look[6],
        primary: look[7],
        accent: look[8],
    })
}

type Dyes = [[f32; 3]; 4];

fn tint(m: &Material, dyes: Option<&Dyes>) -> [f32; 4] {
    let mut base = m.base;
    if let Some(colors) = dyes
        && m.dye_zone != 0
    {
        for (c, dye) in base.iter_mut().zip(colors[usize::from(m.dye_zone - 1)]) {
            *c *= dye;
        }
    }
    base
}

#[derive(Clone, Copy)]
enum Pass<'a> {
    World(i32, bool),
    Cairn(&'a Dyes),
}

fn matrix(gl: &Gl, loc: &Uniform, m: Mat4) {
    gl.uniform_matrix4fv_with_f32_array(Some(loc), false, &m.to_cols_array());
}

pub struct Renderer {
    gl: GlStateCache,
    sky: Program,
    textures: textures::Textures,
    bed: textures::Refraction,
    light: Lighting,
    fx: fx::Effects,
    chunks: Vec<Chunk>,
    sky_biome: Cached<[f32; 4]>,
    sky_view: Uniform,
    sky_climate: Cached<[f32; 4]>,
    sky_light: Uniform,
    shadow: shadow::Shadow,
    heroes: hero::Heroes,
    plants: Option<botanical::Plants>,
}

impl Renderer {
    pub fn new(canvas: &HtmlCanvasElement, bytes: &[u8]) -> JsResult<Self> {
        let opts = WebGlContextAttributes::new();
        opts.set_alpha(true);
        opts.set_antialias(true);
        let gl: Gl = canvas
            .get_context_with_context_options("webgl2", &opts)?
            .ok_or("WebGL2")?
            .dyn_into()?;
        let starter = Chunk::upload(&gl, 0, bytes)?;
        gl.enable(Gl::DEPTH_TEST);
        gl.blend_func(Gl::SRC_ALPHA, Gl::ONE_MINUS_SRC_ALPHA);
        let sky = Program::new(&gl, &shaders::sky_vertex()?, &shaders::sky()?)?;
        let [sky_biome, sky_view, sky_climate, sky_light] =
            sky.uniforms(&gl, &["biome", "skyView", "climate", "u_light"])?;
        Ok(Self {
            sky_biome: sky_biome.into(),
            sky_view,
            sky_climate: sky_climate.into(),
            sky_light,
            sky,
            textures: textures::Textures::new(&gl)?,
            bed: textures::Refraction::new(&gl)?,
            light: Lighting::new(&gl)?,
            fx: fx::Effects::new(&gl)?,
            shadow: shadow::Shadow::new(&gl)?,
            heroes: hero::Heroes::new(&gl)?,
            plants: None,
            chunks: vec![starter],
            gl: GlStateCache::new(gl),
        })
    }

    pub fn stream_nature(&self, index: usize, bitmap: &web_sys::ImageBitmap) -> JsResult {
        self.textures.upload(&self.gl, index, bitmap)
    }

    pub fn stream_textured(
        &mut self,
        index: usize,
        bytes: &[u8],
        bitmaps: &js_sys::Array,
    ) -> JsResult {
        self.heroes.upload(&self.gl, index, bytes, bitmaps)
    }

    pub fn has_monster(&self, kind: u8) -> bool {
        let slot = match kind {
            3 | 12 | 16 => 6,
            13..=15 => 9,
            11 => return self.heroes.has_props(),
            0..=10 => return true,
            _ => return false,
        };
        self.chunks.iter().any(|c| c.index == slot)
    }

    pub fn stream(&mut self, index: usize, bytes: &[u8]) -> JsResult {
        if index == 7 {
            if self.plants.is_none() {
                let plants = botanical::Plants::upload(&self.gl, bytes)?;
                self.fx.pool.crowns = plants.crowns();
                self.plants = Some(plants);
            }
            return Ok(());
        }
        if !self.chunks.iter().any(|c| c.index == index) {
            self.chunks.push(Chunk::upload(&self.gl, index, bytes)?);
        }
        Ok(())
    }
}

impl Lighting {
    fn draw(&self, gl: &GlStateCache, chunk: &Chunk, n: &Node, model: Mat4, pass: Pass<'_>) {
        let (mode, blend, dyes) = match pass {
            Pass::World(mode, blend) => (mode, blend, None),
            Pass::Cairn(colors) => (7, false, Some(colors)),
        };
        let Some(index) = n.mesh else {
            return;
        };
        let double = mode == 10 || dyes.is_some() || blend;
        let mut first = true;
        for draw in &chunk.meshes[index] {
            let mat = &chunk.materials[draw.material];
            // The exporter alternates Springwater and opaque spray strips.
            // Shade both from the resolved bed in the same post-refraction pass.
            if (mat.blend || mode == 12) == blend {
                if first {
                    self.pass.model.set(gl, model);
                    gl.cull(!double);
                    first = false;
                }
                self.pass.mode.set(gl, draw.mode(mode));
                self.base.set(gl, tint(mat, dyes));
                self.env.surface(gl, mat);
                draw.submit(gl);
            }
        }
    }
}

impl Renderer {
    fn scene(&self, s: &State, t: f32, view: &Frustum, blend: bool) {
        let gl = &self.gl;
        for c in &self.chunks {
            let pass = if blend { layer::BLEND } else { layer::OPAQUE };
            for (node, model, mode) in c.draws(pass) {
                self.light
                    .draw(gl, c, node, model, Pass::World(mode, blend));
            }
            if !blend && let Some(i) = c.cairn {
                let n = &c.nodes[i];
                for h in s.visible_heroes(view) {
                    let look = s.look(h);
                    if ClassId(look[0]) == ClassId::GOLEMSMITH {
                        self.light.draw(
                            gl,
                            c,
                            n,
                            scene::cairn(n, h, t),
                            Pass::Cairn(&palette(look)),
                        );
                    }
                }
            }
        }
    }

    fn sea(&self) {
        let gl = &self.gl;
        for c in &self.chunks {
            for (node, model, mode) in c.draws(layer::BAY) {
                self.light
                    .draw(gl, c, node, model, Pass::World(mode, false));
            }
        }
        gl.cull(false);
        gl.vao(None);
        let tide_pool = self.chunks.iter().any(|c| c.index == 2);
        self.light.has_tide.set(gl, i32::from(tide_pool));
        self.light.pass.mode.set(gl, 4);
        gl.draw_arrays(Gl::TRIANGLE_STRIP, 0, 4);
        gl.cull(true);
    }

    // Composite the nearest leaf layer over paths when the hero is under a tree.
    fn crowns(&self, focus: Vec3, ray: Vec3, transparent: bool) {
        let gl = &self.gl;
        for c in &self.chunks {
            for (node, model, mode) in c.draws(layer::CROWN) {
                let crown = model.transform_point3(Vec3::Y * 1.45) - focus;
                let gap = (crown - ray * ray.dot(crown).max(0.)).length();
                let radius = if c.index == 0 { 3.6 } else { 5.8 };
                let fade = (radius - gap).clamp(0., 1.);
                if transparent != (fade > 0.) {
                    continue;
                }
                let draw = || {
                    self.light
                        .draw(gl, c, node, model, Pass::World(mode, false));
                };
                if transparent {
                    self.light.clearance.set(gl, fade);
                    gl.color_mask(false, false, false, false);
                    draw();
                    gl.color_mask(true, true, true, false);
                    gl.depth_func(Gl::EQUAL);
                }
                draw();
                if transparent {
                    gl.depth_func(Gl::LESS);
                    self.light.clearance.set(gl, 0.);
                }
            }
        }
    }

    fn botany(&self, s: &State) -> Option<&botanical::Plants> {
        self.plants.as_ref().filter(|_| botanical::visible(s))
    }

    pub fn portrait(&self, look: [u8; 12], gear: [u8; 4], yaw: f32, time: f32) {
        self.gl.begin();
        self.heroes.portrait(&self.gl, look, gear, yaw, time);
    }

    pub fn visible_peers(&self) -> u32 {
        self.heroes.visible_peers()
    }

    fn sky(&self, frame: &environment::FrameLight, vp: Mat4) {
        let gl = &self.gl;
        gl.viewport(0, 0, gl.drawing_buffer_width(), gl.drawing_buffer_height());
        gl.clear(Gl::DEPTH_BUFFER_BIT);
        gl.disable(Gl::DEPTH_TEST);
        gl.vao(None);
        gl.program(&self.sky);
        self.sky_biome.set(gl, frame.biome);
        self.sky_climate.set(gl, frame.climate);
        matrix(gl, &self.sky_view, vp);
        matrix(gl, &self.sky_light, frame.sun);
        gl.draw_arrays(Gl::TRIANGLES, 0, 3);
        gl.enable(Gl::DEPTH_TEST);
        gl.cull(true);
    }

    pub fn frame(&mut self, state: &State, t: f32, aspect: f32) -> Frustum {
        let gl = &self.gl;
        gl.begin();
        for c in &mut self.chunks {
            c.animate(state, t);
        }
        let vp = state.camera.view_proj(aspect);
        let view = Frustum::new(vp);
        self.heroes.prepare(state, t, &view);
        let wind = if state.ui.reduced_motion { 0. } else { t };
        let plants = self.plants.as_mut().filter(|_| botanical::visible(state));
        if let Some(p) = plants {
            p.prepare(gl, state, &view);
        }
        let sun = self.shadow.render(
            gl,
            &self.chunks,
            state,
            &self.heroes,
            wind,
            self.botany(state),
        );
        let outside = crate::zone_view::mainland(state.zone.space) && state.belfry().is_none();
        let frame = environment::FrameLight::new(state, wind, sun);
        self.sky(&frame, vp);
        let light = &self.light;
        light.pass.begin(gl, state, wind, vp);
        light.env.set(gl, &frame, frame.sight);
        let focus = frame.focus;
        gl.uniform4f(
            Some(&light.focus),
            focus.x,
            focus.y,
            focus.z,
            1.12 + 0.35 * (4. * wind).sin(),
        );
        self.scene(state, t, &view, false);
        if let Some(plants) = self.botany(state) {
            plants.draw(gl, wind, vp, Some(&frame));
        }
        self.heroes.color(gl, &frame, vp);
        self.fx.wildlife(gl, state, vp);
        gl.program(&light.pass.shader);
        let ray = frame.sight.truncate();
        self.bed
            .resolve(gl, outside || state.zone.view.has_cloud_sea);
        if outside {
            self.sea();
            if state.combat.battle.is_none() {
                self.crowns(focus, ray, false);
            }
        }
        gl.blend(true);
        gl.depth_mask(false);
        if state.zone.view.has_cloud_sea {
            gl.cull(false);
            gl.vao(None);
            for mode in [13, 14] {
                light.pass.mode.set(gl, mode);
                gl.draw_arrays(Gl::TRIANGLE_STRIP, 0, 4);
            }
            gl.cull(true);
        }
        self.scene(state, t, &view, true);
        gl.cull(false);
        gl.vao(None);
        self.fx
            .frame(gl, state, (&view, sun), t, &self.heroes, &self.chunks);
        gl.depth_mask(true);
        if outside && state.combat.battle.is_none() {
            gl.program(&light.pass.shader);
            self.crowns(focus, ray, true);
        }
        gl.cull(false);
        gl.blend(false);
        gl.color_mask(true, true, true, true);
        view
    }
}

#[cfg(test)]
mod tests;
