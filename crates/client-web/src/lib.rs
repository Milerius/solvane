//! Live continent client. JavaScript supplies the binary assets and animation timestamps.
mod audio;
mod camera;
#[cfg(test)]
mod combat;
mod dungeon;
mod glb;
mod hud;
mod input;
mod locales;
mod render3d;
mod world_state;

use hud::Hud;
use proto::{
    WORLD_PROTOCOL_VERSION, WorldClientEnvelope, WorldClientIntent as Intent,
    WorldServerEnvelope as Reply, decode_world_server, encode_world_client,
};
use render3d::Renderer;
use sim_core::SpellEffect;
use std::{
    cell::{Ref, RefCell, RefMut},
    rc::Rc,
};
use wasm_bindgen::prelude::*;
use web_sys::{BinaryType, Event, MessageEvent, WebSocket, Window};
use world_state::ClientWorld;

type JsResult<T = ()> = Result<T, JsValue>;
type EventHandler = dyn Fn(&mut App, Event) -> JsResult;

// Short, literal asset and HUD markers share one byte search. A match of a
// UTF-8 string always starts and ends on character boundaries.
fn marker(text: &str, token: &str) -> Option<usize> {
    text.as_bytes()
        .windows(token.len())
        .position(|w| w == token.as_bytes())
}

#[wasm_bindgen]
extern "C" {
    // The bearer stays with the HTTP adapter in api.js.
    #[wasm_bindgen(catch, js_namespace = window, js_name = connectWorld)]
    fn connect_world() -> Result<WebSocket, JsValue>;
    #[wasm_bindgen(js_namespace = window, js_name = openWorldSite)]
    fn open_world_site(id: u8);
}

fn validated(bytes: &[u8]) -> Result<[u8; 12], &'static str> {
    let look = bytes.try_into().map_err(|_| "invalid_appearance")?;
    sim_core::validate_player_appearance(look, None)?;
    Ok(look)
}

fn validated_equipment(bytes: &[u8]) -> Result<[u8; 4], &'static str> {
    let gear = bytes.try_into().map_err(|_| "invalid_appearance")?;
    kernel::EquipmentLoadout::from_bytes(gear).ok_or("invalid_appearance")?;
    Ok(gear)
}

/// Localize the frontend before the renderer or a world session exists.
#[wasm_bindgen]
pub fn translate(language: &str, key: &str) -> String {
    crate::locales::translate(i18n::Locale::from_code(language), key).into()
}

/// Use the same Order presets as guest creation and legacy account migration.
#[wasm_bindgen]
pub fn starter_equipment(class: u8) -> Vec<u8> {
    kernel::dye_catalog::default_equipment(kernel::ClassId(class))
        .to_bytes()
        .to_vec()
}

fn effect_code(effect: SpellEffect) -> u8 {
    match effect {
        SpellEffect::Damage => 0,
        SpellEffect::SelfShield => 1,
        SpellEffect::SelfHeal => 2,
        SpellEffect::Teleport => 3,
        SpellEffect::Push(_) => 4,
        SpellEffect::CrossAoe => 5,
    }
}

/// Native legacy catalog projection. The web studio and deck read /api/spells.
#[cfg(not(target_arch = "wasm32"))]
pub fn class_spell_previews(class: u8) -> Vec<u8> {
    let Some(kit) = sim_core::class_spells(kernel::ClassId(class)) else {
        return vec![];
    };
    let mut bytes = Vec::with_capacity(32);
    for (slot, sp) in (0_u8..).zip(kit) {
        let power = match sp.effect {
            SpellEffect::SelfShield => sp.shield,
            SpellEffect::SelfHeal => sp.heal,
            _ => sp.damage,
        };
        bytes.extend([
            slot,
            sp.ap_cost,
            sp.lp_cost,
            sp.min_range,
            sp.max_range,
            sp.element as u8,
            effect_code(sp.effect),
            u8::try_from(power).unwrap_or(u8::MAX),
        ]);
    }
    bytes
}

/// Legacy catalog key for native localization checks.
#[cfg(not(target_arch = "wasm32"))]
pub fn class_spell_name_key(class: u8, slot: u8) -> String {
    sim_core::class_spells(kernel::ClassId(class))
        .and_then(|kit| kit.get(usize::from(slot)))
        .map_or_else(String::new, |sp| sp.key.into())
}

/// Four packed sRGB palettes in catalog order, also used for the drawer.
#[wasm_bindgen]
pub fn swatches() -> Vec<u8> {
    use kernel::dye_catalog::{ACCENT_SWATCHES, HAIR_SWATCHES, PRIMARY_SWATCHES, SKIN_SWATCHES};
    let mut bytes = Vec::with_capacity(672);
    for table in [
        &SKIN_SWATCHES[..],
        &HAIR_SWATCHES,
        &PRIMARY_SWATCHES,
        &ACCENT_SWATCHES,
    ] {
        bytes.extend_from_slice(table.as_flattened());
    }
    bytes
}

#[derive(Default)]
struct Downlink {
    bytes: u32,
    elapsed: f64,
}

impl Downlink {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "A nonnegative byte count divided by at least one second fits u32"
    )]
    fn advance(&mut self, seconds: f64) -> Option<u32> {
        self.elapsed += seconds;
        if self.elapsed < 1. {
            return None;
        }
        let bps = (f64::from(self.bytes) / self.elapsed).round() as u32;
        *self = Self::default();
        Some(bps)
    }
}

struct App {
    window: Window,
    hud: Hud,
    world: ClientWorld,
    renderer: Renderer,
    socket: Option<WebSocket>,
    backdrop: bool,
    seq: u64,
    input: input::Input,
    last: f64,
    next_hud: f64,
    next_ping: f64,
    next_map: f64,
    downlink: Downlink,
}

/// A single browser tab and its connection to the authoritative zone.
#[wasm_bindgen]
pub struct Game(Rc<RefCell<App>>);

impl Game {
    // Each separate borrow links its own panic site. One pair saves 2.1 KB.
    fn app(&self) -> Ref<'_, App> {
        self.0.borrow()
    }

    fn app_mut(&self) -> RefMut<'_, App> {
        self.0.borrow_mut()
    }
}

#[wasm_bindgen]
impl Game {
    /// Install controls, upload the runtime asset and join Valdoria.
    #[wasm_bindgen(constructor)]
    pub fn new(bytes: &[u8], name: String, appearance: &[u8], equipment: &[u8]) -> JsResult<Self> {
        let game = Self::new_backdrop(bytes, None)?;
        game.enter_world(name, appearance, equipment)?;
        Ok(game)
    }

    /// Upload the scene once and draw Valdoria without opening a connection.
    pub fn new_backdrop(bytes: &[u8], gpu: Option<render3d::GpuBridge>) -> JsResult<Self> {
        let window = web_sys::window().ok_or("missing window")?;
        let hud = Hud::new(window.document().ok_or("missing document")?)?;
        let renderer = Renderer::new(&hud.canvas, bytes, gpu)?;
        let mut world = ClientWorld::backdrop()?;
        world.state_mut().ui.locale = i18n::Locale::from_code(&hud.language.value());
        hud.localize(world.state().ui.locale)?;
        let game = Self(Rc::new(RefCell::new(App {
            window,
            hud,
            world,
            renderer,
            socket: None,
            backdrop: true,
            seq: 0,
            input: input::Input::default(),
            last: 0.,
            next_hud: 0.,
            next_ping: 0.,
            next_map: 0.,
            downlink: Downlink::default(),
        })));
        game.controls()?;
        game.frame(0.)?;
        Ok(game)
    }

    /// Join with fresh prediction and transport state, retaining uploaded assets.
    pub fn enter_world(&self, name: String, appearance: &[u8], equipment: &[u8]) -> JsResult {
        let world = ClientWorld::with_equipment(
            name,
            appearance.try_into().map_err(|_| "invalid_appearance")?,
            validated_equipment(equipment)?,
        )?;
        if !self.app().backdrop {
            self.leave_world()?;
        }
        let socket = connect_world()?;
        self.connect(&socket);
        let mut app = self.app_mut();
        app.input.clear();
        app.world.replace(world);
        app.socket = Some(socket);
        app.backdrop = false;
        app.seq = 0;
        app.downlink = Downlink::default();
        app.last = 0.;
        app.next_ping = 0.;
        app.next_hud = 0.;
        app.next_map = 0.;
        app.hud.render(&app.world.state())
    }

    /// Drop the character, including any fitting preview, and return to Valdoria.
    pub fn leave_world(&self) -> JsResult {
        let mut app = self.app_mut();
        let closed = app.close_socket();
        app.input.clear();
        app.world.disconnect();
        app.world.replace(ClientWorld::backdrop()?);
        app.backdrop = true;
        app.last = 0.;
        app.hud.clear_bubbles()?;
        app.hud.regions(false)?;
        closed
    }

    /// Synchronize the frontend and in-world HUD with the selected language.
    pub fn set_language(&self, code: &str) -> JsResult {
        self.app_mut().set_language(code)
    }

    /// The socket must own the character before accepting a fitting edit.
    pub fn online(&self) -> bool {
        self.app().world.state().net.online
    }

    /// FPS, RTT in ms, payload bytes/s, visible and online players (including
    /// this character), and the last authoritative tick in microseconds.
    pub fn telemetry(&self) -> Vec<u32> {
        let app = self.app();
        let state = app.world.state();
        vec![
            state.ui.fps,
            u32::try_from(state.net.rtt).unwrap_or(u32::MAX),
            state.net.downlink_bps,
            if state.net.online {
                app.renderer.visible_peers()
            } else {
                0
            },
            state.net.total_online.into(),
            state.net.server_tick_us.into(),
        ]
    }

    /// HTTP owns the full item IDs. Visual variants never enter the four wire bytes.
    pub fn wearables(&self, gear: &[u8]) -> JsResult {
        let gear = render3d::visual_equipment(gear)?;
        self.app_mut().world.state_mut().hero.wardrobe = Some(gear);
        Ok(())
    }

    /// Draw just the skinned model into the caller's offscreen target.
    pub fn draw_portrait(&self, gear: &[u8], yaw: f32, time: f32) -> JsResult {
        let app = self.app();
        app.renderer.portrait(
            app.world.state().hero.local.appearance,
            render3d::visual_equipment(gear)?,
            yaw,
            time,
        );
        Ok(())
    }

    /// Currently displayed local slots, including an active fitting preview.
    pub fn equipment(&self) -> Vec<u8> {
        let app = self.app();
        let state = app.world.state();
        state.equip(&state.hero.local).to_vec()
    }

    /// Frame the offline dais. An empty appearance hides the hero.
    /// Pose 0 idles, 1 walks in place and 2 waves.
    pub fn set_studio(
        &self,
        active: bool,
        appearance: &[u8],
        equipment: &[u8],
        offset_x: f32,
        pose: u8,
    ) -> JsResult {
        let mut app = self.app_mut();
        if !app.backdrop {
            return Err("network_error".into());
        }
        let aspect = app.hud.resize(app.window.device_pixel_ratio());
        app.world
            .state_mut()
            .set_studio(active, appearance, equipment, offset_x, pose, aspect)?;
        if !active {
            app.input.clear();
        }
        Ok(())
    }

    /// Preview only on this tab. The simulation keeps reconciling with the room.
    pub fn preview(&self, bytes: &[u8], equipment: &[u8], x: f32, y: f32) -> JsResult {
        let look = validated(bytes)?;
        let gear = render3d::visual_equipment(equipment)?;
        let mut app = self.app_mut();
        if app.backdrop {
            return Err("network_error".into());
        }
        if app.world.state().combat.battle.is_some()
            || app.world.state().combat.tactics.pending.is_some()
        {
            return Err("combat_busy".into());
        }
        if app.world.state().hero.preview.is_none() {
            app.hud.regions(false)?;
            app.input.clear();
            app.send(Intent::Steer { dir_x: 0, dir_z: 0 })?;
        }
        let aspect = app.hud.resize(app.window.device_pixel_ratio());
        let mut state = app.world.state_mut();
        state.hero.preview_monster = None;
        state.hero.preview = Some(look);
        state.hero.preview_equipment = Some(gear);
        state
            .camera
            .fit(state.hero.local.yaw, bevy_math::Vec2::new(x, y), aspect);
        Ok(())
    }

    /// Inspect sockets without changing the saved look or sending an equip action.
    pub fn preview_equipment(&self, gear: &[u8], back: bool) -> JsResult {
        let look = self.app().world.state().hero.local.appearance;
        self.preview(&look, gear, 0., 0.)?;
        let mut app = self.app_mut();
        let mut state = app.world.state_mut();
        let yaw = state.hero.local.yaw + if back { std::f32::consts::PI } else { 0. };
        state.camera.aim(yaw);
        Ok(())
    }

    /// Inspect a species with the fitting camera, without changing the saved build.
    pub fn preview_monster(&self, kind: u8) -> JsResult {
        let (look, gear) = {
            let app = self.app();
            let s = app.world.state();
            if !s.net.online || s.combat.room.is_some() || !app.renderer.has_monster(kind) {
                return Err("combat_unavailable".into());
            }
            (s.hero.local.appearance, s.hero.local.equipment)
        };
        self.preview(&look, &gear, 0., 0.)?;
        self.app_mut().world.state_mut().hero.preview_monster = Some(kind);
        Ok(())
    }

    /// Rotate the live paperdoll without changing the saved facing.
    pub fn rotate_preview(&self, pixels: f32) {
        let mut app = self.app_mut();
        let mut s = app.world.state_mut();
        if s.hero.preview.is_some() && pixels.is_finite() {
            s.camera.orbit(pixels, 0.);
        }
    }

    /// Restore the previous orbit and the latest committed appearance.
    pub fn cancel(&self) {
        let mut app = self.app_mut();
        if app.backdrop {
            return;
        }
        let mut state = app.world.state_mut();
        state.hero.preview_monster = None;
        state.hero.preview = None;
        state.hero.preview_equipment = None;
        state.camera.unfit();
    }

    /// Publish the character returned by the authenticated HTTP edit.
    pub fn save(&self, name: String, bytes: &[u8], equipment: &[u8]) -> JsResult {
        let mut app = self.app_mut();
        if !app.world.state().net.online {
            return Err("network_error".into());
        }
        app.send(Intent::SetAppearance {
            appearance: validated(bytes)?,
            equipment: validated_equipment(equipment)?,
            name,
        })
    }

    /// Show localized account feedback.
    pub fn notify(&self, key: String) {
        self.app_mut().world.state_mut().ui.toast = Some((key, 4.));
    }

    /// Upload one independently fetched companion chunk after the first frame.
    pub fn stream(&self, index: usize, bytes: &[u8]) -> JsResult {
        self.app_mut().renderer.stream(index, bytes)
    }

    /// Upload gear (6 or 17), monsters (7), props (8), nature (9) or a rig (10 + class ID).
    pub fn stream_textured(&self, index: usize, bytes: &[u8], bitmaps: &js_sys::Array) -> JsResult {
        self.app_mut()
            .renderer
            .stream_textured(index, bytes, bitmaps)
    }

    /// Replace one of the neutral nature textures with a decoded atlas.
    pub fn stream_nature(&self, index: usize, bitmap: &web_sys::ImageBitmap) -> JsResult {
        self.app_mut().renderer.stream_nature(index, bitmap)
    }

    /// Freeze environmental animation when the system requests reduced motion.
    pub fn reduced_motion(&self, reduced: bool) {
        self.app_mut().world.state_mut().ui.reduced_motion = reduced;
    }

    /// Audio manifest preset from the active presentation zone.
    pub fn audio_preset(&self) -> String {
        self.app().world.state().zone.view.audio_preset.into()
    }

    /// Run the shared predicted world once per animation frame.
    pub fn frame(&self, now: f64) -> JsResult {
        self.app_mut().frame(now)
    }
}

/// Report initialization failures even before the game and HUD can be constructed.
#[wasm_bindgen]
pub fn load_error(language: &str) -> String {
    translate(language, "load_error")
}

#[cfg(test)]
mod tests;

mod discovery;
mod game_api;
mod plates;
mod runtime;
mod zone_view;
