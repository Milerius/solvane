//! Forward scheduled cues to the tab's single Opus mixer. No audio graph lives in WASM.
use crate::{
    camera::millimeters,
    world_state::{Cue, State, StateMut, position},
};
use kernel::SurfaceKind;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = window, js_name = worldSound)]
    fn sound(event: &str, detail: &str);
    #[wasm_bindgen(js_namespace = window, js_name = worldListener)]
    fn listener(x: f32, z: f32, yaw: f32);
    #[wasm_bindgen(js_namespace = window, js_name = monsterSound)]
    fn monster_sound(kind: u8, action: u8);
}

// Water itself is blocked. Let the last half-step along a wet bank splash,
// keeping bridges dry even when the channel passes directly underneath.
pub fn surface(s: &State) -> SurfaceKind {
    use SurfaceKind::{Bridge, Grass, Stone, Water, Wood};
    let p = s.hero.local.pos;
    let (x, z) = (millimeters(p.x), millimeters(p.z));
    let sample = |dx, dz| sim_core::FreeWorldMap::surface_at_mm(s.zone.space, x + dx, z + dz);
    let floor = if s.combat.battle.is_some() {
        sample(0, 0)
    } else {
        s.zone.surface
    };
    if floor == Bridge {
        return if crate::zone_view::timber_bridge(s.zone.space, z) {
            Wood
        } else {
            Stone
        };
    }
    let dock = position(sim_core::SKIFF_SOLMERE_DOCK);
    if crate::zone_view::mainland(s.zone.space)
        && (p.x - dock.x).abs() < 1.25
        && (p.z - dock.z).abs() < 2.
    {
        return Wood;
    }
    if matches!(floor, Grass | Stone)
        && [(360, 0), (-360, 0), (0, 360), (0, -360)]
            .into_iter()
            .any(|(dx, dz)| sample(dx, dz) == Water)
    {
        return Water;
    }
    floor
}

pub fn present(state: &mut StateMut) {
    let sounds = std::mem::take(&mut state.ui.sounds);
    let cue = state.ui.cue.take();
    if !state.net.online {
        return;
    }
    let pos = state.hero.local.pos;
    listener(pos.x, pos.z, state.camera.yaw);
    if let Some(cue) = cue {
        sound(
            "AudioCue",
            match cue {
                Cue::Deny => "ui_wood_deny",
                Cue::Door | Cue::Emote => "ui_parchment",
                Cue::Bell | Cue::Harvest | Cue::Waystone => "ui_bell_confirm",
            },
        );
    }
    if let Some(floor) = sounds.step {
        sound(
            "Footstep",
            match floor {
                SurfaceKind::Water => "water",
                SurfaceKind::Grass => "grass",
                SurfaceKind::Wood | SurfaceKind::Bridge => "wood",
                SurfaceKind::Blocked | SurfaceKind::Stone => "stone",
            },
        );
    }
    for (kind, action) in state.combat.tactics.voices.drain(..) {
        monster_sound(kind, action);
    }
    if sounds.cast {
        sound("SpellCast", "");
    }
    if sounds.impact {
        sound("SpellImpact", "");
    }
}
