//! One pose per visible hero per frame, shared by the sun and camera passes.
mod coverage;
mod gpu;
mod wearables;
pub(crate) use wearables::visual_equipment;
mod nature;
mod saddle;
pub(super) use nature::under_tree;
use saddle::Saddle;

use super::{
    Cached, Dyes, Environment, Gl, GlStateCache, JsResult, Mat4, Material, Program, State, Uniform,
    matrix, palette, scene::Draw, shaders,
};
use crate::glb::{
    self, Layout,
    rig::{Palette, Rig},
};

use crate::{camera::Frustum, world_state::Pose};
use bevy_math::Vec3;
use js_sys::Array;
use kernel::Team;
use sim_core::MobKind;
use wasm_bindgen::JsCast;
use web_sys::{ImageBitmap, WebGlTexture};

mod rigids;
mod stance;
use rigids::Rigids;
mod pack;
use pack::{Pack, textures};
// Body slot after the classes. Its pack has one mesh per mount and no rig.
const MOUNTS: usize = 8;

struct Rigid {
    tint: [f32; 3],
    gait: (f32, f32, f32),
    mesh: u16,
    model: Mat4,
    flash: f32,
}

fn model(pos: Vec3, yaw: f32, lunge: f32) -> Mat4 {
    Mat4::from_translation(pos)
        * Mat4::from_rotation_y(yaw)
        * Mat4::from_translation(Vec3::Z * lunge)
}

fn casts_shadow(target: Vec3, position: Vec3) -> bool {
    position.distance_squared(target) <= 22. * 22.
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
            mesh: u16::from(kind),
            tint: [1.; 3],
            gait: Default::default(),
            model: model(pos, yaw, 0.),
            flash: 0.,
        }
    }
}

// Class, shadow, gear and contact scans share a small key. A rejected
// candidate never pulls in the 24 bone matrices and four socket transforms.
struct DrawKey {
    root: Vec3,
    // Eight and above are the three mount meshes.
    class: u8,
    aboard: bool,
    seated: bool,
    shadow: bool,
    gear: [u8; 4],
}

impl DrawKey {
    fn body(&self) -> (usize, usize) {
        let class = usize::from(self.class);
        (class.min(MOUNTS), class.saturating_sub(MOUNTS))
    }
}

struct Instance {
    flash: f32,
    model: Mat4,
    dyes: Dyes,
    pose: Palette,
}

// Only peers can arrive before their atlas. Never substitute a fitting preview.
fn body_for<T>(bodies: &[Option<T>], class: u8, remote: bool) -> Option<(u8, &T)> {
    if let Some(body) = bodies.get(usize::from(class))?.as_ref() {
        return Some((class, body));
    }
    if !remote {
        return None;
    }
    (0_u8..)
        .zip(bodies)
        .find_map(|(i, b)| Some((i, b.as_ref()?)))
}

struct Pass {
    shader: Program,
    vp: Uniform,
    model: Uniform,
    bones: Uniform,
    skinned: Cached<i32>,
    breeze: Cached<f32>,
    bend: Cached<[f32; 4]>,
    gait: Uniform,
    guide: Uniform,
}

impl Pass {
    fn new(gl: &Gl, fragment: &str) -> JsResult<Self> {
        let shader = Program::new(gl, &shaders::hero()?, fragment)?;
        let [vp, model, bones, skinned, breeze, gait, guide, bend] = shader.uniforms(
            gl,
            &[
                "u_vp",
                "u_model",
                "u_bones[0]",
                "u_skinned",
                "u_breeze",
                "u_gait",
                "u_guide",
                "u_hero_pos",
            ],
        )?;
        Ok(Self {
            vp,
            model,
            bones,
            skinned: skinned.into(),
            breeze: breeze.into(),
            bend: bend.into(),
            gait,
            guide,
            shader,
        })
    }

    fn draw(
        &self,
        gl: &GlStateCache,
        heroes: &Heroes,
        vp: Mat4,
        color: Option<&Programs>,
        portrait: Option<(&DrawKey, &Instance)>,
    ) {
        matrix(gl, &self.vp, vp);
        let env = color.map(|programs| &programs.env);
        if let Some(programs) = color {
            programs.tone.set(gl, [1.; 3]);
        }
        self.breeze.set(gl, -1.);
        self.bend.set(gl, heroes.bend);
        let (keys, instances) = match portrait {
            Some((k, h)) => (std::slice::from_ref(k), std::slice::from_ref(h)),
            None => (heroes.keys.as_slice(), heroes.instances.as_slice()),
        };
        let bodies = keys
            .iter()
            .zip(instances)
            .filter(|(k, _)| env.is_some() || k.shadow);
        // Bind each visible class atlas once. Depth uses the same meshes and poses.

        self.skinned.set(gl, 1);
        for (class, body) in heroes.bodies.iter().enumerate() {
            let Some((_, pack)) = body else { continue };
            let mut bind = true;
            for (k, h) in bodies.clone().filter(|(k, _)| k.body().0 == class) {
                if bind && env.is_some() {
                    pack.bind(gl);
                    bind = false;
                }
                if let Some(programs) = color {
                    programs.tint(gl, &h.dyes, h.flash);
                }
                matrix(gl, &self.model, h.model);
                gl.uniform_matrix4fv_with_f32_array(
                    Some(&self.bones),
                    false,
                    h.pose.bones.as_flattened(),
                );
                if wearables::covers_hair(k.gear[0]) {
                    pack.hooded(gl, class, env, k.gear[0]);
                } else {
                    pack.draw(gl, k.body().1, env);
                }
            }
        }
        self.skinned.set(gl, 0);
        for (index, pack) in [&heroes.gear, &heroes.wearables].into_iter().enumerate() {
            let Some(pack) = pack else { continue };
            let mut bind = true;
            for (k, h) in bodies.clone() {
                let mut tint = true;
                for (slot, &item) in k.gear.iter().enumerate() {
                    let Some(mesh) = wearables::mesh(index, slot, item) else {
                        continue;
                    };
                    if let Some(programs) = color {
                        if bind {
                            pack.bind(gl);
                            bind = false;
                        }
                        if tint {
                            programs.tint(gl, &h.dyes, h.flash);
                            tint = false;
                        }
                    }
                    matrix(gl, &self.model, h.model * h.pose.sockets[slot]);
                    pack.draw(gl, mesh, env);
                }
            }
        }
        if portrait.is_none() {
            self.draw_props(gl, heroes, color);
        }
    }
}

pub struct Heroes {
    bodies: [Option<(Option<Rig>, Pack)>; MOUNTS + 1],
    gear: Option<Pack>,
    wearables: Option<Pack>,
    monsters: Option<Pack>,
    world_props: Option<Pack>,
    nature: Option<Pack>,
    plants: nature::Plantings,
    foliage: Rigids,
    target: Vec3,
    focus: Vec3,
    wind: f32,
    bend: [f32; 4],
    props: Rigids,
    enemies: Rigids,
    keys: Vec<DrawKey>,
    instances: Vec<Instance>,
}

pub(super) struct Programs {
    tone: Cached<[f32; 3]>,
    plant_focus: Uniform,
    flash: Cached<f32>,
    color: Pass,
    depth: Pass,
    env: Environment,
    dyes: Cached<Dyes>,
}

impl Programs {
    pub fn new(gl: &Gl) -> JsResult<Self> {
        let color = Pass::new(gl, &shaders::hero_fragment()?)?;
        let env = Environment::new(gl, &color.shader)?;
        for (unit, name) in (1..).zip(["u_albedo_tex", "u_normal_tex", "u_dye_mask_tex"]) {
            gl.uniform1i(Some(&color.shader.uniform(gl, name)?), unit);
        }
        let [tone, plant_focus, flash, dyes] = color
            .shader
            .uniforms(gl, &["u_tone", "u_plant_focus", "u_flash", "u_dyes[0]"])?;
        Ok(Self {
            tone: tone.into(),
            plant_focus,
            flash: flash.into(),
            dyes: dyes.into(),
            color,
            env,
            depth: Pass::new(gl, shaders::DEPTH)?,
        })
    }

    fn tint(&self, gl: &GlStateCache, dyes: &Dyes, flash: f32) {
        self.dyes.set(gl, dyes);
        self.flash.set(gl, flash);
    }
}

impl Heroes {
    pub fn new() -> Self {
        Self {
            bodies: [const { None }; MOUNTS + 1],
            gear: None,
            wearables: None,
            monsters: None,
            world_props: None,
            nature: None,
            plants: nature::Plantings::default(),
            foliage: Rigids::new(nature::COUNT + 24),
            target: Vec3::ZERO,
            focus: Vec3::ZERO,
            wind: 0.,
            bend: [0.; 4],
            props: Rigids::new(10 + super::columns::PATROLS),
            enemies: Rigids::new(2 * super::columns::PATROLS),
            keys: Vec::with_capacity(super::columns::HEROES),
            instances: Vec::with_capacity(super::columns::HEROES),
        }
    }

    pub fn upload(
        &mut self,
        gl: Option<&Gl>,
        index: usize,
        bytes: &[u8],
        bitmaps: &Array,
    ) -> JsResult {
        let (layout, loaded) = match index {
            6 => (Layout::Textured, self.gear.is_some()),
            17 => (Layout::Wearables, self.wearables.is_some()),
            7 => (Layout::Monsters, self.monsters.is_some()),
            8 => (Layout::WorldProps, self.world_props.is_some()),
            9 => (Layout::Nature, self.nature.is_some()),
            10..=14 | 16 => (Layout::Skinned, self.bodies[index - 10].is_some()),
            18 => (Layout::Mounts, self.bodies[MOUNTS].is_some()),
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
            textures: gl
                .map(|ctx| textures(ctx, bitmaps))
                .transpose()?
                .unwrap_or_default(),
        };
        if index == 17 {
            self.wearables = Some(pack);
        } else if index >= 10 {
            self.bodies[index - 10] = Some((scene.rig, pack));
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

    pub fn contacts(&self) -> impl Iterator<Item = (Vec3, f32, bool)> + '_ {
        let guides = self
            .props
            .roots()
            .filter(|&(_, mesh)| usize::from(mesh) < sim_core::NPC_COUNT);
        let feet = self.keys.iter().filter(|k| !k.seated);
        let roots = feet.map(|k| {
            let radius = if k.body().0 == MOUNTS { 0.95 } else { 0.51 };
            (k.root, radius, k.aboard)
        });
        roots
            .chain(guides.map(|(p, _)| (p, 0.47, false)))
            .chain(self.enemies.positions.iter().map(|p| (p, 0.65, false)))
    }

    pub fn visible_peers(&self) -> u32 {
        let heroes = self.keys.iter().filter(|k| k.body().0 != MOUNTS);
        u32::try_from(heroes.count()).unwrap_or_default()
    }

    pub fn prepare(&mut self, state: &State, t: f32, view: &Frustum) {
        self.target = state.camera.target;
        self.bend = super::wind::sample(state);
        self.wind = if state.ui.reduced_motion { 0. } else { t };
        self.focus = state.hero.local.pos + Vec3::Y * 0.55;
        self.scenery(state, t, view);
        self.monsters(state, t, view);
        self.keys.clear();
        self.instances.clear();
        for hero in state.visible_heroes(view) {
            let look = state.look(hero);
            let remote = hero.id != state.hero.local.id;
            if !remote && state.camera.close_up() {
                continue;
            }
            let Some((class, (Some(rig), _))) = body_for(&self.bodies, look[0], remote) else {
                continue;
            };
            let participant = !remote || state.peers.partners.iter().any(|p| p.id == hero.id);
            let battle = state.combat.battle.as_ref().filter(|_| participant);
            let (combat, flash, life) = if let Some(b) = battle {
                let slot = state.ally_slot(hero.id);
                let tactics = &state.combat.tactics;
                (
                    tactics.visual[usize::from(slot)],
                    tactics.flash(slot),
                    tactics.life(b, slot),
                )
            } else {
                Default::default()
            };
            if combat.shrink >= 1. || life.gone {
                continue;
            }
            let ground = model(hero.pos + life.recoil, hero.yaw, combat.lunge()) * life.topple();
            let shadow = casts_shadow(self.target, hero.pos);
            let saddle = self.bodies[MOUNTS]
                .as_ref()
                .and_then(|_| Saddle::sample(state, hero, t));
            let pose = if let Some(s) = &saddle {
                rig.seated(t, &s.joints, hero.wave.map(|(_, age)| age))
            } else if battle.is_some() {
                rig.fight(
                    self.wind + f32::from(hero.id.0.to_le_bytes()[0]) * 0.37,
                    [hero.phase, hero.stride, hero.turn],
                    combat.cast_age,
                    hero.class,
                    &life,
                )
            } else {
                saddle::attitude(rig, state, hero, t)
            };
            let seated = saddle.is_some();
            let seat = saddle.map_or(Mat4::IDENTITY, |s| self.mount(s, hero.pos, ground, shadow));
            let scale = if look[1] == 1 { 0.95 } else { 1. };
            let model = ground * seat * Mat4::from_scale(Vec3::splat(scale * (1. - combat.shrink)));
            self.keys.push(DrawKey {
                root: ground.w_axis.truncate(),
                aboard: hero.aboard,
                seated,
                class,
                shadow,
                gear: state.equip(hero),
            });
            self.instances.push(Instance {
                model,
                flash,
                dyes: palette(look),
                pose,
            });
        }
    }
}

impl Programs {
    pub fn color(
        &self,
        gl: &GlStateCache,
        actors: &Heroes,
        frame: &super::environment::FrameLight,
        vp: Mat4,
    ) {
        gl.cull(false);
        gl.program(&self.color.shader);
        self.env.set(gl, frame, frame.plants);
        self.color.draw(gl, actors, vp, Some(self), None);
        gl.cull(true);
    }

    pub fn depth(&self, gl: &GlStateCache, actors: &Heroes, light: Mat4) {
        gl.program(&self.depth.shader);
        self.depth.draw(gl, actors, light, None, None);
    }
}

#[cfg(test)]
mod tests;

mod scenery;
