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
pub enum Motion {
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
fn surface_mode(name: &str) -> i32 {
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
        _ if binding(name) == Motion::Water => 1,
        _ => 0,
    }
}

pub struct Object {
    pub index: usize,
    pub motion: Motion,
    space: SpaceId,
    visible: bool,
    room: u8,
    pub model: Mat4,
    pub mode: i32,
}

pub struct Chunk {
    pub nodes: Vec<glb::Node>,
    pub objects: Vec<Object>,
    pub cairn: Option<usize>,
    pub meshes: Vec<Vec<Draw>>,
    pub materials: Vec<glb::Material>,
    pub index: usize,
}

impl Object {
    pub fn hidden(&self, s: &super::State) -> bool {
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
    pub fn upload(gl: &Gl, index: usize, bytes: &[u8]) -> JsResult<Self> {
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
        let mut objects = vec![];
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
                objects.push(Object {
                    index: i,
                    motion,
                    space,
                    visible: true,
                    room: match index {
                        HALL => room,
                        CAST | MAIN_CAST => 4,
                        _ => 0,
                    },
                    model,
                    mode: surface_mode(&node.name),
                });
            }
        }
        Ok(Self {
            nodes: data.nodes,
            objects,
            cairn,
            meshes,
            materials: data.materials,
            index,
        })
    }

    pub fn contacts(&self, s: &super::State) -> impl Iterator<Item = Vec3> {
        self.objects
            .iter()
            .take(if self.index == CAST { 2 } else { 6 })
            .filter(move |o| matches!(self.index, CAST | MAIN_CAST) && !o.hidden(s))
            .map(|o| o.model.w_axis.truncate())
    }

    pub fn animate(&mut self, s: &super::State, t: f32) {
        match self.index {
            CAST => return self.cast(s, t),
            MAIN_CAST => return self.mainland_cast(s, t),
            HALL => return self.chamber(s),
            _ => {}
        }
        for o in &mut self.objects {
            let m = self.nodes[o.index].transform;
            match o.motion {
                Motion::Static
                | Motion::Trees
                | Motion::Hall
                | Motion::Bridge
                | Motion::Canopy
                | Motion::Foliage
                | Motion::Water => {}
                Motion::Skiff => {
                    o.model = Mat4::from_translation(s.zone.skiff.pos)
                        * Mat4::from_rotation_y(s.zone.skiff.yaw)
                        * Mat4::from_rotation_x(0.026 * (t * 1.72).sin())
                        * Mat4::from_rotation_z(0.038 * (t * 2.15).sin());
                }
                Motion::Koi(second) => {
                    o.model = koi(
                        t * 0.53 + f32::from(second) * std::f32::consts::PI,
                        0.32 * f32::from(second),
                    );
                }
                Motion::Monolith(second) => {
                    let a = t * 1.16 + f32::from(second) * 2.5;
                    o.model = m
                        * Mat4::from_translation(Vec3::Y * 0.115 * a.sin())
                        * Mat4::from_rotation_y(0.27 * (a * 0.48).sin());
                    o.mode = 2;
                }
                Motion::Runes => o.mode = 2,
                Motion::Lanterns => o.mode = 3,
                Motion::Bay => o.mode = 5,
                Motion::Fire => o.mode = 6,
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
        self.objects[0].mode = 16;
        if let Some((_, pos, yaw, _)) = s.residents().next() {
            self.objects[0].visible = s.hero.preview.is_none()
                && s.combat.room.is_none()
                && s.net.online
                && s.outside_arena(pos, 2.);
            self.objects[0].model = Mat4::from_translation(pos) * Mat4::from_rotation_y(yaw + PI);
        }
        for (i, o) in self.objects[1..].iter_mut().enumerate() {
            if self.nodes[o.index].name == "Mob_BellArchon_Boss" {
                o.space = crate::zone_view::MAINLAND;
                o.mode = 7;
                o.visible = boss.is_some();
                if let Some(m) = boss {
                    o.model = m;
                }
                continue;
            }
            o.space = space;
            o.visible = echo.is_some();
            if let Some(model) = echo {
                o.mode = 7;
                o.model = model * self.nodes[o.index].transform * orbit(i, t);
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
    let (pos, yaw, tilt, lunge) = if let Some(room) = &s.combat.room {
        let p = room
            .pack
            .iter()
            .find(|p| p.0 == sim_core::MobKind::BelfryEcho as u8)?;
        (position(room.point(p.1)), 0., 0., 0.)
    } else if let Some(b) = &s.combat.battle {
        let u = b.units.iter().find(|u| {
            matches!(
                u.kind,
                Some(sim_core::MobKind::HollowEcho | sim_core::MobKind::BelfryEcho)
            )
        })?;
        let p = s.combat.tactics.visual.get(usize::from(u.id))?;
        if p.hp == 0 && s.combat.tactics.flash(u.id) == 0. {
            return None;
        }
        (p.pos + Vec3::Y * p.hop, p.yaw, p.tilt, p.lunge())
    } else {
        let (_, p) = s
            .combat
            .mobs
            .iter()
            .zip(s.combat.tactics.patrols)
            .find(|(m, _)| m.id == sim_core::HOLLOW_ECHO.id && m.alive && !m.in_combat)?;
        (p.pos, p.yaw, 0., 0.)
    };
    let lift = 0.026 * (t * 2. * FRAC_PI_4).sin();
    Some(
        Mat4::from_translation(pos + Vec3::Y * lift)
            * Mat4::from_rotation_y(yaw + PI)
            * Mat4::from_translation(-Vec3::Z * lunge)
            * Mat4::from_rotation_z(tilt),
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
