//! One pose per visible hero per frame, shared by the sun and camera passes.
mod coverage;
mod wearables;
pub(crate) use wearables::visual_equipment;
mod nature;
pub(super) use nature::under_tree;

use super::{
    Dyes, Environment, Gl, JsResult, Mat4, Material, Program, State, Uniform, matrix, palette,
    scene::Draw, shaders,
};
use crate::glb::{
    self, Layout,
    rig::{Palette, Rig},
};

use crate::camera::actor_visible;
use bevy_math::Vec3;
use js_sys::Array;
use kernel::Team;
use sim_core::MobKind;
use wasm_bindgen::JsCast;
use web_sys::{ImageBitmap, WebGlTexture};

mod pack;
use pack::{Pack, textures};
struct Rigid {
    tint: [f32; 3],
    gait: Option<(f32, f32, f32)>,
    mesh: usize,
    model: Mat4,
    flash: f32,
}

fn model(pos: Vec3, yaw: f32, lunge: f32) -> Mat4 {
    Mat4::from_translation(pos)
        * Mat4::from_rotation_y(yaw)
        * Mat4::from_translation(Vec3::Z * lunge)
}

fn casts_shadow(target: Vec3, model: Mat4) -> bool {
    model.w_axis.truncate().distance_squared(target) <= 22. * 22.
}

impl Rigid {
    fn patrol(kind: u8, mut pos: Vec3, mut yaw: f32, time: f32) -> Self {
        let phase = time * 2.2 + pos.x + pos.z;
        if matches!(kind, 1..=4 | 10) {
            pos.y += 0.065 * phase.sin();
            if matches!(kind, 1 | 10) {
                yaw += 0.16 * (phase * 0.35).sin();
            } else {
                pos.x += 0.065 * (phase * 0.7).cos();
            }
        }
        if kind == MobKind::ThornSprout as u8 {
            yaw += 0.18 * phase.sin();
        }
        Self {
            mesh: usize::from(kind),
            tint: [1.; 3],
            gait: None,
            model: model(pos, yaw, 0.),
            flash: 0.,
        }
    }
}

struct Instance {
    aboard: bool,
    flash: f32,
    class: usize,
    model: Mat4,
    dyes: Dyes,
    gear: [u8; 4],
    pose: Palette,
}

// Only peers can arrive before their atlas. Never substitute a fitting preview.
fn body_for<T>(bodies: &[Option<T>], class: usize, remote: bool) -> Option<(usize, &T)> {
    if let Some(body) = bodies.get(class)?.as_ref() {
        return Some((class, body));
    }
    if !remote {
        return None;
    }
    bodies
        .iter()
        .enumerate()
        .find_map(|(i, b)| Some((i, b.as_ref()?)))
}

struct Pass {
    shader: Program,
    vp: Uniform,
    model: Uniform,
    bones: Uniform,
    skinned: Uniform,
    breeze: Uniform,
    bend: super::Wind,
    gait: Uniform,
    guide: Uniform,
}

impl Pass {
    fn new(gl: &Gl, fragment: &str) -> JsResult<Self> {
        let shader = Program::new(gl, &shaders::hero()?, fragment)?;
        Ok(Self {
            vp: shader.uniform(gl, "u_vp")?,
            model: shader.uniform(gl, "u_model")?,
            bones: shader.uniform(gl, "u_bones[0]")?,
            skinned: shader.uniform(gl, "u_skinned")?,
            breeze: shader.uniform(gl, "u_breeze")?,
            bend: super::Wind::new(gl, &shader)?,
            gait: shader.uniform(gl, "u_gait")?,
            guide: shader.uniform(gl, "u_guide")?,
            shader,
        })
    }

    fn draw(
        &self,
        gl: &Gl,
        heroes: &Heroes,
        vp: Mat4,
        env: Option<&Environment>,
        portrait: Option<&Instance>,
    ) {
        matrix(gl, &self.vp, vp);
        if env.is_some() {
            gl.uniform3f(Some(&heroes.tone), 1., 1., 1.);
        }
        gl.uniform1f(Some(&self.breeze), -1.);
        self.bend.set(gl, heroes.bend);
        let submit = |model| env.is_some() || casts_shadow(heroes.target, model);
        let instances = portrait.map_or(heroes.instances.as_slice(), std::slice::from_ref);
        let bodies = instances.iter().filter(|h| submit(h.model));
        // Bind each visible class atlas once. Depth uses the same meshes and poses.

        gl.uniform1i(Some(&self.skinned), 1);
        for (class, body) in heroes.bodies.iter().enumerate() {
            let Some((_, pack)) = body else { continue };
            let mut bind = true;
            for h in bodies.clone().filter(|h| h.class == class) {
                if bind && env.is_some() {
                    pack.bind(gl);
                    bind = false;
                }
                if env.is_some() {
                    heroes.tint(gl, &h.dyes, h.flash);
                }
                matrix(gl, &self.model, h.model);
                gl.uniform_matrix4fv_with_f32_array(
                    Some(&self.bones),
                    false,
                    h.pose.bones.as_flattened(),
                );
                if wearables::covers_hair(h.gear[0]) {
                    pack.hooded(gl, class, env, h.gear[0] != 3);
                } else {
                    pack.draw(gl, 0, env);
                }
            }
        }
        gl.uniform1i(Some(&self.skinned), 0);
        for (index, pack) in [&heroes.gear, &heroes.wearables].into_iter().enumerate() {
            let Some(pack) = pack else { continue };
            let mut bind = true;
            for h in bodies.clone() {
                let mut tint = true;
                for (slot, &item) in h.gear.iter().enumerate() {
                    let Some(mesh) = wearables::mesh(index, slot, item) else {
                        continue;
                    };
                    if env.is_some() {
                        if bind {
                            pack.bind(gl);
                            bind = false;
                        }
                        if tint {
                            heroes.tint(gl, &h.dyes, h.flash);
                            tint = false;
                        }
                    }
                    matrix(gl, &self.model, h.model * h.pose.sockets[slot]);
                    pack.draw(gl, mesh, env);
                }
            }
        }
        if portrait.is_none() {
            self.draw_props(gl, heroes, env);
        }
    }

    fn draw_props(&self, gl: &Gl, heroes: &Heroes, env: Option<&Environment>) {
        for (pack, instances, plants, props) in [
            (&heroes.monsters, &heroes.enemies, false, false),
            (&heroes.world_props, &heroes.props, false, true),
            (&heroes.nature, &heroes.foliage, true, false),
        ] {
            let Some(pack) = pack else { continue };
            if instances.is_empty() {
                continue;
            }
            if env.is_some() {
                pack.bind(gl);
                if plants {
                    gl.uniform3f(Some(&heroes.tone), 1., 1., 1.);
                    let p = heroes.focus;
                    gl.uniform4f(Some(&heroes.plant_focus), p.x, p.y, p.z, 1.);
                    heroes.tint(gl, &[[1.; 3]; 4], 0.);
                }
            }
            for rigid in instances {
                if env.is_none() && !casts_shadow(heroes.target, rigid.model) {
                    continue;
                }
                if plants {
                    let crown = nature::tree(rigid.mesh);
                    let t = if nature::flexible(rigid.mesh) {
                        heroes.wind
                    } else {
                        -1.
                    };
                    gl.uniform1i(Some(&self.skinned), if crown { 3 } else { 0 });
                    gl.uniform1f(Some(&self.breeze), t);
                } else if props {
                    if let Some((phase, weight, look)) = rigid.gait {
                        gl.uniform1i(Some(&self.skinned), 2);
                        gl.uniform1i(
                            Some(&self.guide),
                            i32::try_from(rigid.mesh).unwrap_or_default(),
                        );
                        gl.uniform4f(
                            Some(&self.gait),
                            phase,
                            weight,
                            heroes.wind + rigid.model.w_axis.x,
                            look,
                        );
                    } else {
                        gl.uniform1i(Some(&self.skinned), 0);
                    }
                }
                if env.is_some() && !plants {
                    gl.uniform3fv_with_f32_array(Some(&heroes.tone), &rigid.tint);
                    heroes.tint(gl, &[[1.; 3]; 4], rigid.flash);
                }
                matrix(gl, &self.model, rigid.model);
                pack.draw(gl, rigid.mesh, env);
            }
            if env.is_some() && plants {
                gl.uniform4f(Some(&heroes.plant_focus), 0., 0., 0., 0.);
            }
        }
    }
}

pub struct Heroes {
    bodies: [Option<(Rig, Pack)>; 8],
    gear: Option<Pack>,
    wearables: Option<Pack>,
    monsters: Option<Pack>,
    world_props: Option<Pack>,
    nature: Option<Pack>,
    plants: Vec<nature::Plant>,
    foliage: Vec<Rigid>,
    target: Vec3,
    focus: Vec3,
    wind: f32,
    bend: (Vec3, f32),
    tone: Uniform,
    plant_focus: Uniform,
    props: Vec<Rigid>,
    enemies: Vec<Rigid>,
    flash: Uniform,
    instances: Vec<Instance>,
    color: Pass,
    depth: Pass,
    env: Environment,
    dyes: Uniform,
}

impl Heroes {
    pub fn new(gl: &Gl) -> JsResult<Self> {
        let color = Pass::new(gl, &shaders::hero_fragment()?)?;
        let env = Environment::new(gl, &color.shader)?;
        for (unit, name) in (1..).zip(["u_albedo_tex", "u_normal_tex", "u_dye_mask_tex"]) {
            gl.uniform1i(Some(&color.shader.uniform(gl, name)?), unit);
        }
        Ok(Self {
            bodies: [const { None }; 8],
            gear: None,
            wearables: None,
            monsters: None,
            world_props: None,
            nature: None,
            plants: vec![],
            foliage: vec![],
            target: Vec3::ZERO,
            focus: Vec3::ZERO,
            wind: 0.,
            bend: (Vec3::ZERO, 0.),
            tone: color.shader.uniform(gl, "u_tone")?,
            plant_focus: color.shader.uniform(gl, "u_plant_focus")?,
            props: vec![],
            enemies: vec![],
            flash: color.shader.uniform(gl, "u_flash")?,
            instances: Vec::new(),
            dyes: color.shader.uniform(gl, "u_dyes[0]")?,
            color,
            env,
            depth: Pass::new(gl, shaders::DEPTH)?,
        })
    }

    pub fn upload(&mut self, gl: &Gl, index: usize, bytes: &[u8], bitmaps: &Array) -> JsResult {
        let (layout, loaded) = match index {
            6 => (Layout::Textured, self.gear.is_some()),
            17 => (Layout::Wearables, self.wearables.is_some()),
            7 => (Layout::Monsters, self.monsters.is_some()),
            8 => (Layout::WorldProps, self.world_props.is_some()),
            9 => (Layout::Nature, self.nature.is_some()),
            10..=14 | 16 => (Layout::Skinned, self.bodies[index - 10].is_some()),
            _ => return Err("unknown textured asset".into()),
        };
        if loaded {
            return Ok(());
        }
        let scene = glb::load(bytes, layout)?;
        let mut meshes = Vec::with_capacity(scene.meshes.len());
        for mesh in &scene.meshes {
            meshes.push(Draw::mesh(gl, mesh)?);
        }
        let pack = Pack {
            meshes,
            materials: scene.materials,
            textures: textures(gl, bitmaps)?,
        };
        if let Some(rig) = scene.rig {
            self.bodies[index - 10] = Some((rig, pack));
        } else if index == 17 {
            self.wearables = Some(pack);
        } else if index == 9 {
            self.plants = nature::layout();
            self.nature = Some(pack);
        } else if index == 8 {
            self.world_props = Some(pack);
        } else if index == 7 {
            self.monsters = Some(pack);
        } else {
            self.gear = Some(pack);
        }
        Ok(())
    }

    fn tint(&self, gl: &Gl, dyes: &Dyes, flash: f32) {
        gl.uniform3fv_with_f32_array(Some(&self.dyes), dyes.as_flattened());
        gl.uniform1f(Some(&self.flash), flash);
    }

    pub fn contacts(&self) -> impl Iterator<Item = (Vec3, f32, bool)> + '_ {
        let guides = self.props.iter().filter(|r| r.mesh < sim_core::NPC_COUNT);
        let roots = self
            .instances
            .iter()
            .map(|h| (h.model.w_axis.truncate(), 0.51, h.aboard));
        roots
            .chain(guides.map(|r| (r.model.w_axis.truncate(), 0.47, false)))
            .chain(
                self.enemies
                    .iter()
                    .map(|r| (r.model.w_axis.truncate(), 0.65, false)),
            )
    }

    pub fn visible_peers(&self) -> u32 {
        u32::try_from(self.instances.len()).unwrap_or_default()
    }

    pub fn prepare(&mut self, state: &State, t: f32, vp: Mat4) {
        self.target = state.camera.target;
        self.bend = super::Wind::sample(state);
        self.wind = if state.ui.reduced_motion { 0. } else { t };
        self.focus = state.hero.local.pos + Vec3::Y * 0.55;
        self.scenery(state, t, vp);
        self.monsters(state, t, vp);
        self.instances.clear();
        for hero in state.visible_heroes(vp) {
            let look = state.look(hero);
            let remote = hero.id != state.hero.local.id;
            let Some((class, (rig, _))) = body_for(&self.bodies, usize::from(look[0]), remote)
            else {
                continue;
            };
            let participant = !remote || state.peers.partners.iter().any(|p| p.id == hero.id);
            let (combat, flash) = if participant {
                let slot = state.ally_slot(hero.id);
                (
                    state.combat.tactics.visual[usize::from(slot)],
                    state.combat.tactics.flash(slot),
                )
            } else {
                Default::default()
            };
            if combat.shrink >= 1.
                || (participant && state.combat.battle.is_some() && combat.hp == 0 && flash == 0.)
            {
                continue;
            }
            let pose = if combat.cast_age > 0. {
                rig.cast(t, combat.cast_age)
            } else if state.hero.preview.is_some() && !state.in_studio() {
                rig.sample(t, 0., 0., None)
            } else {
                // Offset idle breathing without changing walk phases or gesture timing.
                let offset = if remote {
                    f32::from(hero.id.0.to_le_bytes()[0]) * 0.37
                } else {
                    0.
                };
                rig.travelling(
                    t + offset,
                    hero.phase,
                    hero.stride,
                    hero.wave.map(|(_, age)| age),
                    hero.turn,
                )
            };
            let scale = if look[1] == 1 { 0.95 } else { 1. };
            self.instances.push(Instance {
                aboard: hero.aboard,
                class,
                model: model(hero.pos, hero.yaw, combat.lunge())
                    * Mat4::from_scale(Vec3::splat(scale * (1. - combat.shrink))),
                flash,
                dyes: palette(look),
                gear: state.equip(hero),
                pose,
            });
        }
    }

    pub fn color(&self, gl: &Gl, state: &State, t: f32, vp: Mat4, sun: Mat4) {
        gl.disable(Gl::CULL_FACE);
        gl.use_program(Some(&self.color.shader.0));
        self.env.set(gl, state, t, sun);
        self.color.draw(gl, self, vp, Some(&self.env), None);
        gl.enable(Gl::CULL_FACE);
    }

    pub fn depth(&self, gl: &Gl, light: Mat4) {
        gl.use_program(Some(&self.depth.shader.0));
        self.depth.draw(gl, self, light, None, None);
    }
}

#[cfg(test)]
mod tests;

mod scenery;
