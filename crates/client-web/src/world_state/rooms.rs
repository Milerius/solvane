//! Private visits are stepped by the room actor. Never predict on exterior terrain.
use super::{FreePlayer, Intent, State, StateMut, Vec3, focus, position};
use kernel::CellCoord as Cell;
use sim_core::{RoomView, spine};

pub fn seat(room: &RoomView, id: kernel::CharId) -> Option<(Cell, u32, u32)> {
    room.players
        .iter()
        .find(|p| p.0 == id)
        .map(|p| (p.1, p.2, p.3))
}

impl State<'_> {
    pub fn room_action(&self) -> Option<Intent> {
        let v = self.combat.room.as_ref()?;
        let (p, ..) = seat(v, self.hero.local.id)?;
        let near = |q| spine::near(p, q);
        let (run, revision) = (v.run, v.revision);
        if v.chest.is_some_and(near) && v.flags & 32 == 0 {
            Some(Intent::OpenBossChest { run, revision })
        } else if v.crossed == 0
            && v.flags & 0b1100 == 0
            && v.pack
                .iter()
                .any(|m| spine::room(m.1) == (v.flags & 3) && near(m.1))
        {
            Some(Intent::EngagePack { run, revision })
        } else {
            None
        }
    }

    /// One scene for all three walking spaces, placement, playback and outcome.
    pub fn dungeon(&self) -> Option<u8> {
        use sim_core::{BELFRY_DUNGEON, CRYPT_REHEARSAL, SILENT_CRYPT};
        if let Some(v) = &self.combat.room {
            return Some(if v.belfry() {
                BELFRY_DUNGEON
            } else {
                SILENT_CRYPT
            });
        }
        match self.combat.battle.as_ref()?.mob_id {
            BELFRY_DUNGEON => Some(BELFRY_DUNGEON),
            SILENT_CRYPT | CRYPT_REHEARSAL => Some(SILENT_CRYPT),
            _ => None,
        }
    }
}

impl StateMut<'_> {
    pub(super) fn room_motion(&mut self, input: &Intent) -> bool {
        self.motion.steer = match *input {
            Intent::Steer { dir_x, dir_z } => (dir_x, dir_z),
            Intent::MoveTo { .. } => (0, 0),
            _ => return false,
        };
        true
    }

    pub(super) fn boss_loot(
        &mut self,
        first: bool,
        items: Vec<(String, u32)>,
        xp: u32,
        sunmarks: u64,
    ) {
        use std::fmt::Write;
        let data = &mut self.combat.loot;
        *data = format!("{} {xp} {sunmarks}", u8::from(first));
        for (id, qty) in items {
            let _ = write!(data, "\n{id} {qty}");
        }
        self.combat.tactics.resolve();
    }

    pub(super) fn visit(&mut self, player: &mut FreePlayer, room: Option<RoomView>) {
        let changed = self.combat.room.as_ref().map(|r| r.run) != room.as_ref().map(|r| r.run);
        let returning =
            self.combat.battle.is_some() && room.as_ref().is_some_and(|v| v.flags & 4 != 0);
        if changed || self.combat.battle.is_some() {
            self.update_battle(player, None);
            self.motion.steer = (0, 0);
            self.motion.goal = None;
            self.motion.path.clear();
            self.motion.hover = None;
            self.zone.poi = None;
            self.net.last_motion = 0;
            player.steer(0, 0);
            player.waypoints.clear();
            self.combat.audience = None;
            self.combat.watching = None;
        }
        let combat = &mut *self.combat;
        if let Some(v) = &room {
            // Rejoining a saved visit restores the already open leaves.
            if changed && !returning {
                combat.seal = 1.;
            } else if v.unlocked > combat.room.as_ref().map_or(0, |old| old.unlocked) {
                combat.seal = 0.;
            }
            // A landing changes interest, never the pose, steering or camera.
            self.zone.space = v.space;
            if changed && let Some((cell, ..)) = seat(v, self.hero.local.id) {
                self.hero.local.pos = position(spine::point(cell));
                self.hero.local.rest();
                if !returning {
                    self.camera.target = focus(self.hero.local.pos);
                }
                self.inbox.clear();
            }
        }
        combat.room = room;
        combat.tactics.resolve();
    }

    pub(super) fn walk_room(&mut self, dt: f32) -> bool {
        self.combat.seal = if self.ui.reduced_motion {
            1.
        } else {
            (self.combat.seal + dt / 1.1).min(1.)
        };
        let preview = self.hero.preview.is_some();
        let Some(v) = self.combat.room.as_ref() else {
            return false;
        };
        let hero = &mut self.hero.local;
        let Some((cell, ..)) = seat(v, hero.id) else {
            return false;
        };
        let delta = position(spine::point(cell)) - hero.pos;
        // One horizontal metre per two server ticks, regardless of tread
        // height. Catch up after a late packet without jumping to the next cell.
        let stride = delta.with_y(0.).length().clamp(0.001, 1.);
        let fraction = (5. * dt / stride).min(1.);
        let step = (delta * fraction).clamp_length_max(7. * dt);
        hero.pos += step;
        let yaw = if delta.length_squared() > 0.0001 {
            delta.x.atan2(delta.z)
        } else {
            hero.yaw
        };
        self.zone.surface = kernel::SurfaceKind::Stone;
        self.camera.follow(
            if preview {
                hero.pos + Vec3::Y * crate::camera::FIT_HEIGHT
            } else {
                focus(hero.pos)
            },
            dt,
        );
        hero.animate(
            dt,
            step.length(),
            crate::camera::millimeters(yaw)
                .try_into()
                .unwrap_or_default(),
            true,
        )
    }
}
