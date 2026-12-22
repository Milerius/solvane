//! Parchment HUD. Static strings change only when the language changes.
use crate::camera::Frustum;
use crate::locales::translate;
use crate::world_state::position;
use crate::{
    JsResult,
    world_state::{Poi, State},
};
use bevy_math::{Mat4, Vec3};
use i18n::Locale;
use kernel::{ClassId, SkiffPhase, SurfaceKind};
use sim_core::{ActiveEmote, EmoteKind};
use std::{cell::Cell, fmt::Write};
use wasm_bindgen::JsCast;
use web_sys::{Document, Element, HtmlCanvasElement, HtmlInputElement, HtmlSelectElement};

fn hero_key(class: ClassId) -> &'static str {
    match class {
        ClassId::AEGISWARDEN => "hero_aegiswarden",
        ClassId::RIFTWEAVER => "hero_riftweaver",
        ClassId::HEARTHDRUID => "hero_hearthdruid",
        ClassId::GOLEMSMITH => "hero_golemsmith",
        ClassId::BRIARHEX => "hero_briarhex",
        ClassId::GALEBLADE => "hero_galeblade",
        _ => "hero",
    }
}

struct Bubble {
    element: Element,
    phrase: Option<(ActiveEmote, ClassId, Locale)>,
    point: Option<(i32, i32)>,
}

fn bubble_label(mut text: &str, class: &str) -> String {
    const TOKEN: &str = "{class}";
    let mut label = String::new();
    while let Some(i) = crate::marker(text, TOKEN) {
        label.push_str(&text[..i]);
        label.push_str(class);
        text = &text[i + TOKEN.len()..];
    }
    label.push_str(text);
    label
}

fn bubble_style(style: &mut String, x: i32, y: i32) -> &str {
    style.clear();
    let _ = write!(
        style,
        "transform:translate({x}px,{y}px) translate(-50%,-100%)"
    );
    style
}

const LORE: [&str; sim_core::NPC_COUNT] = [
    "npc_ambient_bellkeeper",
    "npc_ambient_ferrymaster",
    "npc_ambient_archivist",
];

#[derive(Default)]
struct Ambient {
    last: Option<(usize, f32)>,
    showing: bool,
}

impl Ambient {
    fn speaker(&mut self, s: &State, view: &Frustum, t: f32) -> Option<(usize, Vec3)> {
        if !s.net.online
            || !crate::zone_view::mainland(s.zone.space)
            || s.combat.battle.is_some()
            || s.hero.preview.is_some()
        {
            return None;
        }
        if self
            .last
            .is_some_and(|(_, start)| (4.0..30.).contains(&(t - start)))
        {
            return None;
        }
        for (id, pos, _, _) in s.sites().take(LORE.len()) {
            let id = usize::from(id);
            if pos.distance_squared(s.hero.local.pos) > 64. || !view.sphere(pos + Vec3::Y * 1.8, 0.)
            {
                continue;
            }
            if let Some((previous, start)) = self.last
                && t - start < 4.
            {
                return (id == previous).then_some((id, pos));
            }
            self.last = Some((id, t));
            return Some((id, pos));
        }
        None
    }
}

#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    reason = "Visible coordinates are bounded by the CSS viewport"
)]
pub(super) fn head_pixel(vp: Mat4, pos: Vec3, width: i32, height: i32) -> Option<(i32, i32)> {
    let clip = vp * (pos + Vec3::Y * 1.45).extend(1.);
    if clip.w <= 0. || clip.truncate().abs().max_element() > clip.w {
        return None;
    }
    let x = f32::midpoint(1., clip.x / clip.w) * width as f32;
    let y = f32::midpoint(1., -clip.y / clip.w) * height as f32;
    Some((x.round() as i32, y.round() as i32))
}

/// One plate anchor per living fighter: head point, kind 16, stable unit ID
/// and the body's facing in degrees clockwise from the top of the screen.
#[expect(
    clippy::cast_possible_truncation,
    reason = "A wrapped angle fits in nine bits"
)]
pub(super) fn plate_anchors(s: &State, vp: Mat4, w: i32, h: i32, out: &mut Vec<i32>) {
    let Some(b) = &s.combat.battle else { return };
    for (u, pose) in b.units.iter().zip(&s.combat.tactics.visual) {
        if pose.hp > 0
            && pose.shrink < 1.
            && let Some((x, y)) = head_pixel(vp, pose.pos + Vec3::Y * 0.35, w, h)
        {
            let away = 180. - (pose.yaw - s.camera.yaw).to_degrees();
            out.extend([x, y, 16, u.id.into(), away.rem_euclid(360.) as i32]);
        }
    }
}

// Preview anchors share the live floaters' projection. Kind 15 is the stop of a
// shoved fighter, 17 a path tile counted back from the goal, 18 the blocker.
pub(super) fn forecast_anchors(state: &State, vp: Mat4, w: i32, h: i32, out: &mut Vec<i32>) {
    let Some(b) = &state.combat.battle else {
        return;
    };
    let t = &state.combat.tactics;
    let mut mark = |p, kind, data| {
        let ground = crate::world_state::tile(b, p) - Vec3::Y * 1.35;
        if let Some((x, y)) = head_pixel(vp, ground, w, h) {
            out.extend([x, y, kind, data, 0]);
        }
    };
    for hit in &t.hits {
        if let Some(p) = hit.landing {
            mark(p, 15, hit.unit.into());
        }
    }
    t.blocker.into_iter().for_each(|p| mark(p, 18, 0));
    let walk = t.selected_spell.is_none();
    let back = |&p: &_| t.predecessor(p).filter(|_| walk);
    for (left, p) in (0..).zip(std::iter::successors(t.hover, back)) {
        mark(p, 17, left);
    }
}

// These controls live as long as the template. The same declaration
// defines the lookup order at mount and the indices used in the hot path.
macro_rules! controls {
    ($($name:ident => $key:literal,)+) => {
        #[derive(Clone, Copy)]
        enum Id { $($name,)+ }
        const CONTROLS: &[&str] = &[$($key,)+];
    };
}

controls! {
    Class => "class",
    Herbs => "herbs",
    Pearls => "pearls",
    Shards => "shards",
    Connection => "connection",
    Fps => "fps",
    Surface => "surface",
    SoundLabel => "sound-label",
    Sound => "sound",
    LocationName => "location-name",
    GaitLabel => "gait-label",
    Gait => "gait",
    Interact => "interact",
    ActionLabel => "action-label",
    Toast => "toast",
    Bubbles => "bubbles",
    Ambient => "ambient",
    Phase => "phase",
    Status0 => "status0",
    Row0 => "row0",
    Warp0 => "warp0",
    Stone0 => "stone0",
    Status1 => "status1",
    Row1 => "row1",
    Warp1 => "warp1",
    Stone1 => "stone1",
    Status2 => "status2",
    Row2 => "row2",
    Warp2 => "warp2",
    Stone2 => "stone2",
    Room => "room",
    Boat => "boat",
    Player => "player",
    Regions => "regions",
    MapView => "map-view",
    Map => "map",
}

pub struct Hud {
    controls: Vec<Element>,
    pins: map::Markers,
    scratch: Cell<String>,
    bubbles: Vec<Bubble>,
    ambient: Ambient,
    document: Document,
    pub canvas: HtmlCanvasElement,
    pub language: HtmlSelectElement,
    pub volume: HtmlInputElement,
}

impl Hud {
    pub fn new(document: Document) -> JsResult<Self> {
        let get = |id| document.get_element_by_id(id).ok_or("missing HUD");
        let mut controls = Vec::with_capacity(CONTROLS.len());
        for &id in CONTROLS {
            controls.push(get(id)?);
        }
        Ok(Self {
            controls,
            scratch: Cell::new(String::with_capacity(96)),
            pins: map::Markers::default(),
            bubbles: vec![],
            ambient: Ambient::default(),
            canvas: get("world-canvas")?.dyn_into()?,
            language: get("language")?.dyn_into()?,
            volume: get("volume")?.dyn_into()?,
            document,
        })
    }

    pub fn element(&self, id: &str) -> JsResult<Element> {
        self.document.get_element_by_id(id).ok_or_else(|| id.into())
    }

    fn node(&self, id: Id) -> &Element {
        &self.controls[id as usize]
    }

    fn attr(&self, id: Id, name: &str, value: &str) -> JsResult {
        let e = self.node(id);
        if e.get_attribute(name).as_deref() != Some(value) {
            e.set_attribute(name, value)?;
        }
        Ok(())
    }

    fn class(&self, id: Id, value: &str) {
        let e = self.node(id);
        if e.class_name() != value {
            e.set_class_name(value);
        }
    }

    fn text(&self, id: Id, value: &str) {
        let e = self.node(id);
        if e.text_content().as_deref() != Some(value) {
            e.set_text_content(Some(value));
        }
    }

    pub fn localize(&self, locale: Locale) -> JsResult {
        self.language.set_value(locale.code());
        let items = self
            .document
            .query_selector_all("[data-key],[data-label]")?;
        for i in 0..items.length() {
            let e = items.item(i).ok_or("HUD")?.dyn_into::<Element>()?;
            if let Some(key) = e.get_attribute("data-key") {
                e.set_text_content(Some(translate(locale, &key)));
            }
            if let Some(key) = e.get_attribute("data-label") {
                let label = translate(locale, &key);
                if e.id() != "world-canvas" {
                    e.set_attribute("title", label)?;
                }
                e.set_attribute("aria-label", label)?;
            }
        }
        self.document.set_title(translate(locale, "world_title"));
        if let Some(root) = self.document.document_element() {
            root.set_attribute("lang", locale.code())?;
        }
        Ok(())
    }

    pub fn render(&self, s: &State) -> JsResult {
        let tr = |key| translate(s.ui.locale, key);
        self.text(Id::Class, tr(hero_key(s.hero.local.class)));
        let mut label = self.scratch.take();
        for (id, count) in [Id::Herbs, Id::Pearls, Id::Shards]
            .into_iter()
            .zip(s.hero.satchel)
        {
            label.clear();
            let _ = write!(label, "{count}");
            self.text(id, &label);
        }
        if s.net.online {
            label.clear();
            let _ = write!(label, "{} · {} ms", tr("world_online"), s.net.rtt);
            self.text(Id::Connection, &label);
        } else {
            self.text(Id::Connection, tr(&s.net.status));
        }
        self.class(Id::Connection, if s.net.online { "online" } else { "" });
        label.clear();
        let _ = write!(label, "{} {}", s.ui.fps, tr("fps"));
        self.text(Id::Fps, &label);
        self.text(
            Id::Surface,
            tr(match s.zone.surface {
                SurfaceKind::Wood => "surface_wood",
                SurfaceKind::Grass => "surface_grass",
                SurfaceKind::Bridge => "surface_bridge",
                _ => "surface_stone",
            }),
        );
        self.text(
            Id::SoundLabel,
            tr(if s.ui.muted {
                "audio_muted"
            } else {
                "audio_on"
            }),
        );
        self.attr(
            Id::Sound,
            "aria-pressed",
            if s.ui.muted { "false" } else { "true" },
        )?;
        let inside = crate::zone_view::interior(s.zone.space);
        self.text(
            Id::LocationName,
            crate::zone_view::location(s.zone.space, s.zone.region, s.ui.locale),
        );
        self.text(
            Id::GaitLabel,
            tr(if s.motion.run {
                "gait_run"
            } else {
                "gait_walk"
            }),
        );
        self.attr(
            Id::Gait,
            "aria-pressed",
            if s.motion.run { "true" } else { "false" },
        )?;
        self.action(s, inside, &mut label)?;
        let toast = if let Some((key, _)) = &s.ui.toast {
            key.as_str()
        } else {
            match s.zone.poi {
                Some(Poi::AncientOak) => "poi_oak_title",
                Some(Poi::Waterfall) => "poi_waterfall_title",
                _ => "",
            }
        };
        self.text(Id::Toast, tr(toast));
        self.visible(Id::Toast, !toast.is_empty())?;
        self.travel(s, &mut label)?;
        self.scratch.set(label);
        Ok(())
    }

    pub fn clear_bubbles(&mut self) -> JsResult {
        self.trim_bubbles(0);
        self.ambient = Ambient::default();
        self.visible(Id::Ambient, false)
    }

    fn trim_bubbles(&mut self, used: usize) {
        for bubble in self.bubbles.drain(used..) {
            bubble.element.remove();
        }
    }

    pub fn bubbles(&mut self, s: &State, view: &Frustum, t: f32) -> JsResult {
        let vp = view.vp;
        let speaker = self.ambient.speaker(s, view, t);
        if self.ambient.showing != speaker.is_some() {
            self.visible(Id::Ambient, speaker.is_some())?;
            self.ambient.showing = speaker.is_some();
        }
        if speaker.is_none() && s.peers.emotes.is_empty() && self.bubbles.is_empty() {
            return Ok(());
        }
        let mut used = 0;
        let mut style = self.scratch.take();
        let (width, height) = (self.canvas.client_width(), self.canvas.client_height());
        let project = |pos| head_pixel(vp, pos + Vec3::Y * 0.35, width, height);
        if let Some((id, pos)) = speaker
            && let Some((x, y)) = project(pos)
        {
            self.text(Id::Ambient, translate(s.ui.locale, LORE[id]));
            self.attr(Id::Ambient, "style", bubble_style(&mut style, x, y))?;
        }
        for &emote in &s.peers.emotes {
            let Some(hero) = s.heroes().find(|h| h.id == emote.char_id) else {
                continue;
            };
            // The seat adds about half a metre to a hero's height.
            let lift = if hero.ride.active().is_some() {
                0.55
            } else {
                0.
            };
            let Some((x, y)) = project(hero.pos + Vec3::Y * lift) else {
                continue;
            };
            if used == self.bubbles.len() {
                let element = self.document.create_element("div")?;
                element.set_class_name("bubble");
                self.node(Id::Bubbles).append_child(&element)?;
                self.bubbles.push(Bubble {
                    element,
                    phrase: None,
                    point: None,
                });
            }
            let bubble = &mut self.bubbles[used];
            let phrase = (emote, hero.class, s.ui.locale);
            if bubble.phrase != Some(phrase) {
                let key = match emote.emote {
                    EmoteKind::Wave => "bubble_wave",
                    EmoteKind::Bow => "bubble_bow",
                    EmoteKind::OverHere => "bubble_over_here",
                    EmoteKind::ClassGreeting => "bubble_greeting",
                };
                let label = bubble_label(
                    translate(s.ui.locale, key),
                    translate(s.ui.locale, hero_key(hero.class)),
                );
                bubble.element.set_text_content(Some(&label));
                bubble.phrase = Some(phrase);
            }
            if bubble.point != Some((x, y)) {
                bubble
                    .element
                    .set_attribute("style", bubble_style(&mut style, x, y))?;
                bubble.point = Some((x, y));
            }
            used += 1;
        }
        self.scratch.set(style);
        self.trim_bubbles(used);
        Ok(())
    }

    fn visible(&self, id: Id, show: bool) -> JsResult {
        let el = self.node(id);
        let hidden = el.has_attribute("hidden");
        if show && hidden {
            el.remove_attribute("hidden")
        } else if !show && !hidden {
            el.set_attribute("hidden", "")
        } else {
            Ok(())
        }
    }
}
mod action;
mod map;
impl Hud {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "Positive canvas dimensions are bounded by the browser viewport"
    )]
    pub fn resize(&self, dpr: f64) -> f32 {
        let c = &self.canvas;
        let width = f64::from(c.client_width().max(1));
        let height = f64::from(c.client_height().max(1));
        let scale = dpr.min(2.).min((4_000_000. / (width * height)).sqrt());
        let (w, h) = (
            (width * scale).round() as u32,
            (height * scale).round() as u32,
        );
        if (c.width(), c.height()) != (w, h) {
            c.set_width(w);
            c.set_height(h);
        }
        (width / height) as f32
    }
}

#[cfg(test)]
mod tests;
