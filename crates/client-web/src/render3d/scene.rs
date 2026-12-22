//! Rigid Blender pivots. Mesh buffers are shared by all instances.
use super::{Gl, JsResult};
use crate::{
    glb,
    world_state::{Pose, position},
};
use bevy_math::{Mat4, Vec3};
use kernel::SpaceId;
use std::f32::consts::{FRAC_PI_4, PI};

mod chambers;
use chambers::{HALL, MAIN_CAST};
mod draw;
pub use draw::Draw;

const ISLAND: usize = 5;
const CAST: usize = 6;

const REQUIRED: [&[&str]; 6] = [
    &[
        "Anim_Canopy",
        "Anim_Pond",
        "Anim_Waterfall",
        "Anim_Koi_0",
        "Anim_Koi_1",
        "Anim_Runes",
        "Anim_Lanterns",
    ],
    &[
        "Bridge_Valdoria_Solmere",
        "Bridge_Valdoria_Aethelwood",
        "Suntide_Bay",
        "Anim_Skiff",
        "Interior_Shrine",
        "Anim_Interior_Fire",
    ],
    &[
        "Anim_Solmere_Water",
        "Anim_Solmere_Foliage",
        "Anim_Solmere_Lanterns",
        "Anim_Solmere_Runes",
    ],
    &[
        "Anim_Aethel_Canopy",
        "Anim_Aethel_Spring",
        "Anim_Aethel_Monolith_0",
        "Anim_Aethel_Monolith_1",
        "Anim_Aethel_Runes",
        "Anim_Aethel_Lanterns",
    ],
    &["Golem_Cairn"],
    &[
        "Sun_Dew_Brook",
        "Pond_Cascade",
        "Southern_Cleft",
        "Crypt_Wick_1",
        "Crypt_Wick_2",
    ],
];

pub(crate) fn validate(data: &glb::Scene, index: usize) -> Result<(), &'static str> {
    let required = REQUIRED.get(index).copied().ok_or("unknown chunk")?;
    for &name in required {
        let mut matches = data
            .nodes
            .iter()
            .enumerate()
            .filter(|(_, n)| n.name == name);
        let (i, node) = matches.next().ok_or(name)?;
        let parent = match name {
            "Anim_Interior_Fire" => Some("Interior_Shrine"),
            "Golem_Cairn" => Some("Hero_Golemsmith"),
            _ => None,
        };
        let reachable = data.roots.iter().any(|&r| match parent {
            Some(p) => data.nodes[r].name == p && data.nodes[r].children.contains(&i),
            None => r == i,
        });
        let bound =
            node.mesh.is_some() && (name == "Golem_Cairn" || binding(name) != Motion::Static);
        if !reachable || !bound || matches.next().is_some() {
            return Err(name);
        }
    }
    for n in &data.nodes {
        if n.name.starts_with("Anim_") && !required.contains(&n.name.as_str()) {
            return Err("unbound animation");
        }
    }
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Motion {
    Static,
    Trees,
    Hall,
    Fire,
    Skiff,
    Canopy,
    Foliage,
    Water,
    Runes,
    Lanterns,
    Koi(bool),
    Monolith(bool),
    Bay,
    Bridge,
}

fn binding(name: &str) -> Motion {
    match name {
        "Env_OakTrunk" | "Env_FoliageStatic" | "Redwood" => Motion::Trees,
        "Interior_Shrine" => Motion::Hall,
        "Bridge_Valdoria_Solmere" | "Bridge_Valdoria_Aethelwood" => Motion::Bridge,
        "Suntide_Bay" => Motion::Bay,
        "Anim_Interior_Fire" | "Crypt_Wick_1" | "Crypt_Wick_2" => Motion::Fire,
        "Anim_Skiff" => Motion::Skiff,
        "Anim_Canopy" | "Anim_Aethel_Canopy" => Motion::Canopy,
        "Anim_Solmere_Foliage" => Motion::Foliage,
        "Anim_Koi_0" | "Anim_Koi_1" => Motion::Koi(name.ends_with('1')),
        "Sun_Dew_Brook" | "Pond_Cascade" | "Southern_Cleft" | "Anim_Pond" | "Anim_Waterfall"
        | "Anim_Aethel_Spring" | "Anim_Solmere_Water" => Motion::Water,
        "Anim_Runes" | "Anim_Aethel_Runes" | "Anim_Solmere_Runes" => Motion::Runes,
        "Anim_Lanterns" | "Anim_Aethel_Lanterns" | "Anim_Solmere_Lanterns" => Motion::Lanterns,
        "Anim_Aethel_Monolith_0" | "Anim_Aethel_Monolith_1" => {
            Motion::Monolith(name.ends_with('1'))
        }
        _ => Motion::Static,
    }
}

// Assign the atlas only to exported ground groups. Within a group material
// zero is the dry pigment layer. The other primitives are trim and lights.
fn surface_mode(name: &str, motion: Motion) -> i32 {
    match name {
        "Sanctuary_Ground"
        | "Limestone_Strata"
        | "Resonance_Floor"
        | "Floating_Limestone"
        | "Driftstone_and_Keel"
        | "Awakening_Dais"
        | "Sun_Dew_Meadow"
        | "Four_Limestone_Ramps"
        | "Resonance_Ring"
        | "Initiate_Tally_Forge"
        | "Sky_Pier_Court"
        | "Env_Island"
        | "Bridge_Valdoria_Solmere"
        | "Sea_Arch_Bridge"
        | "Amber_Glade"
        | "Forest_Floor"
        | "Ritual_Circle"
        | "Watchtower_Terrace"
        | "Abbey_Terrace"
        | "Reef" => 8,
        "Honey_Cedar_West"
        | "Honey_Cedar_East"
        | "Village_Quay"
        | "Sky_Pier"
        | "Timber_Footbridge"
        | "Cedar_Jetty"
        | "Bridge_Valdoria_Aethelwood"
        | "Eastern_Cove_Timber_Pier"
        | "Env_Bridge"
        | "Ferry_Quay" => 9,
        "Anim_Canopy" | "Anim_Aethel_Canopy" | "Anim_Solmere_Foliage" | "Env_FoliageStatic" => 10,
        "Sun_Dew_Brook" => 11,
        "Pond_Cascade" | "Southern_Cleft" => 12,
        _ => match motion {
            Motion::Water => 1,
            Motion::Runes | Motion::Monolith(_) => 2,
            Motion::Lanterns => 3,
            Motion::Bay => 5,
            Motion::Fire => 6,
            _ => 0,
        },
    }
}

pub(super) mod layer {
    pub const OPAQUE: u8 = 1;
    pub const BLEND: u8 = 2;
    pub const SHADOW: u8 = 4;
    pub const CROWN: u8 = 8;
    pub const BAY: u8 = 16;
}

// The bay and canopy have independent compositing passes. The other
// three passes share the same zone and combat visibility decision.
fn layers(motion: Motion, hidden: bool) -> u8 {
    use layer::{BAY, BLEND, CROWN, OPAQUE, SHADOW};
    match (motion, hidden) {
        (Motion::Bay, true) => BAY,
        (Motion::Bay, false) => BAY | BLEND,
        (Motion::Canopy, true) => CROWN,
        (Motion::Canopy, false) => CROWN | SHADOW,
        (_, true) => 0,
        (Motion::Water, false) => OPAQUE | SHADOW | BLEND,
        _ => OPAQUE | SHADOW,
    }
}

struct Object {
    node: u16,
    motion: Motion,
    space: SpaceId,
    visible: bool,
    room: u8,
    mode: i32,
}

pub struct Chunk {
    pub nodes: Vec<glb::Node>,
    objects: Vec<Object>,
    models: Vec<Mat4>,
    masks: Vec<u8>,
    pub cairn: Option<usize>,
    pub meshes: Vec<Vec<Draw>>,
    pub materials: Vec<glb::Material>,
    pub index: usize,
}

impl Object {
    fn hidden(&self, s: &super::State) -> bool {
        if s.hero.preview_monster.is_some() {
            return self.room != 4 || !self.visible;
        }
        if s.combat.room.is_some() {
            return !s.walking_tower() || self.room == 0 || !self.visible;
        }
        (s.belfry().is_some() && self.room == 0)
            || self.space != s.zone.space
            || !self.visible
            || s.combat.battle.is_some()
                && matches!(
                    self.motion,
                    Motion::Trees | Motion::Canopy | Motion::Foliage
                )
    }
}

impl Chunk {
    pub fn upload(gl: Option<&Gl>, index: usize, bytes: &[u8]) -> JsResult<Self> {
        let mut data = glb::parse(bytes)?;
        if index == CAST {
            data.dawn_cast()?;
        } else if matches!(index, HALL | MAIN_CAST) {
            chambers::prepare(&mut data, index)?;
        } else {
            validate(&data, index)?;
        }
        // The colored packs still contain old rigid bodies. Upload only live meshes.
        let mut meshes: Vec<Vec<Draw>> = (0..data.meshes.len()).map(|_| vec![]).collect();
        let mut objects = Vec::with_capacity(data.nodes.len());
        let mut models = Vec::with_capacity(data.nodes.len());
        let mut cairn = None;
        for (room, &root) in (1u8..).zip(&data.roots) {
            let parent = &data.nodes[root];
            // The exporter uses one level of children for the bridges and hall.
            let space = crate::zone_view::scene_space(matches!(index, ISLAND | CAST), &parent.name);
            for i in std::iter::once(root).chain(parent.children.iter().copied()) {
                let node = &data.nodes[i];
                let companion = node.name == "Golem_Cairn";
                if parent.name.starts_with("Hero_") && !companion {
                    continue;
                }
                if let Some(mesh) = node.mesh
                    && meshes[mesh].is_empty()
                {
                    meshes[mesh] = Draw::mesh(gl, &data.meshes[mesh])?;
                }
                if companion {
                    cairn = Some(i);
                    continue;
                }
                let motion = binding(&node.name);
                let model = if i == root {
                    node.transform
                } else {
                    parent.transform * node.transform
                };
                models.push(model);
                objects.push(Object {
                    node: u16::try_from(i).map_err(|_| "scene node index")?,
                    motion,
                    space,
                    visible: true,
                    room: match index {
                        HALL => room,
                        CAST | MAIN_CAST => 4,
                        _ => 0,
                    },
                    mode: surface_mode(&node.name, motion),
                });
            }
        }
        Ok(Self {
            nodes: data.nodes,
            models,
            masks: vec![0; objects.len()],
            objects,
            cairn,
            meshes,
            materials: data.materials,
            index,
        })
    }

    pub fn contacts(&self) -> impl Iterator<Item = Vec3> + '_ {
        let n = match self.index {
            CAST => 2,
            MAIN_CAST => 6,
            _ => 0,
        };
        self.masks
            .iter()
            .zip(&self.models)
            .take(n)
            .filter(|(mask, _)| **mask & layer::OPAQUE != 0)
            .map(|(_, m)| m.w_axis.truncate())
    }

    pub fn draws(&self, pass: u8) -> impl Iterator<Item = (&glb::Node, Mat4, i32)> {
        self.masks
            .iter()
            .enumerate()
            .filter(move |(_, mask)| **mask & pass != 0)
            .map(|(i, _)| {
                let object = &self.objects[i];
                (
                    &self.nodes[usize::from(object.node)],
                    self.models[i],
                    object.mode,
                )
            })
    }

    pub fn animate(&mut self, s: &super::State, t: f32) {
        self.update(s, t);
        for (mask, object) in self.masks.iter_mut().zip(&self.objects) {
            *mask = layers(object.motion, object.hidden(s));
        }
    }

    fn update(&mut self, s: &super::State, t: f32) {
        match self.index {
            CAST => return self.cast(s, t),
            MAIN_CAST => return self.mainland_cast(s, t),
            HALL => return self.chamber(s),
            _ => {}
        }
        for (o, model) in self.objects.iter().zip(&mut self.models) {
            match o.motion {
                Motion::Skiff => {
                    *model = Mat4::from_translation(s.zone.skiff.pos)
                        * Mat4::from_rotation_y(s.zone.skiff.yaw)
                        * Mat4::from_rotation_x(0.026 * (t * 1.72).sin())
                        * Mat4::from_rotation_z(0.038 * (t * 2.15).sin());
                }
                Motion::Koi(second) => {
                    *model = koi(
                        t * 0.53 + f32::from(second) * std::f32::consts::PI,
                        0.32 * f32::from(second),
                    );
                }
                Motion::Monolith(second) => {
                    let a = t * 1.16 + f32::from(second) * 2.5;
                    *model = self.nodes[usize::from(o.node)].transform
                        * Mat4::from_translation(Vec3::Y * 0.115 * a.sin())
                        * Mat4::from_rotation_y(0.27 * (a * 0.48).sin());
                }
                _ => {}
            }
        }
    }

    fn cast(&mut self, s: &super::State, t: f32) {
        let echo = echo_model(s, t);
        let boss = chambers::enemy(s, sim_core::MobKind::BellArchon, t);
        let space = if s.belfry().is_some() {
            crate::zone_view::MAINLAND
        } else {
            crate::zone_view::ISLE
        };
        // Both models face -Z in the source pack. The wake-up point is south.
        self.objects[0].mode = if s.camera.speaker().0 == 4 { 19 } else { 16 };
        if let Some((_, pos, yaw, _)) = s.residents().next() {
            let (pos, yaw) = s.camera.speaking(4).unwrap_or((pos, yaw));
            self.objects[0].visible = s.hero.preview.is_none()
                && s.combat.room.is_none()
                && s.net.online
                && s.outside_arena(pos, 2.);
            self.models[0] = Mat4::from_translation(pos) * Mat4::from_rotation_y(yaw + PI);
        }
        for (i, o) in self.objects[1..].iter_mut().enumerate() {
            if self.nodes[usize::from(o.node)].name == "Mob_BellArchon_Boss" {
                o.space = crate::zone_view::MAINLAND;
                o.mode = 7;
                o.visible = boss.is_some();
                if let Some(m) = boss {
                    self.models[i + 1] = m;
                }
                continue;
            }
            o.space = space;
            o.visible = echo.is_some();
            if let Some(model) = echo {
                o.mode = 7;
                self.models[i + 1] =
                    model * self.nodes[usize::from(o.node)].transform * orbit(i, t);
            }
        }
    }
}

// Axes from the three mid-clip quaternions in HollowEcho_Resonance.
// Each ring turns once per eight seconds around its own exported pivot.
fn orbit(part: usize, t: f32) -> Mat4 {
    let axis = match part {
        1 => Vec3::Y,
        2 => Vec3::new(-0.366_421, 0.906_923, -0.207_912),
        3 => Vec3::new(-0.503_783, -0.838_436, 0.207_912),
        _ => return Mat4::IDENTITY,
    };
    Mat4::from_axis_angle(axis, t * FRAC_PI_4)
}

fn echo_model(s: &super::State, t: f32) -> Option<Mat4> {
    if let Some(kind) = s.hero.preview_monster {
        return matches!(kind, 3 | 16).then(|| chambers::display_model(s, 1.));
    }
    let mut body = Mat4::IDENTITY;
    let (pos, yaw, tilt, lunge) = if s.combat.room.is_some() {
        let p = s
            .staged(t)
            .into_iter()
            .find(|p| p.kind == sim_core::MobKind::BelfryEcho)?;
        body = p.body;
        (p.pos, p.yaw, 0., 0.)
    } else if let Some(b) = &s.combat.battle {
        let u = b.units.iter().find(|u| {
            matches!(
                u.kind,
                Some(sim_core::MobKind::HollowEcho | sim_core::MobKind::BelfryEcho)
            )
        })?;
        let p = s.combat.tactics.visual.get(usize::from(u.id))?;
        let life = s.combat.tactics.life(b, u.id);
        if life.gone {
            return None;
        }
        body = life.body(u.kind?, if s.ui.reduced_motion { 0. } else { t }, u.id);
        (
            p.pos + life.recoil + Vec3::Y * p.hop,
            p.yaw,
            p.tilt,
            p.lunge(),
        )
    } else {
        let (_, p) = s
            .combat
            .mobs
            .iter()
            .zip(s.combat.tactics.patrols)
            .find(|(m, _)| m.id == sim_core::HOLLOW_ECHO.id && m.alive && !m.in_combat)?;
        (p.pos, p.yaw, 0., 0.)
    };
    // A slow hover on two unrelated rhythms never looks like a loop.
    let t = if s.ui.reduced_motion { 0. } else { t };
    let lift = 0.026 * (t * 2. * FRAC_PI_4).sin() + 0.05 * (t * 0.61).sin();
    let tilt = tilt + 0.045 * (t * 0.83).sin();
    Some(
        Mat4::from_translation(pos + Vec3::Y * lift)
            * Mat4::from_rotation_y(yaw)
            * Mat4::from_translation(Vec3::Z * lunge)
            * Mat4::from_rotation_z(-tilt)
            * body
            * Mat4::from_rotation_y(PI),
    )
}

fn koi(t: f32, offset: f32) -> Mat4 {
    let a = 2. * t + offset;
    let center = position(sim_core::POND_CENTER);
    let pos = center + Vec3::new(1.39 * t.cos(), -0.015 + 0.014 * a.cos(), 0.84 * a.sin());
    let yaw = (-1.39 * t.sin()).atan2(1.68 * a.cos()) + 0.12 * (t * 13.).sin();
    Mat4::from_translation(pos) * Mat4::from_rotation_y(yaw)
}

pub fn cairn(n: &glb::Node, hero: &Pose, t: f32) -> Mat4 {
    let bob = 0.18 + 0.075 * (t * 2.45).sin();
    Mat4::from_translation(hero.pos + Vec3::Y * bob)
        * Mat4::from_rotation_y(hero.yaw + t * 0.53)
        * n.transform
        * Mat4::from_rotation_y(-t * 0.36)
}

#[cfg(test)]
mod tests;
