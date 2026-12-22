//! Shared presentation assets, pose selection and the resident WebGL2 renderer.
mod backend;
mod webgpu;
use backend::FrameView;
pub(crate) use backend::Renderer;
pub(crate) use webgpu::GpuBridge;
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

// How far the hero's sight line opens a crown, from zero to one.
fn crown_fade(chunk: usize, model: Mat4, light: &environment::FrameLight) -> f32 {
    let ray = light.sight.truncate();
    let crown = model.transform_point3(Vec3::Y * 1.45) - light.focus;
    let gap = (crown - ray * ray.dot(crown).max(0.)).length();
    let radius = if chunk == 0 { 3.6 } else { 5.8 };
    (radius - gap).clamp(0., 1.)
}

fn matrix(gl: &Gl, loc: &Uniform, m: Mat4) {
    gl.uniform_matrix4fv_with_f32_array(Some(loc), false, &m.to_cols_array());
}

// Shared, CPU-selected scene. A VAO can be attached at load time for an
// immediately available fallback, but no GL handle is needed for WebGPU.
struct Scene {
    chunks: Vec<Chunk>,
    heroes: hero::Heroes,
    plants: Option<botanical::Plants>,
}

struct GlDisplay {
    gl: GlStateCache,
    sky: Program,
    textures: textures::Textures,
    bed: textures::Refraction,
    light: Lighting,
    fx: fx::Effects,
    sky_biome: Cached<[f32; 4]>,
    sky_view: Uniform,
    sky_climate: Cached<[f32; 4]>,
    sky_light: Uniform,
    shadow: shadow::Shadow,
    actors: hero::Programs,
}

impl GlDisplay {
    fn new(canvas: &HtmlCanvasElement) -> JsResult<Self> {
        let opts = WebGlContextAttributes::new();
        opts.set_alpha(true);
        opts.set_antialias(true);
        let gl: Gl = canvas
            .get_context_with_context_options("webgl2", &opts)?
            .ok_or("WebGL2")?
            .dyn_into()?;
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
            actors: hero::Programs::new(&gl)?,
            gl: GlStateCache::new(gl),
        })
    }

    fn viewport(&self, [w, h]: [u32; 2]) -> JsResult {
        self.gl.viewport(
            0,
            0,
            i32::try_from(w).map_err(|_| "width")?,
            i32::try_from(h).map_err(|_| "height")?,
        );
        Ok(())
    }
}

impl Scene {
    fn new() -> Self {
        Self {
            chunks: Vec::new(),
            heroes: hero::Heroes::new(),
            plants: None,
        }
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

    fn botany(&self, s: &State) -> Option<&botanical::Plants> {
        self.plants.as_ref().filter(|_| botanical::visible(s))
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
        let double = matches!(mode, 10 | 17 | 23..=25) || dyes.is_some() || blend;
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

impl GlDisplay {
    fn scene(&self, chunks: &[Chunk], s: &State, t: f32, view: &Frustum, blend: bool) {
        let gl = &self.gl;
        for c in chunks {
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

    fn sea(&self, chunks: &[Chunk]) {
        let gl = &self.gl;
        for c in chunks {
            for (node, model, mode) in c.draws(layer::BAY) {
                self.light
                    .draw(gl, c, node, model, Pass::World(mode, false));
            }
        }
        gl.cull(false);
        gl.vao(None);
        let tide_pool = chunks.iter().any(|c| c.index == 2);
        self.light.has_tide.set(gl, i32::from(tide_pool));
        self.light.pass.mode.set(gl, 4);
        gl.draw_arrays(Gl::TRIANGLE_STRIP, 0, 4);
        gl.cull(true);
    }

    // Composite the nearest leaf layer over paths when the hero is under a tree.
    fn crowns(&self, chunks: &[Chunk], light: &environment::FrameLight, transparent: bool) {
        let gl = &self.gl;
        for c in chunks {
            for (node, model, mode) in c.draws(layer::CROWN) {
                let fade = crown_fade(c.index, model, light);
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

    fn sky(&self, frame: &environment::FrameLight, vp: Mat4) {
        let gl = &self.gl;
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

    fn draw(&mut self, scene: &mut Scene, input: FrameView<'_>) -> JsResult {
        let FrameView {
            state,
            t,
            view,
            light: frame,
            wind,
            ..
        } = input;
        let vp = view.vp;
        let gl = &self.gl;
        gl.begin();
        if let Some(p) = scene.plants.as_mut().filter(|_| botanical::visible(state)) {
            p.prepare(gl, state, view);
        }
        self.shadow.render(gl, scene, input, &self.actors);
        self.viewport(input.extent)?;
        let gl = &self.gl;
        let clouds = state.zone.view.has_cloud_sea && state.dungeon().is_none();
        let outside = crate::zone_view::mainland(state.zone.space) && state.dungeon().is_none();
        self.sky(frame, vp);
        let light = &self.light;
        light.pass.begin(gl, state, wind, vp);
        light.env.set(gl, frame, frame.sight);
        let focus = frame.focus;
        gl.uniform4f(
            Some(&light.focus),
            focus.x,
            focus.y,
            focus.z,
            1.12 + 0.35 * (4. * wind).sin(),
        );
        self.scene(&scene.chunks, state, t, view, false);
        if let Some(plants) = scene.botany(state) {
            plants.draw(gl, wind, vp, Some(frame));
        }
        self.actors.color(gl, &scene.heroes, frame, vp);
        self.fx.wildlife(gl, state, vp, 0.);
        gl.program(&light.pass.shader);
        self.bed.resolve(gl, outside || clouds);
        if outside {
            self.sea(&scene.chunks);
            if state.combat.battle.is_none() {
                self.crowns(&scene.chunks, frame, false);
            }
        }
        gl.blend(true);
        gl.depth_mask(false);
        if clouds {
            gl.cull(false);
            gl.vao(None);
            for mode in [13, 14] {
                light.pass.mode.set(gl, mode);
                gl.draw_arrays(Gl::TRIANGLE_STRIP, 0, 4);
            }
            gl.cull(true);
        }
        self.scene(&scene.chunks, state, t, view, true);
        gl.cull(false);
        gl.vao(None);
        self.fx
            .frame(gl, input, false, &scene.heroes, &scene.chunks);
        gl.depth_mask(true);
        if outside && state.combat.battle.is_none() {
            gl.program(&light.pass.shader);
            self.crowns(&scene.chunks, frame, true);
        }
        gl.cull(false);
        gl.blend(false);
        gl.color_mask(true, true, true, true);
        Ok(())
    }

    // Phase A retains the procedural tactical UI, glyphs and spell art. Paint
    // those and the wildlife on the transparent input canvas above the native
    // scene. A depth-only pass keeps tiles, rings and wings behind the actors.
    fn overlay(&mut self, scene: &Scene, frame: FrameView<'_>) -> JsResult {
        self.viewport(frame.extent)?;
        let gl = &self.gl;
        gl.begin();
        gl.clear(Gl::COLOR_BUFFER_BIT | Gl::DEPTH_BUFFER_BIT);
        gl.color_mask(false, false, false, false);
        self.shadow
            .casters(gl, scene, frame, &self.actors, frame.view.vp, true);
        gl.color_mask(true, true, true, true);
        gl.blend_func_separate(
            Gl::SRC_ALPHA,
            Gl::ONE_MINUS_SRC_ALPHA,
            Gl::ONE,
            Gl::ONE_MINUS_SRC_ALPHA,
        );
        gl.blend(true);
        self.fx.wildlife(gl, frame.state, frame.view.vp, 1.);
        gl.cull(false);
        gl.vao(None);
        gl.depth_mask(false);
        self.fx.frame(gl, frame, true, &scene.heroes, &scene.chunks);
        gl.depth_mask(true);
        gl.blend(false);
        gl.blend_func(Gl::SRC_ALPHA, Gl::ONE_MINUS_SRC_ALPHA);
        Ok(())
    }
}

#[cfg(test)]
mod tests;
