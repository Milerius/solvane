//! One predicted simulation and a presentation pose per visible character.
mod actors;
mod animation;
mod ecology;
mod gait;
pub(crate) use gait::step_length;
mod island;
mod resources;
mod rooms;
pub use rooms::{ROOM_PACK, quarry, seat};
mod schedule;
mod sync;
mod tactics;
mod travel;
mod wildlife;

use crate::camera::{Camera, meters};
pub use crate::zone_view::arena_space;
use bevy_ecs::prelude::{ResMut, Resource, World};
use bevy_math::Vec3;
pub use ecology::{PatrolPose, followers};
use i18n::Locale;
use kernel::{CharId, ClassId, RegionId, SpaceId, SurfaceKind, WorldPos};
use proto::{WorldClientIntent as Intent, WorldPeerState as Peer, WorldServerEnvelope as Reply};
pub use resources::*;
use sim_core::{self as sim, FreePlayer, FreeWorldMap as Map};
use std::f32::consts::{PI, TAU};
pub use tactics::{Impact, Life, RELEASE, Tactics, arena_center, bell_pad, tile};
pub use travel::{Cue, Poi, Skiff};

pub fn position(p: WorldPos) -> Vec3 {
    Vec3::new(meters(p.x_mm), meters(p.y_mm), meters(p.z_mm))
}

pub fn ground(space: SpaceId, (x, z): (i32, i32)) -> Vec3 {
    Vec3::new(
        meters(x),
        meters(Map::sample_height_mm(space, x, z)),
        meters(z),
    )
}

fn radians(yaw: i16) -> f32 {
    f32::from(yaw) * 0.001
}

#[derive(Clone)]
pub struct Pose {
    pub id: CharId,
    pub appearance: [u8; 12],
    pub equipment: [u8; 4],
    pub name: String,
    pub class: ClassId,
    pub pos: Vec3,
    pub yaw: f32,
    pub phase: f32,
    pub stride: f32,
    pub speed: f32,
    pub turn: f32,
    pub wave: Option<(u64, f32)>,
    pub aboard: bool,
    pub ride: kernel::mount::Ride,
    /// Worn over the head. The local hero draws their own from the sheet.
    pub regalia: kernel::regalia::Regalia,
}

impl Pose {
    fn new(p: &Peer) -> Self {
        Self {
            appearance: p.appearance,
            equipment: p.equipment,
            name: p.name.clone(),
            pos: position(p.pos),
            yaw: radians(p.yaw_mrad),
            aboard: p.aboard_skiff,
            ride: p.ride,
            regalia: p.regalia,
            ..Self::idle(p.char_id, p.class)
        }
    }

    fn idle(id: CharId, class: ClassId) -> Self {
        Self {
            id,
            class,
            appearance: [0; 12],
            equipment: [0; 4],
            name: String::new(),
            pos: Vec3::ZERO,
            yaw: 0.,
            phase: 0.,
            stride: 0.,
            speed: 0.,
            turn: 0.,
            wave: None,
            aboard: false,
            ride: kernel::mount::Ride::default(),
            regalia: kernel::regalia::Regalia::default(),
        }
    }

    // Start once per server receipt, even when the bubble spans many snapshots.
    fn gesture(&mut self, emotes: &[sim::ActiveEmote], tick: u64) {
        self.wave = gesture(self.id, self.wave, emotes, tick);
    }
}

fn gesture(
    id: CharId,
    prior: Option<(u64, f32)>,
    emotes: &[sim::ActiveEmote],
    tick: u64,
) -> Option<(u64, f32)> {
    let wave = emotes
        .iter()
        .find(|e| e.char_id == id && e.emote == sim::EmoteKind::Wave);
    wave.map(|e| {
        if let Some(current) = prior
            && current.0 == e.started_tick
        {
            return current;
        }
        // The first snapshot is emitted one 100 ms tick after the intent.
        let elapsed = tick.saturating_sub(e.started_tick).saturating_sub(1);
        (
            e.started_tick,
            f32::from(u16::try_from(elapsed).unwrap_or(u16::MAX)) * 0.1,
        )
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Studio {
    Off,
    Empty,
    Idle,
    Stride,
    Wave,
}
/// Bridge Keeper, Tide Cantor and Root Warden at the story interaction stands.
pub(crate) const STORY_CAST: [(i32, i32); 3] = {
    use sim::continent_map::story::{ABBEY, GROVE, KEEPER};
    [KEEPER, ABBEY, GROVE]
};

fn focus(pos: Vec3) -> Vec3 {
    pos + Vec3::Y * 1.05
}
impl State<'_> {
    pub fn belfry(&self) -> Option<&proto::BattleSnapshot> {
        self.combat
            .battle
            .as_ref()
            .filter(|b| b.mob_id == sim_core::BELFRY_DUNGEON)
    }

    pub fn residents(&self) -> impl Iterator<Item = (u8, Vec3, f32, bool)> {
        (0..)
            .zip(&self.peers.residents)
            .map(|(id, g)| (id, g.pos, g.yaw + 0.3 * g.look, g.walking))
    }

    pub fn resident_motion(&self, id: u8) -> (f32, f32, f32) {
        let g = self.peers.residents[usize::from(id)];
        (g.phase, g.weight, 0.7 * g.look)
    }

    pub fn guide_motion(&self, id: u8) -> (f32, f32, f32) {
        let g = self.peers.guides[usize::from(id)];
        (g.phase, g.weight, 0.7 * g.look)
    }

    pub fn in_studio(&self) -> bool {
        self.hero.studio != Studio::Off
    }

    pub fn equip(&self, hero: &Pose) -> [u8; 4] {
        if hero.id == self.hero.local.id
            && let Some(preview) = self.hero.preview_equipment.or(self.hero.wardrobe)
        {
            return preview;
        }
        hero.equipment
    }

    pub fn look(&self, hero: &Pose) -> [u8; 12] {
        if hero.id == self.hero.local.id
            && let Some(preview) = self.hero.preview
        {
            return preview;
        }
        hero.appearance
    }

    pub fn outside_arena(&self, pos: Vec3, margin: f32) -> bool {
        self.combat.battle.as_ref().is_none_or(|b| {
            let d = pos - position(b.origin) - Vec3::new(6., 0., 6.);
            d.x.abs().max(d.z.abs()) > 6.5 + margin
        })
    }

    pub fn heroes(&self) -> impl Iterator<Item = &Pose> {
        // Hide overlapping arrivals during fitting, while still reconciling every peer.
        let others = if self.hero.preview.is_some()
            || (self.combat.room.is_none() && self.dungeon().is_some())
        {
            &[][..]
        } else {
            self.peers.remotes.as_slice()
        };
        let studio_hide_hero = self.hero.studio == Studio::Empty;
        (!studio_hide_hero && self.hero.preview_monster.is_none())
            .then_some(&self.hero.local)
            .into_iter()
            .chain(&self.peers.partners)
            .chain(others.iter().filter(|p| {
                self.combat
                    .room
                    .as_ref()
                    .is_none_or(|r| seat(r, p.id).is_some())
                    && self.peers.partners.iter().all(|h| h.id != p.id)
                    && self.outside_arena(p.pos, 1.8)
            }))
    }

    pub fn visible_heroes(&self, view: &crate::camera::Frustum) -> impl Iterator<Item = &Pose> {
        self.heroes().filter(move |h| {
            h.id == self.hero.local.id
                || if h.ride.mounted {
                    // Wide enough for spread wings and a rider's crown.
                    view.sphere(h.pos + Vec3::Y * 1.3, 2.4)
                } else {
                    view.actor(h.pos)
                }
        })
    }

    pub fn ally_slot(&self, id: CharId) -> u8 {
        self.combat
            .battle
            .as_ref()
            .and_then(|b| {
                b.units.iter().find(|u| {
                    u.team == kernel::Team::Ally && u.owner.unwrap_or(kernel::CharId(0)) == id
                })
            })
            .map_or(0, |u| u.id)
    }
}
impl StateMut<'_> {
    pub fn set_studio(
        &mut self,
        active: bool,
        appearance: &[u8],
        equipment: &[u8],
        offset_x: f32,
        pose: u8,
        aspect: f32,
    ) -> Result<(), &'static str> {
        if active && !offset_x.is_finite() {
            return Err("invalid_appearance");
        }
        let studio = if !active {
            Studio::Off
        } else if appearance.is_empty() {
            Studio::Empty
        } else {
            match pose {
                0 => Studio::Idle,
                1 => Studio::Stride,
                2 => Studio::Wave,
                _ => return Err("invalid_appearance"),
            }
        };
        if matches!(studio, Studio::Off | Studio::Empty) {
            self.hero.preview = None;
            self.hero.preview_equipment = None;
            self.hero.local.rest();
        } else {
            let look = crate::validated(appearance)?;
            let gear = crate::render3d::visual_equipment(equipment)?;
            self.hero.preview = Some(look);
            self.hero.preview_equipment = Some(gear);
        }
        if active {
            self.hero.local.pos = position(sim::SPAWN_POS);
            self.camera
                .studio_fit(offset_x, aspect, studio == Studio::Empty);
        } else if self.view().in_studio() {
            self.camera.resume_backdrop();
        }
        self.hero.studio = studio;
        if studio == Studio::Wave {
            self.hero.local.wave.get_or_insert((0, 0.));
        } else {
            self.hero.local.wave = None;
        }
        Ok(())
    }

    pub fn backdrop_frame(&mut self, elapsed: f32) {
        if !self.view().in_studio() {
            self.camera.backdrop_orbit(elapsed);
            return;
        }
        let dt = elapsed.clamp(0., 0.1);
        self.camera
            .studio_follow(self.hero.local.pos, dt, self.hero.studio == Studio::Empty);
        if self.hero.studio != Studio::Empty {
            let stride = self.hero.studio == Studio::Stride;
            self.hero
                .local
                .animate(dt, if stride { dt * 2.6 } else { 0. }, 0, false);
            if let Some((_, age)) = &mut self.hero.local.wave {
                *age = (*age + dt) % crate::glb::rig::WAVE_SECONDS;
            }
        }
    }
}
#[cfg(test)]
pub(crate) mod tests;
