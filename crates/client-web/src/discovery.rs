//! Numeric views of authoritative data for the DOM. Keep match IDs in Rust.
use crate::{
    Game, Intent, JsResult, camera,
    world_state::{ROOM_PACK, quarry},
};
use proto::{Access, TacticalIntent as Action};
use wasm_bindgen::prelude::wasm_bindgen;

#[wasm_bindgen]
impl Game {
    /// One presentation sample. The flight path and clock belong to the page.
    #[expect(
        clippy::too_many_arguments,
        reason = "Scalar WASM boundary avoids a per-frame heap transfer"
    )]
    pub fn set_flyover(
        &self,
        x: f32,
        y: f32,
        z: f32,
        yaw: f32,
        pitch: f32,
        distance: f32,
        weight: f32,
    ) {
        let mut app = self.0.borrow_mut();
        let mut s = app.world.state_mut();
        let home = s.hero.local.pos + bevy_math::Vec3::Y * 1.05;
        if weight <= 0. || (s.net.online && s.combat.battle.is_none() && s.hero.preview.is_none()) {
            s.camera.flyover(
                home,
                bevy_math::Vec3::new(x, y, z),
                [yaw, pitch, distance],
                weight,
            );
        }
    }

    /// World metres. Use exactly the path prediction and reconciliation of a ground click.
    pub fn walk_to_world(&self, x: f32, z: f32) -> JsResult<bool> {
        let mut app = self.0.borrow_mut();
        let s = app.world.state();
        if !x.is_finite()
            || !z.is_finite()
            || !s.net.online
            || s.hero.local.aboard
            || s.hero.preview.is_some()
            || s.combat.battle.is_some()
            || s.net.pending_travel.is_some()
            || s.combat.tactics.pending.is_some()
        {
            return Ok(false);
        }
        let (x_mm, z_mm) = (camera::millimeters(x), camera::millimeters(z));
        if sim_core::FreeWorldMap::nearest_walkable_cell(s.zone.space, x_mm, z_mm).is_none() {
            return Ok(false);
        }
        app.input.clear();
        app.send(Intent::MoveTo { x_mm, z_mm })?;
        Ok(true)
    }

    /// Mount number under the local hero, or zero on foot.
    pub fn mounted(&self) -> u8 {
        let app = self.0.borrow();
        let ride = app.world.state().hero.local.ride;
        ride.active().map_or(0, |m| m as u8)
    }

    /// Ask to mount or dismount. The room decides and replies in the snapshot.
    pub fn toggle_mount(&self) -> JsResult {
        self.0.borrow_mut().send(Intent::ToggleMount)
    }

    /// Current patrol position in metres, including its movement since map export.
    pub fn patrol_position(&self, id: u8) -> Vec<f32> {
        let app = self.0.borrow();
        let s = app.world.state();
        if let Some(m) = s.combat.mobs.iter().find(|m| m.alive && m.id == id) {
            return vec![camera::meters(m.pos.x_mm), camera::meters(m.pos.z_mm)];
        }
        vec![]
    }

    /// Closest Ley Herb that can be picked right now, in metres.
    pub fn herb_position(&self) -> Vec<f32> {
        let app = self.0.borrow();
        let s = app.world.state();
        let hero = s.hero.local.pos;
        sim_core::harvest_sites(s.zone.space)
            .iter()
            .filter(|n| {
                n.kind == sim_core::HarvestKind::LeyHerb
                    && s.zone.harvest_ready_mask & (1 << n.id) != 0
            })
            .map(|n| crate::world_state::position(n.pos) - hero)
            .min_by(|a, b| a.length_squared().total_cmp(&b.length_squared()))
            .map_or_else(Vec::new, |d| vec![d.x + hero.x, d.z + hero.z])
    }

    /// A site number selects a rendered speaker. 255 releases the camera.
    pub fn focus_speaker(&self, site: u8) {
        let mut app = self.0.borrow_mut();
        let mut s = app.world.state_mut();
        if site != 255 && (s.combat.battle.is_some() || s.hero.preview.is_some()) {
            return;
        }
        let mut actor = site;
        let speaker = if site == 255 {
            None
        } else if crate::zone_view::island(s.zone.space) {
            s.view()
                .residents()
                .find(|&(id, ..)| site == if id == 0 { 4 } else { id + 8 })
                .map(|v| v.1)
        } else if site == 20 {
            // The same turn-in is also available at unstaffed story stands.
            crate::world_state::STORY_CAST
                .into_iter()
                .zip(20..)
                .find(|&((x, z), _)| s.view().near_stand(x, z))
                .map(|(p, id)| {
                    actor = id;
                    crate::world_state::ground(s.zone.space, p)
                })
        } else {
            s.view().sites().find(|v| v.0 == site).map(|v| v.1)
        };
        let here = s.hero.local.pos;
        if speaker.is_none() {
            actor = 255;
        }
        let feet = speaker.filter(|_| !s.ui.reduced_motion);
        s.camera.dialogue(actor, feet, here);
        // The story step panel can initiate a visit without use_poi.
        // Release is always local, including after a lost connection.
        if site == 20 && s.net.online {
            let _ = app.halt_for_site();
        }
    }

    /// Ticks, consent, access, public rounds, reward, tier, board, rotation and unit order.
    pub fn formation(&self) -> Vec<u16> {
        let app = self.0.borrow();
        let s = app.world.state();
        let Some(b) = &s.combat.battle else {
            return vec![];
        };
        let mut data = vec![
            b.placement_ticks,
            b.ready_mask.into(),
            b.access.into(),
            u16::from(b.watchable),
            b.reward_track.into(),
            b.resonance_tier.into(),
            b.board_id.0.into(),
            b.rotation.into(),
        ];
        data.extend(b.timeline.iter().copied().map(u16::from));
        data
    }

    /// Marker, stars, seats, ticks, joinable, public, access, champion and reach.
    pub fn pack_status(&self, id: u8) -> Vec<u16> {
        let app = self.0.borrow();
        let s = app.world.state();
        if s.combat.battle.is_some() || s.hero.preview.is_some() {
            return vec![];
        }
        let marker = if id == 255 {
            s.combat.mobs.iter().find(|m| {
                m.alive && m.in_combat && (m.joinable || m.pack.watchable) && s.in_reach(**m)
            })
        } else {
            s.combat.mobs.iter().find(|m| m.id == id && m.alive)
        };
        let Some(m) = marker else { return vec![] };
        let p = &m.pack;
        vec![
            m.id.into(),
            p.stars.into(),
            p.seats.into(),
            p.ticks_left,
            u16::from(m.joinable),
            u16::from(p.watchable),
            p.access.into(),
            p.members[0].archmonster.into(),
            u16::from(s.in_reach(*m)),
        ]
    }

    /// Hovered patrol, 254 for the chamber pack, or 255 off every body.
    pub fn patrol_hover(&self) -> u8 {
        let app = self.0.borrow();
        app.world.state().combat.tactics.patrol_hover.unwrap_or(255)
    }

    /// Fight a pack or walk toward it. False means it is still out of reach.
    pub fn engage(&self, id: u8) -> JsResult<bool> {
        let mut app = self.0.borrow_mut();
        let s = app.world.state();
        if !s.net.online
            || s.hero.preview.is_some()
            || s.combat.battle.is_some()
            || s.combat.tactics.pending.is_some()
        {
            return Ok(true);
        }
        app.engage(id)
    }

    /// Localized pack name, one line per fighter with name, level, species and
    /// room health when known, then the guaranteed XP and the combined level.
    pub fn patrol_info(&self, id: u8) -> String {
        let app = self.0.borrow();
        let s = app.world.state();
        let text = |kind: u8, leader| {
            sim_core::MobKind::ALL
                .get(usize::from(kind))
                .map_or("", |k| {
                    crate::locales::translate(s.ui.locale, k.name_key(id, leader))
                })
        };
        let mut info = String::new();
        let mut line = |mark: &str, name: &str, numbers: &[u32]| {
            info.push_str(mark);
            info.push_str(name);
            for n in numbers {
                info.push(' ');
                info.push_str(&n.to_string());
            }
            info.push('\n');
        };
        if let Some(v) = s.combat.room.as_ref().filter(|_| id == ROOM_PACK) {
            line("", quarry(v).next().map_or("", |m| text(m.0, true)), &[]);
            for (i, &(kind, _, hp)) in quarry(v).enumerate() {
                // A chamber deploys every enemy at level one and scales its health.
                line("", text(kind, i == 0), &[1, kind.into(), hp]);
            }
            line(
                "",
                "0",
                &[u32::try_from(quarry(v).count()).unwrap_or_default()],
            );
        } else if let Some(m) = s.combat.mobs.iter().find(|m| m.id == id) {
            let (name, xp) = match sim_core::ROAMING_MOBS.get(usize::from(id)) {
                Some(spec) => (
                    crate::locales::translate(s.ui.locale, spec.key),
                    spec.loot().xp_gained,
                ),
                None => (
                    text(m.kind, true),
                    sim_core::sanctuary_loot(id).map_or(0, |loot| loot.xp_gained),
                ),
            };
            line("", name, &[]);
            let crew = &m.pack.members[..usize::from(m.pack.count).min(4)];
            for (i, u) in crew.iter().enumerate() {
                let mark = if u.archmonster == 0 { "" } else { "★" };
                line(mark, text(u.kind, i == 0), &[u.level.into(), u.kind.into()]);
            }
            line("", &xp.to_string(), &[m.pack.level.into()]);
        }
        info
    }

    /// 255 cancels a spectator subscription.
    pub fn pack_action(&self, id: u8, watch: bool) -> JsResult {
        let mut app = self.0.borrow_mut();
        let s = app.world.state();
        if s.combat.battle.is_some()
            || s.combat.subscription.is_some()
            || s.combat.tactics.pending.is_some()
        {
            return Ok(());
        }
        if id == 255 {
            return app.send(Intent::Tactics(Action::Watch(None)));
        }
        let Some(m) = s
            .combat
            .mobs
            .iter()
            .find(|m| m.id == id && m.in_combat && s.in_reach(**m))
        else {
            return Ok(());
        };
        if watch && m.pack.watchable {
            let key = kernel::MatchId(m.pack.reservation);
            return app.send(Intent::Tactics(Action::Watch(Some((id, key)))));
        }
        if !watch && m.joinable {
            return app.challenge(id, true);
        }
        Ok(())
    }

    /// Mob and delayed turn, followed by public actor tuples only.
    pub fn public_round(&self) -> Vec<u32> {
        let app = self.0.borrow();
        let s = app.world.state();
        let Some(id) = s.combat.watching else {
            return vec![];
        };
        let mut data = vec![id.into()];
        if let Some(r) = &s.combat.audience {
            data.push(r.turn.into());
            for &(actor, class, kind, p, hp) in &r.actors {
                data.extend([
                    actor.into(),
                    class.map_or(255, |c| c.0.into()),
                    kind.unwrap_or(255).into(),
                    u32::try_from(13 * p.y + p.x).unwrap_or(255),
                    hp,
                ]);
            }
        }
        data
    }

    /// Bind host controls to the current reservation. Admission remains server-owned.
    pub fn host_action(&self, code: u8, value: u64) -> JsResult {
        let mut app = self.0.borrow_mut();
        let s = app.world.state();
        let Some(b) = &s.combat.battle else {
            return Ok(());
        };
        if s.combat.tactics.pending.is_some()
            || b.phase != proto::BattlePhase::Placement
            || s.ally_slot(s.hero.local.id) != 0
        {
            return Ok(());
        }
        let key = b.battle_id;
        let access = [
            Access::Open,
            Access::Friends,
            Access::Invite,
            Access::Closed,
        ];
        let op = match code {
            0..=3 => Action::Policy(key, access[usize::from(code)], value != 0),
            4 => Action::Invite(key, kernel::CharId(value)),
            5 => Action::Companion(
                key,
                u8::try_from(value)
                    .ok()
                    .map(kernel::ClassId)
                    .filter(|c| c.playable()),
            ),
            6 => Action::LootTrack(key, value != 0),
            _ => return Ok(()),
        };
        app.send(Intent::Tactics(op))
    }

    /// Lens intents: 0 pans by view heights, 1 recenters on the action, 2 picks the
    /// follow profile `x`, 3 centers on fighter `x`, 4 zooms by `x` metres. Return
    /// the lens state: placement, intelligent, locked or held by the player.
    pub fn combat_camera(&self, op: u8, x: f32, y: f32) -> u8 {
        let mut app = self.0.borrow_mut();
        let mut s = app.world.state_mut();
        if let Some(b) = &s.combat.battle
            && (x + y).is_finite()
        {
            match op {
                0 => s.camera.pan(x, y),
                1 => s.camera.recenter(),
                2 => s.camera.profile(u8::from(x > 0.5) + u8::from(x > 1.5)),
                4 => s.camera.zoom(x),
                3 => {
                    if let Some(u) = b.units.iter().find(|u| (f32::from(u.id) - x).abs() < 0.5) {
                        let pose = s.combat.tactics.visual[usize::from(u.id) & 7];
                        s.camera.look_at(pose.pos);
                    }
                }
                _ => {}
            }
        }
        s.camera.fight_mode() as u8
    }

    /// Board display: 0 cycles the tactical view, 1 cycles the occluders, anything
    /// else only reads. Return the tactical mode plus three times the occlusion.
    /// The local choice outlives a fight. No intent leaves the tab.
    pub fn board_view(&self, op: u8) -> u8 {
        let mut app = self.0.borrow_mut();
        let mut s = app.world.state_mut();
        let fighting = s.combat.battle.is_some();
        let tactics = &mut s.combat.tactics;
        match op {
            0 if fighting => tactics.cycle_tactical(),
            1 if fighting => tactics.cycle_occlusion(),
            _ => {}
        }
        tactics.view.tactical as u8 + 3 * tactics.view.occlusion as u8
    }

    /// Point at a fighter from its card, or release the card with 255. With
    /// `act` and an armed spell, send the intent of a click on its tile.
    pub fn combat_card(&self, id: u8, act: bool) -> JsResult<bool> {
        let mut app = self.0.borrow_mut();
        app.world.state_mut().combat.tactics.card = (id < 8).then_some(id);
        let s = app.world.state();
        let intent = s
            .combat
            .battle
            .as_ref()
            .and_then(|b| b.units.get(usize::from(id)))
            .filter(|_| act && s.combat.tactics.selected_spell.is_some())
            .and_then(|u| s.tile_intent(u.pos));
        let Some(intent) = intent else {
            return Ok(false);
        };
        app.send(intent)?;
        Ok(true)
    }

    /// Six allied, then six hostile deployment tiles in assignment order.
    pub fn deployment(&self) -> Vec<u8> {
        let app = self.0.borrow();
        let s = app.world.state();
        s.combat.battle.as_ref().map_or_else(Vec::new, |b| {
            b.placement_slots
                .iter()
                .chain(&b.red_slots)
                .map(|p| u8::try_from(13 * p.y + p.x).unwrap_or(255))
                .collect()
        })
    }

    /// Request a deployment tile. The room validates it like a board click.
    pub fn deploy(&self, tile: u8) -> JsResult {
        let mut app = self.0.borrow_mut();
        let s = app.world.state();
        let cell = kernel::CellCoord::new(i16::from(tile % 13), i16::from(tile / 13));
        let ready = s.can_place(cell) && s.combat.tactics.pending.is_none();
        if let Some(intent) = ready.then(|| s.tile_intent(cell)).flatten() {
            app.send(intent)?;
        }
        Ok(())
    }

    /// Room ticks left in a shared turn right now, or zero without a deadline.
    pub fn turn_clock(&self) -> u16 {
        let app = self.0.borrow();
        let s = app.world.state();
        s.combat.battle.as_ref().map_or(0, |b| {
            s.combat.tactics.turn_left(b, crate::runtime::now_ms())
        })
    }
}
