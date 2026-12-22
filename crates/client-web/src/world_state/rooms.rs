//! Private visits are stepped by the room actor. Never predict on exterior terrain.
use super::{FreePlayer, Intent, Life, State, StateMut, Vec3, focus, position};
use bevy_math::Mat4;
use kernel::CellCoord as Cell;
use sim_core::{MobKind, RoomView, spine};

/// Hover code of the chamber pack. Patrols count up from zero.
pub const ROOM_PACK: u8 = 254;
/// Sleepers stir as the hero comes this close.
const WAKE_M: f32 = 4.5;
// Free stands around the pack, flanks first and the doorway side last.
const STANDS: [(i16, i16); 12] = [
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
    /// One-based chamber. The next one shows through its grille.
    pub stage: u8,
    /// Part of the pack, so it stands on a team ring.
    pub fights: bool,
    pub pos: Vec3,
    pub yaw: f32,
    /// Zero awake, one asleep.
    pub nap: f32,
    /// Breath and posture in the frame of the body.
    pub body: Mat4,
}

/// The pack of the chamber the hero is in. The view also carries the next one.
pub fn quarry(v: &RoomView) -> impl Iterator<Item = &(u8, Cell, u32)> {
    v.pack.iter().filter(|p| spine::room(p.1) == v.flags & 3)
}

pub fn seat(room: &RoomView, id: kernel::CharId) -> Option<(Cell, u32, u32)> {
    room.players
        .iter()
        .find(|p| p.0 == id)
        .map(|p| (p.1, p.2, p.3))
}

/// Species, cell and whether the body fights. Stands use the authored floor of
/// the chamber, because the pick window of the view moves with the hero.
fn cast(v: &RoomView, stage: u8) -> Vec<(u8, Cell, bool)> {
    let mut cast: Vec<_> = v
        .pack
        .iter()
        .filter(|p| spine::room(p.1) == stage)
        .map(|p| (p.0, p.1, true))
        .collect();
    let (Some(first), Some(last)) = (cast.first(), cast.last()) else {
        return cast;
    };
    let x = i16::midpoint(first.1.x, last.1.x);
    let z = i16::midpoint(first.1.y, last.1.y);
    let retinue: [u8; 5] = if v.belfry() {
        [7, 4, 10, 7, 4]
    } else {
        [9, 4, 9, 4, 7]
    };
    let stands = STANDS
        .iter()
        .map(|&(dx, dz)| Cell::new(x + dx, z + dz))
        .filter(|&p| {
            p != spine::EXIT && spine::room(p) == stage && spine::walkable(p, v.belfry(), 3)
        });
    cast.extend(retinue.into_iter().zip(stands).map(|(k, p)| (k, p, false)));
    cast.truncate(3 + usize::from(stage));
    cast
}

impl State<'_> {
    /// Four, five, then six bodies in this chamber and in the next one behind its
    /// grille. Every second one sleeps until the hero is near. The others
    /// breathe, glance about and then face the visitor.
    pub fn staged(&self, t: f32) -> Vec<Staged> {
        let mut bodies = vec![];
        let Some(v) = &self.combat.room else {
            return bodies;
        };
        let clock = if self.ui.reduced_motion { 0. } else { t };
        for stage in v.flags & 3..=(v.flags & 3) + 1 {
            for (id, (kind, cell, fights)) in (0_u8..).zip(cast(v, stage)) {
                let Some(&kind) = MobKind::ALL.get(usize::from(kind)) else {
                    continue;
                };
                let pos = position(spine::point(cell));
                let gap = self.hero.local.pos - pos;
                let far = ((gap.length() - WAKE_M) / 0.8).clamp(0., 1.);
                let nap = if id % 2 == 1 { far } else { 0. };
                let glance = 0.4 * (clock * 0.5 + f32::from(id) * 1.7).sin() * (1. - nap);
                let look = gap.normalize_or_zero() * (1. - far);
                bodies.push(Staged {
                    kind,
                    stage,
                    fights,
                    pos,
                    // The base heading outweighs the look, so it never flips.
                    yaw: (look.x + glance).atan2(1.1 + look.z),
                    nap,
                    body: Mat4::from_rotation_x(0.14 * nap)
                        * Mat4::from_scale(Vec3::new(1. + 0.06 * nap, 1. - 0.2 * nap, 1.))
                        * Life::default().body(kind, clock, id),
                });
            }
        }
        bodies
    }

    pub fn room_action(&self) -> Option<Intent> {
        let v = self.combat.room.as_ref()?;
        let (p, ..) = seat(v, self.hero.local.id)?;
        let near = |q| spine::near(p, q);
        let (run, revision) = (v.run, v.revision);
        if v.chest.is_some_and(near) && v.flags & 32 == 0 {
            Some(Intent::OpenBossChest { run, revision })
        } else if v.crossed == 0 && v.flags & 0b1100 == 0 && quarry(v).any(|m| near(m.1)) {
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
