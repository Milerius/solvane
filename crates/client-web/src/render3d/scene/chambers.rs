//! Both stairways, all floors and the surroundings share one coordinate system.
use super::{Chunk, Mat4, PI, Vec3, glb, layer};
use crate::world_state::{State, ground, tile};
use sim_core::MobKind;

pub(super) const HALL: usize = 8;
pub(super) const MAIN_CAST: usize = 9;
pub(super) const CRYPT: usize = 10;
pub(super) const FACADES: usize = 11;

fn door(name: &str) -> u8 {
    match name {
        "Gate_Nave_North" => 1,
        "Gate_Gallery_North" => 2,
        "Door_Sanctum_Exit" => 3,
        _ => 0,
    }
}

pub(super) fn prepare(scene: &mut glb::Scene, slot: usize) -> Result<(), &'static str> {
    let names: &[&str] = match slot {
        HALL => &["Navigators_Nave", "Pendulum_Gallery", "Spire_Crown"],
        CRYPT => &["Silt_Steps", "Counterweight_Hall", "Wardens_Vault"],
        FACADES => &["Entrance_SunkenBelfry", "Entrance_SilentCrypt"],
        MAIN_CAST => &[
            "NPC_BridgeKeeper",
            "NPC_TideCantor",
            "NPC_RootWarden",
            "Mob_BronzeSentinel",
            "Mob_TideLurker",
            "Mob_ThornStalker",
        ],
        _ => return Err("unknown pack"),
    };
    let spine = matches!(slot, HALL | CRYPT);
    if scene.roots.len() != if spine { 23 } else { names.len() } {
        return Err("missing roots");
    }
    for (root, name) in scene.roots.iter_mut().zip(names) {
        let n = &scene.nodes[*root];
        if &n.name != name {
            return Err("unexpected root");
        }
        if name.starts_with("NPC_") {
            *root = *n
                .children
                .iter()
                .find(|&&i| scene.nodes[i].mesh.is_some())
                .ok_or("missing actor")?;
        }
        if !spine && scene.nodes[*root].mesh.is_none() {
            return Err("missing mesh");
        }
    }
    if spine {
        let mut hinges = 0;
        for &root in &scene.roots {
            let n = &scene.nodes[root];
            let stage = door(&n.name);
            if stage != 0 && n.children.len() == 2 {
                hinges |= 1 << stage;
            } else if n.mesh.is_none()
                && !names.contains(&n.name.as_str())
                && !matches!(
                    n.name.as_str(),
                    "Gallery_Rise" | "Sanctum_Bridge" | "South_Entry_Arch"
                )
            {
                return Err("unbound fixture");
            }
        }
        if hinges != 14 || scene.meshes.len() != 14 {
            return Err("missing doors");
        }
    }
    Ok(())
}

pub(super) fn display_model(s: &State, scale: f32) -> Mat4 {
    Mat4::from_translation(s.hero.local.pos)
        * Mat4::from_rotation_y(s.hero.local.yaw + PI)
        * Mat4::from_scale(Vec3::splat(scale))
}

pub(super) fn enemy(s: &State, kind: MobKind, t: f32) -> Option<Mat4> {
    if let Some(selected) = s.hero.preview_monster {
        let scale = if kind == MobKind::BellArchon {
            0.6
        } else {
            0.8
        };
        return (selected == kind as u8).then(|| display_model(s, scale));
    }
    if let Some(v) = &s.combat.room {
        let m = v.pack.iter().find(|p| p.0 == kind as u8)?;
        let p = crate::world_state::position(sim_core::spine::point(m.1));
        let phase = if s.ui.reduced_motion {
            0.
        } else {
            (t * 1.9 + p.x).sin()
        };
        return Some(
            Mat4::from_translation(p)
                * Mat4::from_rotation_y(PI + 0.06 * phase)
                * Mat4::from_rotation_x(0.018 * phase),
        );
    }
    let b = s.belfry()?;
    let unit = b.units.iter().find(|u| u.kind == Some(kind))?;
    let pose = s.combat.tactics.visual.get(usize::from(unit.id))?;
    let life = s.combat.tactics.life(b, unit.id);
    let clock = if s.ui.reduced_motion { 0. } else { t };
    // The body faces +Z. These exports face the other way.
    (!life.gone).then(|| {
        Mat4::from_translation(pose.pos + life.recoil + Vec3::Y * pose.hop)
            * Mat4::from_rotation_y(pose.yaw)
            * Mat4::from_translation(Vec3::Z * pose.lunge())
            * Mat4::from_rotation_z(-pose.tilt)
            * life.body(kind, clock, unit.id)
            * Mat4::from_rotation_y(PI)
    })
}

impl Chunk {
    pub(super) fn mainland_cast(&mut self, s: &State, t: f32) {
        let stands = crate::world_state::STORY_CAST;
        let kinds = [
            MobKind::BronzeSentinel,
            MobKind::TideLurker,
            MobKind::ThornStalker,
        ];
        for ((i, o), actor) in self.objects.iter_mut().enumerate().zip(20_u8..) {
            o.mode = 7;
            let model = if let Some(&stand) = stands.get(i) {
                if s.camera.speaker().0 == actor {
                    o.mode = i32::from(actor);
                }
                let pos = ground(crate::zone_view::MAINLAND, stand);
                let d = s.hero.local.pos - pos;
                let yaw = if d.length_squared() < 9. {
                    d.x.atan2(d.z)
                } else {
                    0.
                };
                (s.net.online
                    && s.combat.room.is_none()
                    && s.hero.preview.is_none()
                    && s.combat.battle.is_none())
                .then(|| {
                    Mat4::from_translation(pos)
                        * Mat4::from_rotation_y(yaw + PI + 0.035 * (t + pos.x).sin())
                })
            } else {
                kinds.get(i - 3).and_then(|&k| enemy(s, k, t))
            };
            o.visible = model.is_some();
            if let Some(m) = model {
                self.models[i] = m;
            }
        }
    }

    pub(in crate::render3d) fn casts(&self, n: &glb::Node) -> bool {
        !matches!(self.index, HALL | CRYPT) || n.name == "Cloister_Masonry"
    }

    pub(super) fn chamber(&mut self, s: &State) {
        let id = if self.index == HALL {
            sim_core::BELFRY_DUNGEON
        } else {
            sim_core::SILENT_CRYPT
        };
        if s.dungeon() != Some(id) || s.hero.preview_monster.is_some() {
            self.masks.fill(0);
            return;
        }
        let battle = s.combat.battle.as_ref();
        let (unlocked, tier) = if let Some(v) = &s.combat.room {
            (v.unlocked, v.tier)
        } else if let Some(b) = battle {
            (b.dungeon_room.saturating_sub(1), b.resonance_tier)
        } else {
            return;
        };
        let active = battle.and_then(|b| Some(tile(b, b.active_pillar?)));
        // A door parent carries the authored centre, its two children carry
        // opposite local hinges. Rebuild from bind pose, never accumulate a turn.
        for (i, o) in self.objects.iter_mut().enumerate() {
            let n = &self.nodes[usize::from(o.node)];
            let Some(mesh) = n.mesh else { continue };
            self.masks[i] = layer::OPAQUE;
            if n.name == "Cloister_Masonry" {
                self.masks[i] |= layer::SHADOW;
            }
            // Material slots are exported by spines/pack.py, one draw per batch.
            let model = &mut self.models[i];
            o.mode = match self.meshes[mesh][0].material {
                2 => 25, // moving cloth
                3 => 6,  // flame
                4 => {
                    let level = n.name.as_bytes().last().copied().unwrap_or_default();
                    if level <= b'1' + tier.min(3) { 2 } else { 26 }
                }
                5 => 24, // tide
                6 => 23, // paving and stairs
                _ if n.name.starts_with("Resonant_Bell_") => {
                    if active.is_some_and(|p| p.distance_squared(model.w_axis.truncate()) < 0.001) {
                        18
                    } else {
                        19
                    }
                }
                _ => 17,
            };
            let parent = &self.nodes[usize::from(o.parent)];
            let gate = door(&parent.name);
            if gate != 0 {
                let t = match gate.cmp(&unlocked) {
                    std::cmp::Ordering::Less => 1.,
                    std::cmp::Ordering::Equal => {
                        if battle.is_some() {
                            1.
                        } else {
                            s.combat.seal
                        }
                    }
                    std::cmp::Ordering::Greater => 0.,
                };
                *model = hinge(parent.transform, n.transform, gate, t);
            }
        }
    }
}

fn hinge(origin: Mat4, mut leaf: Mat4, gate: u8, t: f32) -> Mat4 {
    let fraction = t * t * (3. - 2. * t);
    let pivot = leaf.w_axis.truncate();
    leaf.w_axis = bevy_math::Vec4::W;
    // The treads rise under the opening leaves, so their cams lift them clear.
    let (lift, swing) = if gate < 3 {
        let rise = if gate == 1 { 0.215 } else { 0.305 };
        let cams = (fraction * 8.).min(1.) + (fraction * 2.15).min(1.);
        (rise * cams, ((fraction - 0.125) / 0.875).max(0.))
    } else {
        (0., fraction)
    };
    let angle = -pivot.x.signum() * 98_f32.to_radians() * swing;
    origin * Mat4::from_translation(pivot + Vec3::Y * lift) * Mat4::from_rotation_y(angle) * leaf
}
