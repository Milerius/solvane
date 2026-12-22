//! Runtime scene slots 8 and 9. The host supplies the NW cell centre,
//! already in the chamber root's world coordinates.
use super::{Chunk, Mat4, PI, Vec3, glb};
use crate::world_state::{State, ground, tile};
use sim_core::MobKind;

pub(super) const HALL: usize = 8;
pub(super) const MAIN_CAST: usize = 9;

pub(super) fn prepare(scene: &mut glb::Scene, slot: usize) -> Result<(), &'static str> {
    let names: &[&str] = match slot {
        HALL => &["Navigators_Nave", "Pendulum_Gallery", "Spire_Crown"],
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
    if scene.roots.len() != names.len() {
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
        if scene.nodes[*root].mesh.is_none() {
            return Err("missing mesh");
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
        let p = crate::world_state::position(v.point(m.1));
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

    pub(super) fn chamber(&mut self, s: &State) {
        for (o, model) in self.objects.iter_mut().zip(&self.models) {
            o.visible = false;
            if let Some(v) = &s.combat.room {
                o.visible = s.walking_tower() && (v.flags & 3) == o.room;
                o.mode = 17;
                continue;
            }
            let Some(b) = s.belfry() else { continue };
            if b.dungeon_room != o.room {
                continue;
            }
            o.visible = true;
            let bell = self.nodes[usize::from(o.node)]
                .name
                .starts_with("Resonant_Bell_");
            let active = bell
                && b.active_pillar.is_some_and(|cell| {
                    model.w_axis.truncate().distance_squared(tile(b, cell)) < 0.001
                });
            o.mode = if active {
                18
            } else if bell {
                19
            } else {
                17
            };
        }
    }
}
