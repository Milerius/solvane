//! WebGL2 renderer with a moving directional shadow map and forward lighting.
mod botanical;
mod fx;
mod hero;
pub(crate) use hero::visual_equipment;
mod scene;
mod shaders;
mod shadow;
mod textures;
mod vfx;
mod wind;
use wind::Wind;

use crate::{
    JsResult,
    glb::{Material, Node},
    world_state::{State, position},
};
use bevy_math::{Mat4, Vec3};
use kernel::{ClassId, DyePalette, dye_catalog::resolve_dye_linear};
#[cfg(test)]
pub(crate) use scene::validate;
use scene::{Chunk, Motion};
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
    shader: Program,
    env: Environment,
    model: Uniform,
    vp: Uniform,
    focus: Uniform,
    clearance: Uniform,
    base: Uniform,
    mode: Uniform,
    keeper: Uniform,
    has_tide: Uniform,
    wind: Wind,
}

impl Lighting {
    fn new(gl: &Gl) -> JsResult<Self> {
        let shader = Program::new(gl, &shaders::world()?, &shaders::lighting()?)?;
        for (unit, name) in [4, 5, 6, 8].into_iter().zip([
            "terrain_albedo",
            "terrain_normal_ao",
            "cloud_mist",
            "u_bed",
        ]) {
            gl.uniform1i(Some(&shader.uniform(gl, name)?), unit);
        }
        let u = |key| shader.uniform(gl, key);
        Ok(Self {
            env: Environment::new(gl, &shader)?,
            model: u("u_model")?,
            vp: u("u_vp")?,
            focus: u("u_focus")?,
            clearance: u("u_clearance")?,
            base: u("u_base_color")?,
            mode: u("u_fx_mode")?,
            keeper: u("keeper")?,
            has_tide: u("u_has_tide")?,
            wind: Wind::new(gl, &shader)?,
            shader,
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
    gl: Gl,
    sky: Program,
    textures: textures::Textures,
    bed: textures::Refraction,
    light: Lighting,
    fx: fx::Effects,
    chunks: Vec<Chunk>,
    sky_biome: Uniform,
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
        let sky = Program::new(&gl, shaders::SKY_VERTEX, &shaders::sky()?)?;
        Ok(Self {
            sky_biome: sky.uniform(&gl, "biome")?,
            sky,
            textures: textures::Textures::new(&gl)?,
            bed: textures::Refraction::new(&gl)?,
            light: Lighting::new(&gl)?,
            fx: fx::Effects::new(&gl)?,
            shadow: shadow::Shadow::new(&gl)?,
            heroes: hero::Heroes::new(&gl)?,
            plants: None,
            chunks: vec![starter],
            gl,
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
    fn draw(&self, gl: &Gl, chunk: &Chunk, n: &Node, model: Mat4, pass: Pass<'_>) {
        let (mode, blend, dyes) = match pass {
            Pass::World(mode, blend) => (mode, blend, None),
            Pass::Cairn(colors) => (7, false, Some(colors)),
        };
        let Some(index) = n.mesh else {
            return;
        };
        let double = mode == 10
            || dyes.is_some()
            || blend
            || crate::marker(&n.name, "Canopy").is_some()
            || crate::marker(&n.name, "Foliage").is_some();
        if double {
            gl.disable(Gl::CULL_FACE);
        }
        matrix(gl, &self.model, model);
        for draw in &chunk.meshes[index] {
            let mat = &chunk.materials[draw.material];
            // The exporter alternates Springwater and opaque spray strips.
            // Shade both from the resolved bed in the same post-refraction pass.
            if (mat.blend || mode == 12) == blend {
                gl.uniform1i(Some(&self.mode), draw.mode(mode));
                gl.uniform4fv_with_f32_array(Some(&self.base), &tint(mat, dyes));
                self.env.surface(gl, mat);
                draw.submit(gl);
            }
        }
        if double {
            gl.enable(Gl::CULL_FACE);
        }
    }
}

impl Renderer {
    fn scene(&self, s: &State, t: f32, vp: Mat4, blend: bool) {
        let gl = &self.gl;
        for c in &self.chunks {
            for o in &c.objects {
                if o.hidden(s)
                    || o.motion == Motion::Canopy
                    || (!blend && o.motion == Motion::Bay)
                    || (blend && !matches!(o.motion, Motion::Water | Motion::Bay))
                {
                    continue;
                }
                self.light.draw(
                    gl,
                    c,
                    &c.nodes[o.index],
                    o.model,
                    Pass::World(o.mode, blend),
                );
            }
            if !blend && let Some(i) = c.cairn {
                let n = &c.nodes[i];
                for h in s.visible_heroes(vp) {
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
            for o in c.objects.iter().filter(|o| o.motion == Motion::Bay) {
                self.light
                    .draw(gl, c, &c.nodes[o.index], o.model, Pass::World(5, false));
            }
        }
        gl.disable(Gl::CULL_FACE);
        gl.bind_vertex_array(None);
        let tide_pool = self.chunks.iter().any(|c| c.index == 2);
        gl.uniform1i(Some(&self.light.has_tide), i32::from(tide_pool));
        gl.uniform1i(Some(&self.light.mode), 4);
        gl.draw_arrays(Gl::TRIANGLE_STRIP, 0, 4);
        gl.enable(Gl::CULL_FACE);
    }

    // Composite the nearest leaf layer over paths when the hero is under a tree.
    fn crowns(&self, focus: Vec3, ray: Vec3, transparent: bool) {
        let gl = &self.gl;
        for c in &self.chunks {
            for o in c.objects.iter().filter(|o| o.motion == Motion::Canopy) {
                let crown = o.model.transform_point3(Vec3::Y * 1.45) - focus;
                let gap = (crown - ray * ray.dot(crown).max(0.)).length();
                let radius = if c.index == 0 { 3.6 } else { 5.8 };
                let fade = (radius - gap).clamp(0., 1.);
                if transparent != (fade > 0.) {
                    continue;
                }
                let draw = || {
                    self.light.draw(
                        gl,
                        c,
                        &c.nodes[o.index],
                        o.model,
                        Pass::World(o.mode, false),
                    );
                };
                if transparent {
                    gl.uniform1f(Some(&self.light.clearance), fade);
                    gl.color_mask(false, false, false, false);
                    draw();
                    gl.color_mask(true, true, true, false);
                    gl.depth_func(Gl::EQUAL);
                }
                draw();
                if transparent {
                    gl.depth_func(Gl::LESS);
                    gl.uniform1f(Some(&self.light.clearance), 0.);
                }
            }
        }
    }

    fn botany(&self, s: &State) -> Option<&botanical::Plants> {
        self.plants.as_ref().filter(|_| botanical::visible(s))
    }

    pub fn portrait(&self, look: [u8; 12], gear: [u8; 4], yaw: f32, time: f32) {
        self.heroes.portrait(&self.gl, look, gear, yaw, time);
    }

    pub fn visible_peers(&self) -> u32 {
        self.heroes.visible_peers()
    }

    pub fn frame(&mut self, state: &State, t: f32, aspect: f32) {
        let gl = &self.gl;
        for c in &mut self.chunks {
            c.animate(state, t);
        }
        let vp = state.camera.view_proj(aspect);
        self.heroes.prepare(state, t, vp);
        let wind = if state.ui.reduced_motion { 0. } else { t };
        let plants = self.plants.as_mut().filter(|_| botanical::visible(state));
        if let Some(p) = plants {
            p.prepare(gl, state, vp);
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
        gl.viewport(0, 0, gl.drawing_buffer_width(), gl.drawing_buffer_height());
        gl.clear(Gl::DEPTH_BUFFER_BIT);
        gl.disable(Gl::DEPTH_TEST);
        gl.bind_vertex_array(None);
        gl.use_program(Some(&self.sky.0));
        gl.uniform4fv_with_f32_array(Some(&self.sky_biome), environment::palette(state));
        gl.draw_arrays(Gl::TRIANGLES, 0, 3);
        gl.enable(Gl::DEPTH_TEST);
        gl.enable(Gl::CULL_FACE);
        let light = &self.light;
        gl.use_program(Some(&light.shader.0));
        light.env.set(gl, state, wind, sun);
        let (phase, weight, look) = state.resident_motion(0);
        gl.uniform3f(Some(&light.keeper), phase, weight, look);
        light.wind.set(gl, Wind::sample(state));
        matrix(gl, &light.vp, vp);
        let focus = state.hero.local.pos + Vec3::Y * 0.55;
        gl.uniform3fv_with_f32_array(Some(&light.focus), &focus.to_array());
        self.scene(state, t, vp, false);
        if let Some(plants) = self.botany(state) {
            plants.draw(gl, state, wind, sun, Some(vp));
        }
        self.heroes.color(gl, state, t, vp, sun);
        self.fx.wildlife(gl, state, vp);
        gl.use_program(Some(&light.shader.0));
        let ray = (state.camera.eye() - focus).normalize();
        self.bed
            .resolve(gl, outside || state.zone.view.has_cloud_sea);
        if outside {
            self.sea();
            if state.combat.battle.is_none() {
                self.crowns(focus, ray, false);
            }
        }
        gl.enable(Gl::BLEND);
        gl.depth_mask(false);
        if state.zone.view.has_cloud_sea {
            gl.disable(Gl::CULL_FACE);
            gl.bind_vertex_array(None);
            for mode in [13, 14] {
                gl.uniform1i(Some(&light.mode), mode);
                gl.draw_arrays(Gl::TRIANGLE_STRIP, 0, 4);
            }
            gl.enable(Gl::CULL_FACE);
        }
        self.scene(state, t, vp, true);
        gl.disable(Gl::CULL_FACE);
        gl.bind_vertex_array(None);
        self.fx
            .frame(gl, state, (vp, sun), t, &self.heroes, &self.chunks);
        gl.depth_mask(true);
        if outside && state.combat.battle.is_none() {
            gl.use_program(Some(&light.shader.0));
            self.crowns(focus, ray, true);
        }
        gl.disable(Gl::CULL_FACE);
        gl.disable(Gl::BLEND);
        gl.color_mask(true, true, true, true);
    }
}

#[cfg(test)]
mod tests;
