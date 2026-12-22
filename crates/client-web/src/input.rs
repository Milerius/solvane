//! Canvas coordinates stay in CSS pixels independent of drawing buffer density.
use crate::world_state::{self, Poi, State};
use crate::{App, Game, Intent, JsResult, camera};
use bevy_math::Vec3;
use kernel::CellCoord as Cell;
use kernel::RegionId;
use sim_core::EmoteKind;
use wasm_bindgen::JsCast;
use web_sys::{Event, EventTarget, KeyboardEvent, PointerEvent, WheelEvent};

#[derive(Default)]
pub struct Input {
    cursor: Option<(i32, i32)>,
    keys: u8,
    drag: Option<pointer::Drag>,
}

impl Input {
    pub fn clear(&mut self) {
        self.keys = 0;
        self.cursor = None;
        self.drag = None;
    }

    fn studio_drag(&mut self, x: i32, buttons: u16) -> Option<f32> {
        const LEFT_OR_RIGHT: u16 = 1 | 2;
        if buttons & LEFT_OR_RIGHT != 0 {
            let (previous, _) = self.cursor.as_mut()?;
            let dx = x - *previous;
            *previous = x;
            Some(pointer::pixels(dx))
        } else {
            self.cursor = None;
            None
        }
    }
}

impl Game {
    // Gate the whole event, including focus and preventDefault.
    fn listen(
        &self,
        target: &EventTarget,
        kind: &str,
        handler: impl Fn(&mut App, Event) -> JsResult + 'static,
    ) -> JsResult {
        let callback = self.callback(move |app, event| {
            if app.backdrop {
                return Ok(());
            }
            handler(app, event)
        });
        target.add_event_listener_with_callback(kind, &callback)
    }

    // Only the canvas can receive controls during an offline studio preview.
    fn listen_canvas(
        &self,
        kind: &str,
        handler: impl Fn(&mut App, Event) -> JsResult + 'static,
    ) -> JsResult {
        let callback = self.callback(move |app, event| {
            if app.backdrop && !app.world.state().in_studio() {
                return Ok(());
            }
            handler(app, event)
        });
        self.0
            .borrow()
            .hud
            .canvas
            .add_event_listener_with_callback(kind, &callback)
    }

    pub(super) fn controls(&self) -> JsResult {
        let app = self.0.borrow();
        let h = &app.hud;
        self.listen(&app.window, "blur", |a, _| {
            a.input.clear();
            a.world.state_mut().cancel_selection();
            a.steer()
        })?;
        for kind in ["keydown", "keyup"] {
            self.listen(&app.window, kind, move |a, e| {
                a.key(&e.dyn_into()?, kind == "keydown")
            })?;
        }
        self.listen_canvas("contextmenu", |_, e| {
            e.prevent_default();
            Ok(())
        })?;
        self.listen_canvas("pointerdown", |a, e| a.pointer(&e.dyn_into()?, true))?;
        self.listen_canvas("pointermove", |a, e| a.pointer(&e.dyn_into()?, false))?;
        self.listen_canvas("pointerup", |a, _| {
            a.lift();
            Ok(())
        })?;
        self.listen_canvas("pointercancel", |a, _| {
            a.input.drag = None;
            Ok(())
        })?;
        self.listen_canvas("pointerleave", |a, _| {
            a.input.cursor = None;
            Ok(())
        })?;
        self.listen_canvas("wheel", |a, e| {
            let wheel = e.dyn_into::<WheelEvent>()?;
            wheel.prevent_default();
            let mut s = a.world.state_mut();
            if s.view().in_studio() {
                s.camera.studio_zoom(wheel_delta(&wheel));
            } else {
                s.camera.zoom(wheel_delta(&wheel));
            }
            Ok(())
        })?;
        for id in [
            "gait",
            "interact",
            "warp0",
            "warp1",
            "warp2",
            "wave",
            "bow",
            "over-here",
            "greeting",
            "sound",
            "left",
            "right",
            "reset",
            "plus",
            "minus",
        ] {
            self.listen(h.element(id)?.as_ref(), "click", move |a, _| a.action(id))?;
        }
        h.language.add_event_listener_with_callback(
            "change",
            &self.callback(|a, _| a.set_language(&a.hud.language.value())),
        )?;
        self.listen(&h.volume, "input", |a, _| {
            let percent = a.hud.volume.value().parse::<u8>().unwrap_or_default();
            a.world.state_mut().ui.volume = f32::from(percent) / 100.;
            a.world.state_mut().ui.muted = a.world.state().ui.volume == 0.;
            a.hud.render(&a.world.state())
        })
    }
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "Clamped browser scroll delta"
)]
fn wheel_delta(e: &WheelEvent) -> f32 {
    let scale = if e.delta_mode() == 0 { 0.011 } else { 0.35 };
    (e.delta_y() * scale).clamp(-3., 3.) as f32
}

impl App {
    fn action(&mut self, id: &str) -> JsResult {
        let s = self.world.state();
        if (s.combat.battle.is_some() || s.combat.tactics.pending.is_some())
            && !matches!(id, "left" | "right" | "reset" | "minus" | "plus" | "sound")
        {
            return Ok(());
        }
        match id {
            "left" | "right" => {
                self.world
                    .state_mut()
                    .camera
                    .turn(if id == "left" { -1. } else { 1. });
            }
            "plus" => self.world.state_mut().camera.zoom(-1.5),
            "minus" => self.world.state_mut().camera.zoom(1.5),
            "reset" => self.world.state_mut().camera.reset(),
            "wave" => self.send(Intent::TriggerEmote(EmoteKind::Wave))?,
            "bow" => self.send(Intent::TriggerEmote(EmoteKind::Bow))?,
            "over-here" => self.send(Intent::TriggerEmote(EmoteKind::OverHere))?,
            "greeting" => self.send(Intent::TriggerEmote(EmoteKind::ClassGreeting))?,
            "sound" => {
                self.world.state_mut().ui.muted = !self.world.state().ui.muted;
                if !self.world.state().ui.muted && self.world.state().ui.volume == 0. {
                    self.world.state_mut().ui.volume = 0.5;
                    self.hud.volume.set_value("50");
                }
            }
            "gait" => self.send(Intent::SetRunMode(!self.world.state().motion.run))?,
            "interact" => self.interact()?,
            "warp0" | "warp1" | "warp2" => {
                let region = match id {
                    "warp0" => RegionId::Valdoria,
                    "warp1" => RegionId::Solmere,
                    _ => RegionId::Aethelwood,
                };
                if self.world.state().can_warp(region) {
                    self.travel(Intent::WarpWaystone(region))?;
                }
            }
            _ => {}
        }
        self.hud.render(&self.world.state())
    }

    pub(super) fn interact(&mut self) -> JsResult {
        let s = self.world.state();
        if s.combat.room.is_some() {
            if s.combat.tactics.pending.is_none()
                && let Some(action) = s.room_action()
            {
                self.input.keys = 0;
                self.send(Intent::Steer { dir_x: 0, dir_z: 0 })?;
                return self.send(action);
            }
            return Ok(());
        }
        self.use_poi(s.interaction())
    }

    pub(super) fn halt_for_site(&mut self) -> JsResult {
        self.input.clear();
        self.send(Intent::Steer { dir_x: 0, dir_z: 0 })
    }

    fn use_poi(&mut self, poi: Option<Poi>) -> JsResult {
        match poi {
            Some(Poi::Workshop(id) | Poi::Site(id)) => {
                self.hud.regions(false)?;
                self.halt_for_site()?;
                if matches!(poi, Some(Poi::Workshop(_))) {
                    return self.send(Intent::UseWorkshop(id));
                }
                crate::open_world_site(id);
                Ok(())
            }
            Some(Poi::Join(id)) => self.challenge(id, true),
            Some(Poi::Challenge(id)) => self.challenge(id, false),
            Some(Poi::Harvest(id)) => self.send(Intent::HarvestNode(id)),
            Some(Poi::Skiff) => self.travel(Intent::ToggleSkiff),
            Some(Poi::ShrineDoor) => self.travel(Intent::ToggleShrineDoor),
            Some(Poi::WaystoneArch) => self.hud.regions(true),
            _ => Ok(()),
        }
    }

    pub(super) fn challenge(&mut self, id: u8, joining: bool) -> JsResult {
        self.input.keys = 0;
        self.hud.regions(false)?;
        self.send(if joining {
            Intent::JoinBattle(id)
        } else {
            Intent::ChallengeMob(id)
        })
    }

    pub(super) fn combat_action(&mut self, action: u8) -> JsResult {
        let s = self.world.state();
        // Dismissing an observed result is local, even with a late pending intent.
        if action != 12 && s.combat.tactics.pending.is_some() {
            return Ok(());
        }
        let Some(b) = s.combat.battle.as_ref() else {
            if action == 11 && s.combat.room.as_ref().is_some_and(|v| v.chest.is_none()) {
                return self.send(Intent::CombatRetreat);
            }
            return Ok(());
        };
        if b.phase == proto::BattlePhase::Finished {
            if action == 12 {
                let lost = !b.victory && b.outcome.is_none() && !crate::dungeon::chest_victory(b);
                let online = s.net.online;
                self.world.dismiss_result();
                if lost && online {
                    self.travel(Intent::WarpWaystone(RegionId::Valdoria))?;
                }
            }
            return Ok(());
        }
        if action == 11 {
            return self.send(Intent::CombatRetreat);
        }
        if b.phase == proto::BattlePhase::Placement && action == 10 && !b.hero_turn {
            return self.send(Intent::CombatUnready);
        }
        if !b.hero_turn || s.combat.tactics.enemy_playback {
            return Ok(());
        }
        if b.phase == proto::BattlePhase::Placement {
            return if action == 10 {
                self.send(Intent::CombatReady)
            } else {
                Ok(())
            };
        }
        match action {
            0..=9 => {
                if s.combat.tactics.selected_spell == Some(action)
                    && s.spell().is_some_and(|sp| sp.max_range == 0)
                    && let Some(intent) = b
                        .units
                        .get(usize::from(b.active_unit))
                        .and_then(|u| s.combat.tactics.intent(u.pos))
                {
                    return self.send(intent);
                }
                self.world.state_mut().select_spell(Some(action));
                if self.world.state().combat.tactics.selected_spell != Some(action) {
                    self.world.state_mut().ui.cue = Some(world_state::Cue::Deny);
                }
            }
            10 => self.send(Intent::CombatEndTurn)?,
            13..=16 => {
                use proto::Facing::{East, North, South, West};
                let direction = [North, East, South, West][usize::from(action - 13)];
                self.send(Intent::FaceDirection(direction))?;
            }
            _ => {}
        }
        Ok(())
    }

    pub(super) fn travel(&mut self, intent: Intent) -> JsResult {
        if self.world.state().net.pending_travel.is_none() {
            self.input.keys = 0;
            self.hud.regions(false)?;
            self.send(intent)?;
        }
        Ok(())
    }

    fn key(&mut self, e: &KeyboardEvent, down: bool) -> JsResult {
        if self.world.state().hero.preview.is_some() {
            return Ok(());
        }
        if down && (e.repeat() || e.alt_key() || e.ctrl_key() || e.meta_key()) {
            return Ok(());
        }
        let code = e.code();
        // Combat shortcuts are consumed once by the page capture listener.
        // In particular, Escape must never resolve to a gameplay action.
        if down && self.world.state().combat.battle.is_some() && code == "Escape" {
            return Ok(());
        }
        let arrow = code.starts_with("Arrow");
        if down
            && arrow
            && e.target().is_some_and(|v| {
                v.is_instance_of::<web_sys::HtmlSelectElement>()
                    || v.is_instance_of::<web_sys::HtmlInputElement>()
            })
        {
            return Ok(());
        }
        let mask = match code.as_str() {
            "KeyW" => 1,
            "KeyS" => 2,
            "KeyD" => 4,
            "KeyA" => 8,
            "ArrowUp" => 16,
            "ArrowDown" => 32,
            "ArrowRight" => 64,
            "ArrowLeft" => 128,
            other => {
                if !down {
                    return Ok(());
                }
                return self.action(match other {
                    "ShiftLeft" | "ShiftRight" => "gait",
                    "KeyF" => "interact",
                    "Digit1" | "Numpad1" => "wave",
                    "Digit2" | "Numpad2" => "bow",
                    "Digit3" | "Numpad3" => "over-here",
                    "Digit4" | "Numpad4" => "greeting",
                    "KeyQ" => "left",
                    "KeyE"
                        if self.world.state().combat.room.is_some()
                            || self.world.state().interaction().is_some() =>
                    {
                        "interact"
                    }
                    "KeyE" => "right",
                    "Equal" | "NumpadAdd" => "plus",
                    "Minus" | "NumpadSubtract" => "minus",
                    _ => return Ok(()),
                });
            }
        };
        e.prevent_default();
        if down {
            self.input.keys |= mask;
        } else {
            self.input.keys &= !mask;
        }
        self.steer()
    }

    pub(super) fn steer(&mut self) -> JsResult {
        let s = self.world.state();
        if s.combat.battle.is_some() || s.combat.tactics.pending.is_some() {
            self.input.keys = 0;
            return Ok(());
        }
        if s.hero.local.aboard || s.net.pending_travel.is_some() {
            return Ok(());
        }
        let held = |mask: u8| f32::from(self.input.keys & mask != 0);
        let (dir_x, dir_z) = camera::wasd_to_world_steer(
            held(1 | 16) - held(2 | 32),
            held(4 | 64) - held(8 | 128),
            self.world.state().camera.yaw,
        );
        if (dir_x, dir_z) != self.world.state().motion.steer {
            self.send(Intent::Steer { dir_x, dir_z })?;
        }
        Ok(())
    }
}
pub(crate) mod pointer;
