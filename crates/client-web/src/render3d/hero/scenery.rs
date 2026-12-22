use super::{Frustum, Heroes, Mat4, MobKind, Rigid, State, Team, Vec3, model, stance};
use crate::world_state::followers;

impl Heroes {
    pub(crate) fn has_props(&self) -> bool {
        self.world_props.is_some()
    }

    pub(super) fn scenery(&mut self, s: &State, t: f32, view: &Frustum) {
        self.props.clear();
        self.foliage.clear();
        if s.dungeon().is_some() {
            return;
        }
        if crate::zone_view::island(s.zone.space) && s.net.online && s.hero.preview.is_none() {
            self.islanders(s, view);
        }
        if !crate::zone_view::mainland(s.zone.space) || s.hero.preview.is_some() {
            return;
        }
        if s.combat.battle.is_none() || !s.combat.tactics.full_tactical() {
            for p in self.plants.iter() {
                if s.outside_arena(p.pos, 6.)
                    && let Some(plant) = p.visible(view, self.wind)
                {
                    self.foliage.push(&plant);
                }
            }
        }
        if self.world_props.is_none() || !s.net.online {
            return;
        }
        for (id, pos, yaw, _) in s.sites() {
            let (pos, yaw) = s.camera.speaking(id).unwrap_or((pos, yaw));
            if !s.outside_arena(pos, 2.) || !view.actor(pos) {
                continue;
            }
            self.props.push(&Rigid {
                tint: [1.; 3],
                gait: if id < 3 {
                    s.guide_motion(id)
                } else {
                    Default::default()
                },
                mesh: u16::from(id),
                model: model(pos, yaw, 0.),
                flash: if id == 3 {
                    0.035 * (1. + (t * 2.1).sin())
                } else {
                    0.
                },
            });
        }
        for (mob, pose) in s.combat.mobs.iter().zip(s.combat.tactics.patrols) {
            if mob.alive && mob.in_combat && s.outside_arena(pose.pos, 2.) && view.actor(pose.pos) {
                let pos = pose.pos + Vec3::Y * (1.45 + 0.065 * (t * 2.6).sin());
                self.props.push(&Rigid {
                    mesh: 4,
                    tint: [1.; 3],
                    gait: Default::default(),
                    model: model(pos, t * 0.85, 0.),
                    flash: 0.,
                });
            }
        }
    }

    fn showcase(&mut self, s: &State, kind: u8) {
        let mut body = Rigid::patrol(kind, s.hero.local.pos, s.hero.local.yaw, 0.);
        let scale = match kind {
            7 => 1.65,
            0 | 5 | 9 => 1.25,
            11 => 0.7,
            _ => 1.,
        };
        body.model *= Mat4::from_scale(Vec3::splat(scale));
        self.enemy(kind, body);
    }

    fn fighters(&mut self, s: &State, b: &proto::BattleSnapshot, view: &Frustum) {
        for (unit, pose) in b
            .units
            .iter()
            .zip(s.combat.tactics.visual)
            .filter(|(u, _)| u.team == Team::Enemy)
        {
            let flash = s.combat.tactics.flash(unit.id);
            let life = s.combat.tactics.life(b, unit.id);
            if let Some(kind) = unit.kind
                && kind != MobKind::HollowEcho
                && !life.gone
                && view.actor(pose.pos)
            {
                let rotation = match kind {
                    MobKind::BellHound
                    | MobKind::BellPup
                    | MobKind::WildBellHound
                    | MobKind::Briarback => Mat4::from_rotation_x(pose.tilt),
                    MobKind::TideSentinel
                    | MobKind::ChalkBeetle
                    | MobKind::CloisterSentinel
                    | MobKind::Latchback => Mat4::from_rotation_z(pose.tilt),
                    _ => Mat4::from_rotation_z(pose.tilt) * Mat4::from_rotation_y(pose.tilt * 1.6),
                };
                self.enemy(
                    kind as u8,
                    Rigid {
                        tint: [1.; 3],
                        gait: Default::default(),
                        mesh: kind as u16,
                        model: model(
                            pose.pos + life.recoil + Vec3::Y * pose.hop,
                            pose.yaw,
                            pose.lunge(),
                        ) * rotation
                            * life.body(kind, self.wind, unit.id),
                        flash,
                    },
                );
            }
        }
    }

    pub(super) fn monsters(&mut self, s: &State, t: f32, view: &Frustum) {
        self.enemies.clear();
        if let Some(kind) = s.hero.preview_monster {
            self.showcase(s, kind);
            return;
        }
        if s.dungeon() == Some(sim_core::BELFRY_DUNGEON)
            || self.monsters.is_none()
            || crate::zone_view::interior(s.zone.space)
            || s.hero.preview.is_some()
        {
            return;
        }
        if let Some(v) = &s.combat.room {
            for &(kind, cell, _) in &v.pack {
                let p = crate::world_state::position(sim_core::spine::point(cell));
                self.enemy(kind, Rigid::patrol(kind, p, 0., t));
            }
            return;
        }
        if let Some(b) = &s.combat.battle {
            self.fighters(s, b, view);
            if s.dungeon().is_some() {
                return;
            }
        }
        self.packs(s, if s.ui.reduced_motion { 0. } else { t }, view);
    }

    fn packs(&mut self, s: &State, t: f32, view: &Frustum) {
        let tactics = &s.combat.tactics;
        for ((mob, lead), pack) in s
            .combat
            .mobs
            .iter()
            .zip(&tactics.patrols)
            .zip(&tactics.followers)
        {
            if !mob.alive || !crate::zone_view::encounter(s.zone.space, mob.id) {
                continue;
            }
            let herd = followers(mob).map(|(slot, kind)| (kind, &pack[slot]));
            for (kind, animal) in std::iter::once((mob.kind, lead)).chain(herd) {
                if kind == MobKind::HollowEcho as u8
                    || !s.outside_arena(animal.pos, 1.8)
                    || !view.actor(animal.pos)
                {
                    continue;
                }
                if t > 0. {
                    self.foliage.extend(stance::morsels(kind, animal, t));
                }
                self.enemy(kind, stance::animal(kind, animal, t));
            }
        }
    }
}

impl Heroes {
    fn islanders(&mut self, s: &State, view: &Frustum) {
        // Elder uses the sculpted cast pack. Refit the three guide silhouettes
        // with individual costume dyes, shoulder widths and heights.
        let outfits = [
            (1, 1.14, 0.96, [1.34, 0.91, 0.42]),
            (2, 0.92, 0.98, [0.58, 1.35, 0.79]),
            (0, 1.23, 1.13, [0.56, 0.89, 0.65]),
            (1, 1.25, 1.04, [1.24, 0.58, 0.44]),
            (2, 0.86, 1.09, [1.39, 0.61, 1.13]),
            (1, 1.02, 1.18, [0.42, 0.94, 1.46]),
            (0, 0.9, 1.05, [0.82, 0.64, 1.54]),
            (2, 1.15, 0.92, [1.42, 0.85, 0.5]),
            (0, 1.09, 0.91, [0.44, 1.12, 1.28]),
        ];
        for ((id, pos, yaw, _), (mesh, width, height, tint)) in s.residents().skip(1).zip(outfits) {
            let (pos, yaw) = s.camera.speaking(8 + id).unwrap_or((pos, yaw));
            if view.actor(pos) && s.outside_arena(pos, 2.) {
                self.props.push(&Rigid {
                    mesh,
                    tint,
                    gait: s.resident_motion(id),
                    model: model(pos, yaw, 0.) * Mat4::from_scale(Vec3::new(width, height, width)),
                    flash: 0.,
                });
            }
        }
    }

    fn enemy(&mut self, kind: u8, mut body: Rigid) {
        // Wire species and texture pack indices are separate namespaces.
        let (mesh, w, h, tint) = match kind {
            0..=2 => (u16::from(kind), 1., 1., [1.; 3]),
            4 => (2, 0.8, 0.88, [0.5, 1.33, 1.74]),
            5 => (2, 1.18, 0.67, [0.83, 1.56, 0.42]),
            6 => (0, 1.2, 0.9, [0.53, 1.44, 0.54]),
            7 => (0, 0.68, 0.69, [1.49, 1.1, 0.6]),
            8 => (0, 1.06, 1.16, [1.32, 0.61, 0.45]),
            9 => (1, 1.16, 0.58, [1.66, 1.36, 0.94]),
            10 => (1, 0.95, 1.2, [1.37, 0.8, 1.44]),
            11 => (5, 1.12, 1.14, [1.45, 0.82, 0.5]),
            _ => return,
        };
        body.tint = tint;
        body.mesh = mesh;
        body.model *= Mat4::from_scale(Vec3::new(w, h, w));
        if mesh == 5 {
            self.props.push(&body);
        } else {
            self.enemies.push(&body);
        }
    }
}
