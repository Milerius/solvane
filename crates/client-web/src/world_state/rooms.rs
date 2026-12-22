//! Private visits are stepped by the room actor. Never predict on exterior terrain.
use super::{FreePlayer, Intent, Life, State, StateMut, Vec3, focus, position};
use bevy_math::Mat4;
use sim_core::{MobKind, RoomView};

/// Hover code of the chamber pack. Patrols count up from zero.
pub const ROOM_PACK: u8 = 254;
/// Sleepers stir as the hero comes this close.
const WAKE_M: f32 = 4.5;
// Free stands around the pack, flanks first and the doorway side last.
const STANDS: [(i8, i8); 12] = [
    (-2, -1),
    (2, -1),
    (-2, 1),
    (2, 1),
    (0, -2),
    (-3, 0),
    (3, 0),
    (-1, 2),
    (1, 2),
    (0, 2),
    (-2, 0),
    (2, 0),
];

/// One body on the chamber floor. The first ones are the pack that fights.
/// The rest are its retinue, a picture only that no rule of the room knows.
pub struct Staged {
    pub kind: MobKind,
    pub pos: Vec3,
    pub yaw: f32,
    /// Zero awake, one asleep.
    pub nap: f32,
    /// Breath and posture in the frame of the body.
    pub body: Mat4,
}

pub fn seat(room: &RoomView, id: kernel::CharId) -> Option<(u8, u32, u32)> {
    room.players
        .iter()
        .find(|p| p.0 == id)
        .map(|p| (p.1, p.2, p.3))
}

impl State<'_> {
    /// Four, five, then six bodies. Every second one sleeps until the hero is
    /// near. The others breathe, glance about and then face the visitor.
    pub fn staged(&self, t: f32) -> Vec<Staged> {
        let mut bodies = vec![];
        let Some(v) = &self.combat.room else {
            return bodies;
        };
        let (Some(first), Some(last)) = (v.pack.first(), v.pack.last()) else {
            return bodies;
        };
        let middle = u8::midpoint(first.1, last.1);
        let mut retinue: &[u8] = if self.walking_tower() {
            &[7, 4, 10, 7, 4]
        } else {
            &[9, 4, 9, 4, 7]
        };
        let mut cast: Vec<_> = v.pack.iter().map(|p| (p.0, p.1)).collect();
        for (dx, dz) in STANDS {
            // A step off the grid wraps far past the last row and column.
            let x = (middle % 13).wrapping_add_signed(dx);
            let z = (middle / 13).wrapping_add_signed(dz);
            let row = v.floor.get(usize::from(z)).copied().unwrap_or(0);
            if x < 13
                && row & (1 << x) != 0
                && let [kind, rest @ ..] = retinue
            {
                cast.push((*kind, z * 13 + x));
                retinue = rest;
            }
        }
        cast.truncate(3 + usize::from(v.flags & 3));
        let clock = if self.ui.reduced_motion { 0. } else { t };
        for (id, (kind, cell)) in (0_u8..).zip(cast) {
            let Some(&kind) = MobKind::ALL.get(usize::from(kind)) else {
                continue;
            };
            let pos = position(v.point(cell));
            let gap = self.hero.local.pos - pos;
            let far = ((gap.length() - WAKE_M) / 0.8).clamp(0., 1.);
            let nap = if id % 2 == 1 { far } else { 0. };
            let glance = 0.4 * (clock * 0.5 + f32::from(id) * 1.7).sin() * (1. - nap);
            let look = gap.normalize_or_zero() * (1. - far);
            bodies.push(Staged {
                kind,
                pos,
                // The base heading outweighs the look, so it never flips.
                yaw: (look.x + glance).atan2(1.1 + look.z),
                nap,
                body: Mat4::from_rotation_x(0.14 * nap)
                    * Mat4::from_scale(Vec3::new(1. + 0.06 * nap, 1. - 0.2 * nap, 1.))
                    * Life::default().body(kind, clock, id),
            });
        }
        bodies
    }

    pub fn room_action(&self) -> Option<Intent> {
        let v = self.combat.room.as_ref()?;
        let (p, ..) = seat(v, self.hero.local.id)?;
        let near = |q: u8| (p % 13).abs_diff(q % 13) <= 1 && (p / 13).abs_diff(q / 13) <= 1;
        let (run, revision) = (v.run, v.revision);
        if v.chest.is_some_and(near) && v.flags & 32 == 0 {
            Some(Intent::OpenBossChest { run, revision })
        } else if v.crossed == 0 && v.pack.iter().any(|m| near(m.1)) {
            Some(Intent::EngagePack { run, revision })
        } else {
            None
        }
    }

    pub fn walking_tower(&self) -> bool {
        self.combat
            .room
            .as_ref()
            .is_some_and(|r| crate::zone_view::tower(r.space))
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
        let changed = self.combat.room.as_ref().map(|r| (r.run, r.space))
            != room.as_ref().map(|r| (r.run, r.space));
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
            if v.flags & 4 != 0 && combat.room.as_ref().is_none_or(|old| old.flags & 4 == 0) {
                combat.seal = 0.;
            }
            if changed && let Some((cell, ..)) = seat(v, self.hero.local.id) {
                self.hero.local.pos = position(v.point(cell));
                self.hero.local.rest();
                self.camera.target = focus(self.hero.local.pos);
                self.zone.space = v.space;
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
            (self.combat.seal + dt * 1.35).min(1.)
        };
        let preview = self.hero.preview.is_some();
        let Some(v) = self.combat.room.as_ref() else {
            return false;
        };
        let hero = &mut self.hero.local;
        let Some((cell, ..)) = seat(v, hero.id) else {
            return false;
        };
        let delta = position(v.point(cell)) - hero.pos;
        let step = delta.clamp_length_max(5.5 * dt);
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
