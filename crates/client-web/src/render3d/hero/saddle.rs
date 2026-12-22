//! Mount motion lives in js/mounts.js. This side only places its matrices.
use super::{DrawKey, Heroes, Instance, MOUNTS, Mat4, Palette, Pose, Rig, State, Vec3};
use crate::glb::rig::{PALETTE, RIDER_JOINTS};
use wasm_bindgen::prelude::*;

const SEAT: usize = PALETTE * 16;
const JOINTS: usize = SEAT + 16;
pub(super) const WORDS: usize = JOINTS + RIDER_JOINTS * 4;

#[wasm_bindgen]
extern "C" {
    // Returns the mount to draw, or zero to stay on foot. It never throws.
    #[wasm_bindgen(js_namespace = window, js_name = mountPose)]
    fn mount_pose(hero: f64, mount: u8, t: f32, speed: f32, emote: f64, out: &mut [f32]) -> u8;
}

pub(super) struct Saddle {
    pub class: u8,
    pub seat: Mat4,
    pub pose: Palette,
    pub joints: [[f32; 4]; RIDER_JOINTS],
}

impl Saddle {
    // The local hero also asks on foot, so the Stables can preview a mount.
    #[expect(
        clippy::cast_precision_loss,
        reason = "Hero IDs and ticks stay below 2^53"
    )]
    pub fn sample(state: &State, hero: &Pose, t: f32) -> Option<Self> {
        let mount = hero.ride.active().map_or(0, |m| m as u8);
        let local = hero.id == state.hero.local.id;
        if !(local || mount != 0)
            || hero.aboard
            || (local && state.hero.preview.is_some())
            || state.combat.battle.is_some()
            || state.combat.room.is_some()
        {
            return None;
        }
        let emote = state.peers.emotes.iter().find(|e| e.char_id == hero.id);
        let emote = emote.map_or(-1., |e| e.started_tick as f64);
        let mut words = [0.; WORDS];
        let shown = mount_pose(hero.id.0 as f64, mount, t, hero.speed, emote, &mut words);
        Self::unpack(shown, &words)
    }

    pub fn unpack(shown: u8, words: &[f32; WORDS]) -> Option<Self> {
        if !matches!(shown, 1..=3) {
            return None;
        }
        let mut pose = Palette {
            bones: [[0.; 16]; PALETTE],
            sockets: [Mat4::IDENTITY; 4],
        };
        pose.bones
            .as_flattened_mut()
            .copy_from_slice(&words[..SEAT]);
        let mut joints = [[0.; 4]; RIDER_JOINTS];
        joints.as_flattened_mut().copy_from_slice(&words[JOINTS..]);
        Some(Self {
            class: u8::try_from(MOUNTS).ok()? + shown - 1,
            seat: Mat4::from_cols_slice(&words[SEAT..JOINTS]),
            pose,
            joints,
        })
    }
}

impl Heroes {
    /// Queue the animal under its rider and return the seat.
    pub(super) fn mount(&mut self, s: Saddle, root: Vec3, model: Mat4, shadow: bool) -> Mat4 {
        self.keys.push(DrawKey {
            root,
            class: s.class,
            aboard: false,
            seated: false,
            shadow,
            gear: [0; 4],
        });
        self.instances.push(Instance {
            flash: 0.,
            model,
            // The atlas already carries the authored coat, saddle and tack.
            dyes: [[1.; 3]; 4],
            pose: s.pose,
        });
        s.seat
    }
}

pub(super) fn attitude(rig: &Rig, state: &State, hero: &Pose, cast: f32, t: f32) -> Palette {
    if cast > 0. {
        return rig.cast(t, cast);
    }
    if state.hero.preview.is_some() && !state.in_studio() {
        return rig.sample(t, 0., 0., None);
    }
    // Offset idle breathing without changing walk phases or gesture timing.
    let offset = if hero.id == state.hero.local.id {
        0.
    } else {
        f32::from(hero.id.0.to_le_bytes()[0]) * 0.37
    };
    rig.travelling(
        t + offset,
        hero.phase,
        hero.stride,
        hero.wave.map(|(_, age)| age),
        hero.turn,
    )
}
