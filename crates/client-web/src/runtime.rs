//! Dispatch tab events and consume the scheduled presentation.
use super::{
    App, BinaryType, Closure, Event, EventHandler, Game, Intent, JsCast, JsResult, MessageEvent,
    Rc, Reply, WORLD_PROTOCOL_VERSION, WebSocket, WorldClientEnvelope, decode_world_server,
    encode_world_client,
};
use crate::input::pointer::pixels;
impl Game {
    pub(super) fn callback(
        &self,
        handler: impl Fn(&mut App, Event) -> JsResult + 'static,
    ) -> js_sys::Function {
        // Erase the handler before wrapping it so all controls and socket
        // events share one wasm-bindgen closure and weak-reference check.
        self.wrap_callback(Box::new(handler))
    }

    fn wrap_callback(&self, handler: Box<EventHandler>) -> js_sys::Function {
        let app = Rc::downgrade(&self.0);
        let callback = Closure::<dyn FnMut(Event) -> JsResult>::new(move |e| {
            let Some(app) = app.upgrade() else {
                return Ok(());
            };
            handler(&mut app.borrow_mut(), e)
        });
        callback.into_js_value().unchecked_into()
    }

    pub(super) fn connect(&self, socket: &WebSocket) {
        socket.set_binary_type(BinaryType::Arraybuffer);
        socket.set_onopen(Some(&self.callback(|a, _| {
            let state = a.world.state();
            a.send(Intent::Join {
                name: state.hero.local.name.clone(),
                appearance: state.hero.local.appearance,
                equipment: Some(state.hero.local.equipment),
                class: state.hero.local.class,
                locale: state.ui.locale,
            })
        })));
        socket.set_onmessage(Some(&self.callback(|a, e| {
            let data = e.dyn_into::<MessageEvent>()?.data();
            let buf = js_sys::Uint8Array::new(&data);
            a.downlink.bytes = a.downlink.bytes.saturating_add(buf.byte_length());
            if let Ok(reply) = decode_world_server(&buf.to_vec()) {
                let rejected =
                    !a.world.state().net.online && matches!(reply, Reply::Rejected { .. });
                a.world.receive(reply, now_ms());
                if !rejected {
                    return Ok(());
                }
            } else {
                "bad_frame".clone_into(&mut a.world.state_mut().net.status);
            }
            a.socket.as_ref().map_or(Ok(()), WebSocket::close)
        })));
        socket.set_onclose(Some(&self.callback(|a, _| {
            a.socket = None;
            a.world.disconnect();
            a.hud.render(&a.world.state())
        })));
    }
}

impl App {
    pub(super) fn set_language(&mut self, code: &str) -> JsResult {
        let locale = i18n::Locale::from_code(code);
        self.world.state_mut().ui.locale = locale;
        self.hud.localize(locale)?;
        self.hud.render(&self.world.state())
    }

    pub(super) fn close_socket(&mut self) -> JsResult {
        let Some(socket) = self.socket.take() else {
            return Ok(());
        };
        // A close event can arrive after the next realm has already welcomed us.
        socket.set_onopen(None);
        socket.set_onmessage(None);
        socket.set_onclose(None);
        socket.close()
    }

    fn stamp_tactics(state: &crate::world_state::State<'_>, intent: Intent) -> Intent {
        use proto::{Deployment, TacticalIntent};
        if let Intent::ChallengeMob(mob) | Intent::JoinBattle(mob) = intent
            && matches!(mob,0..=5|7..=13|17|18)
            && let Some(m) = state.combat.mobs.iter().find(|m| m.id == mob)
        {
            let reservation = if matches!(intent, Intent::JoinBattle(_)) {
                m.pack.reservation
            } else {
                0
            };
            return Intent::Tactics(TacticalIntent::Engage {
                mob,
                generation: m.pack.generation,
                reservation,
                revision: m.pack.revision,
            });
        }
        if let Some(b) = state.combat.battle.as_ref() {
            let op = match intent {
                Intent::CombatCast { gx, gz, spell_slot }
                    if b.active_pillar == Some(kernel::CellCoord::new(gx.into(), gz.into())) =>
                {
                    if let Some((device, _)) = (0..)
                        .zip(kernel::dungeon::BELL_SOCKETS)
                        .find(|(_, p)| Some(*p) == b.active_pillar)
                    {
                        return Intent::Tactics(TacticalIntent::StrikeBell(
                            b.battle_id,
                            device,
                            spell_slot,
                        ));
                    }
                    return intent;
                }
                Intent::CombatReady => Deployment::Ready,
                Intent::CombatUnready => Deployment::Unready,
                Intent::CombatPlace { gx, gz } => {
                    Deployment::Place(kernel::CellCoord::new(gx.into(), gz.into()))
                }
                _ => return intent,
            };
            return Intent::Tactics(TacticalIntent::Deploy(b.battle_id, b.revision, op));
        }
        intent
    }

    pub(super) fn send(&mut self, intent: Intent) -> JsResult {
        let Some(socket) = &self.socket else {
            return Ok(());
        };
        if socket.ready_state() != WebSocket::OPEN
            || !(self.world.state().net.online || matches!(intent, Intent::Join { .. }))
        {
            return Ok(());
        }
        let intent = Self::stamp_tactics(&self.world.state(), intent);
        self.seq += 1;
        let frame = WorldClientEnvelope {
            version: WORLD_PROTOCOL_VERSION,
            seq: self.seq,
            intent,
        };
        let bytes = encode_world_client(&frame).map_err(|_| "invalid frame")?;
        socket.send_with_u8_array(&bytes)?;
        self.world.predict(self.seq, frame.intent);
        Ok(())
    }

    #[expect(
        clippy::cast_possible_truncation,
        reason = "Shader animation time is in seconds"
    )]
    pub(super) fn frame(&mut self, now: f64) -> JsResult {
        let elapsed = if self.last == 0. {
            0.
        } else {
            (now - self.last) * 0.001
        };
        self.last = now;
        let t = (now * 0.001) as f32;
        let aspect = self.hud.resize(self.window.device_pixel_ratio());
        if self.backdrop {
            let mut state = self.world.state_mut();
            state.ui.record_frame(elapsed);
            state.backdrop_frame(elapsed as f32);
            self.renderer
                .frame(&state.view(), t, aspect, elapsed as f32, &self.hud.canvas);
            return Ok(());
        }
        if let Some(bps) = self.downlink.advance(elapsed)
            && self.world.state().net.online
        {
            self.world.state_mut().net.downlink_bps = bps;
        }
        if now >= self.next_ping && self.world.state().net.online {
            self.send(Intent::Ping {
                client_ms: now_ms(),
            })?;
            self.next_ping = now + 2000.;
        }
        self.steer()?;
        let c = &self.hud.canvas;
        self.world
            .state_mut()
            .camera
            .lens(pixels(c.client_width()), pixels(c.client_height()));
        self.world.frame(elapsed);
        self.hover(aspect);
        let mut state = self.world.state_mut();
        let view = self
            .renderer
            .frame(&state.view(), t, aspect, elapsed as f32, &self.hud.canvas);
        self.hud.bubbles(&state.view(), &view, t)?;
        crate::audio::present(&mut state);
        if now >= self.next_hud || state.ui.dirty {
            self.hud.render(&state.view())?;
            state.ui.dirty = false;
            self.next_hud = now + 200.;
        } else if now >= self.next_map {
            self.hud.markers(&state.view())?;
            self.next_map = now + 50.;
        }
        Ok(())
    }
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "Date.now returns integral Unix milliseconds"
)]
pub(crate) fn now_ms() -> u64 {
    js_sys::Date::now() as u64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world_state::tests::{encounter, joined};
    use kernel::CellCoord;
    use proto::{Deployment, TacticalIntent};

    #[test]
    fn engage_binds_the_visible_generation_and_join_reservation() {
        let (mut client, _) = joined();
        let mut mob = sim_core::CombatRoom::default().mobs()[0];
        mob.pack.generation = 21;
        mob.pack.revision = 8;
        mob.pack.reservation = 725;
        client.state_mut().combat.mobs.push(mob);
        for (intent, reservation) in [(Intent::ChallengeMob(0), 0), (Intent::JoinBattle(0), 725)] {
            assert_eq!(
                App::stamp_tactics(&client.state(), intent),
                Intent::Tactics(TacticalIntent::Engage {
                    mob: 0,
                    generation: 21,
                    reservation,
                    revision: 8
                })
            );
        }
    }

    #[test]
    fn deployment_stamps_the_match_and_revision_and_respects_consent() -> Result<(), &'static str> {
        let (mut client, _) = joined();
        let mut b = encounter();
        b.phase = proto::BattlePhase::Placement;
        b.revision = 42;
        b.board_id = kernel::BoardId(1);
        let last = CellCoord::new(12, 12);
        b.placement_slots[5] = last;
        b.walkable_mask[12] = 1 << 12;
        client.receive(Reply::BattleUpdate(Some(b.clone())), 0);
        let s = client.state();
        let click = s.tile_intent(last).ok_or("sixth pad")?;
        assert_eq!(s.tile_intent(b.units[0].pos), None);
        assert_eq!(s.tile_intent(b.red_slots[0]), None);
        for (intent, op) in [
            (click, Deployment::Place(last)),
            (Intent::CombatReady, Deployment::Ready),
            (Intent::CombatUnready, Deployment::Unready),
        ] {
            assert_eq!(
                App::stamp_tactics(&s, intent),
                Intent::Tactics(TacticalIntent::Deploy(b.battle_id, 42, op))
            );
        }
        b.ready_mask = 1;
        b.hero_turn = false;
        client.receive(Reply::BattleUpdate(Some(b)), 0);
        assert_eq!(client.state().tile_intent(last), None);
        Ok(())
    }
}
