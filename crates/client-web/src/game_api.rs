//! WASM queries and commands for combat and travel.
use super::{Game, Intent, JsResult, SpellEffect, effect_code, hud, world_state};
use wasm_bindgen::prelude::wasm_bindgen;
#[wasm_bindgen]
impl Game {
    /// Normalized jaw aperture for the current speaker. A late viseme for
    /// the previous actor must never move the face in the new close-up.
    pub fn set_npc_mouth(&self, id: u8, open: f32) {
        self.0.borrow_mut().world.state_mut().camera.mouth(id, open);
    }

    /// Host-interpolated time, regional phenomenon, normalized strength and lamps.
    pub fn set_environment(
        &self,
        day_phase_permille: f32,
        weather_code: u8,
        weather_intensity: f32,
        lanterns_on: bool,
    ) {
        if day_phase_permille.is_finite() && weather_intensity.is_finite() {
            self.0.borrow_mut().world.state_mut().zone.climate = [
                day_phase_permille.clamp(0., 999.999),
                f32::from(weather_code.min(3)),
                weather_intensity.clamp(0., 1.),
                f32::from(lanterns_on),
            ];
        }
    }

    /// Switch the local arena display without changing aim or sending an intent.
    pub fn toggle_tactical_mode(&self) {
        let mut app = self.0.borrow_mut();
        let mut s = app.world.state_mut();
        if s.combat.battle.is_some() {
            s.combat.tactics.toggle_style();
        }
    }

    /// The local display preference survives leaving a fight.
    pub fn is_tactical_mode(&self) -> bool {
        self.0.borrow().world.state().combat.tactics.tactical()
    }

    /// Disarm even a self-only spell. No gameplay action is dispatched.
    pub fn cancel_selection(&self) -> bool {
        self.0.borrow_mut().world.state_mut().cancel_selection()
    }

    /// Validate the actual pointer press against the latest snapshot.
    pub fn combat_click(&self, x: i32, y: i32) -> JsResult<bool> {
        self.0.borrow_mut().combat_click(x, y)
    }

    /// Hovered patrol or 255 when off a challengeable model.
    pub fn patrol_hover(&self) -> u8 {
        self.0
            .borrow()
            .world
            .state()
            .combat
            .tactics
            .patrol_hover
            .unwrap_or(255)
    }

    /// Localized group name, roster and guaranteed XP, separated by newlines.
    pub fn patrol_info(&self, id: usize) -> String {
        let app = self.0.borrow();
        let s = app.world.state();
        let Some(m) = s.combat.mobs.iter().find(|m| usize::from(m.id) == id) else {
            return String::new();
        };
        let locale = s.ui.locale;
        let (key, xp) = if let Some(spec) = sim_core::ROAMING_MOBS.get(id) {
            (spec.key, spec.loot().xp_gained)
        } else {
            (
                sim_core::MobKind::ALL[usize::from(m.kind)].name_key(m.id, true),
                sim_core::sanctuary_loot(m.id).map_or(0, |loot| loot.xp_gained),
            )
        };
        let mut info = crate::locales::translate(locale, key).to_owned();
        for (i, u) in m
            .pack
            .members
            .iter()
            .take(usize::from(m.pack.count))
            .enumerate()
        {
            let Some(k) = sim_core::MobKind::ALL.get(usize::from(u.kind)) else {
                continue;
            };
            info.push('\n');
            if u.archmonster != 0 {
                info.push('★');
            }
            info.push_str(crate::locales::translate(locale, k.name_key(m.id, i == 0)));
            info.push(' ');
            info.push_str(&u.level.to_string());
        }
        info.push('\n');
        info.push_str(&xp.to_string());
        info.push(' ');
        info.push_str(&m.pack.level.to_string());
        info
    }

    /// Invalidate the HTML bar only when the room or the selection changes.
    pub fn combat_revision(&self) -> u32 {
        self.0.borrow().world.state().combat.tactics.revision
    }

    /// Saved level and outstanding request flag, followed in battle by
    /// turn, hero control, selected slot (255 means none), defeat, phase,
    /// local and acting slots, enemy playback flag, challenge ID and status, optional victory loot,
    /// saved XP and team summary since the first observed snapshot.
    pub fn combat_stats(&self) -> Vec<u32> {
        let app = self.0.borrow();
        let s = app.world.state();
        let t = &s.combat.tactics;
        let mut stats = vec![
            s.hero.progression.level.into(),
            u32::from(t.pending.is_some()),
        ];
        if let Some(b) = &s.combat.battle {
            let lost = !t.result_pending()
                && b.phase == proto::BattlePhase::Finished
                && !b.victory
                && b.outcome.is_none()
                && !crate::dungeon::chest_victory(b);
            stats.extend([
                u32::from(b.turn.max(1)),
                u32::from(b.hero_turn),
                u32::from(t.selected_spell.unwrap_or(255)),
                u32::from(lost),
                b.phase as u32,
                s.ally_slot(s.hero.local.id).into(),
                t.displayed_actor(b.active_unit).into(),
                u32::from(t.enemy_playback),
                b.challenge_id.into(),
                b.challenge_status.into(),
            ]);
            if let Some(r) = b.outcome.filter(|_| !t.result_pending()) {
                stats.extend([
                    r.xp_gained,
                    u32::try_from(r.kamas_gained).unwrap_or(u32::MAX),
                    r.region_seal as u32,
                    u32::from(t.level_up),
                    r.progression.xp,
                ]);
                stats.extend(t.summary);
            } else if !t.result_pending() && (b.victory || crate::dungeon::chest_victory(b)) {
                // XP presence signals victory. Only the authenticated chest has the amounts.
                stats.extend([0, 0, 0, 0, s.hero.progression.xp]);
                stats.extend(t.summary);
            }
        }
        stats
    }

    /// Preserve the entire saved 64-bit balance as a JS `BigInt`.
    pub fn sunmarks(&self) -> u64 {
        self.0.borrow().world.state().hero.progression.kamas
    }

    /// Refresh the display from an authenticated altar or quest receipt.
    pub fn wallet(&self, kamas: u64, seals: &[u16], level: u16, xp: u32) -> JsResult {
        let mut app = self.0.borrow_mut();
        let mut state = app.world.state_mut();
        if state
            .combat
            .battle
            .as_ref()
            .is_none_or(crate::dungeon::chest_victory)
        {
            state.hero.progression.seals = seals.try_into().map_err(|_| "invalid seals")?;
            state.hero.progression.kamas = kamas;
            if level != 0 {
                state.hero.progression.level = level;
                state.hero.progression.xp = xp;
            }
            state.combat.tactics.changed();
        }
        Ok(())
    }

    /// Current authoritative space, including Dawnbreak (2).
    pub fn space(&self) -> u8 {
        self.0.borrow().world.state().zone.space as u8
    }

    /// Local cartography key of the current authoritative zone.
    pub fn local_map_id(&self) -> String {
        crate::zone_view::descriptor(self.0.borrow().world.state().zone.space)
            .local_map_id
            .into()
    }

    /// Whether this space offers the world atlas alongside local cartography.
    pub fn shows_world_atlas_toggle(&self) -> bool {
        crate::zone_view::descriptor(self.0.borrow().world.state().zone.space)
            .shows_world_atlas_toggle
    }

    /// Request a crossing. Only a world snapshot can move the hero.
    pub fn travel_dawnbreak(&self, to_mainland: bool) -> JsResult {
        self.0
            .borrow_mut()
            .travel(Intent::TravelDawnbreak { to_mainland })
    }

    /// Request the full dungeon or its short rehearsal at the gate.
    pub fn enter_crypt(&self, rehearsal: bool) -> JsResult {
        let mut app = self.0.borrow_mut();
        let s = app.world.state();
        if s.net.online
            && crate::zone_view::island(s.zone.space)
            && s.combat.battle.is_none()
            && s.combat.tactics.pending.is_none()
        {
            return app.challenge(
                if rehearsal {
                    sim_core::CRYPT_REHEARSAL
                } else {
                    sim_core::SILENT_CRYPT
                },
                false,
            );
        }
        Ok(())
    }

    /// Distinguish a replay from a rehearsal even if neither awards XP.
    pub fn encounter_id(&self) -> Option<u8> {
        self.0
            .borrow()
            .world
            .state()
            .combat
            .battle
            .as_ref()
            .map(|b| b.mob_id)
    }

    /// One-based room, or zero outside the Silent Crypt.
    pub fn crypt_room(&self) -> u8 {
        self.0
            .borrow()
            .world
            .state()
            .combat
            .battle
            .as_ref()
            .and_then(proto::BattleSnapshot::crypt_hazards)
            .map_or(0, |h| h.0)
    }

    /// Station in reach, even when the optional quest lesson needs a sample.
    pub fn workshop_receipt(&self) -> Option<u8> {
        self.0.borrow_mut().world.state_mut().ui.workshop.take()
    }

    /// Screen coordinates for the ten residents and seven station glyphs.
    #[expect(
        clippy::cast_precision_loss,
        reason = "Canvas dimensions fit in 24 bits"
    )]
    pub fn island_glyphs(&self) -> Vec<i32> {
        let app = self.0.borrow();
        let s = app.world.state();
        let mut points = Vec::new();
        if s.combat.battle.is_some()
            || s.hero.preview.is_some()
            || !crate::zone_view::island(s.zone.space)
        {
            return points;
        }
        let (w, h) = (
            app.hud.canvas.client_width(),
            app.hud.canvas.client_height(),
        );
        let vp = s.camera.view_proj(w as f32 / h.max(1) as f32);
        let npcs = s
            .residents()
            .map(|(_, p, _, _)| p + bevy_math::Vec3::Y * 0.68);
        let stations = sim_core::dawnbreak_map::WORKSHOPS
            .iter()
            .map(|w| world_state::position(w.pos));
        for (i, p) in (0..).zip(npcs.chain(stations)) {
            if p.distance_squared(s.hero.local.pos) < 18. * 18.
                && let Some((x, y)) = hud::head_pixel(vp, p, w, h)
            {
                points.extend([i, x, y]);
            }
        }
        points
    }

    /// The chat sender's current region tag.
    pub fn region(&self) -> u8 {
        self.0.borrow().world.state().zone.region as u8
    }

    /// Current health, cap, guard, action, movement, Ley, maximum Ley,
    /// allied flag, status turns, tile ID, lock, dodge, regional tier,
    /// four resistances biased by 100, authoritative HP and shield,
    /// facing, flags, AP/MP bonuses, four mastery percentages, species or
    /// 255, unowned flag, class or 255, initiative and champion code
    /// (named archmonster, plus eight for a leader).
    pub fn combat_unit(&self, id: usize) -> Vec<u32> {
        let app = self.0.borrow();
        let s = app.world.state();
        let Some(b) = &s.combat.battle else {
            return vec![];
        };
        let Some((u, pose)) = b.units.get(id).zip(s.combat.tactics.visual.get(id)) else {
            return vec![];
        };
        let res = u
            .kind
            .map_or([0; 4], sim_core::MobKind::resistances)
            .map(|r| u32::from((r + 100).unsigned_abs()));
        vec![
            pose.hp,
            u.max_hp,
            pose.shield,
            u.ap.into(),
            u.mp.into(),
            u.lp.into(),
            u.max_lp.into(),
            u32::from(u.team == kernel::Team::Ally),
            u.status.burning.into(),
            u.status.poisoned.into(),
            u.status.rooted.into(),
            u32::try_from(u.pos.y * 13 + u.pos.x).unwrap_or(255),
            u.lock.into(),
            u.dodge.into(),
            if u.level == 0 {
                crate::zone_view::enemy_level(b.mob_id, u.kind)
            } else {
                u.level.into()
            },
            res[0],
            res[1],
            res[2],
            res[3],
            u.hp,
            u.shield,
            u.facing as u32,
            u.status.flags.into(),
            u.points[0].into(),
            u.points[1].into(),
            u.mastery[0].into(),
            u.mastery[1].into(),
            u.mastery[2].into(),
            u.mastery[3].into(),
            u.kind.map_or(255, |k| k as u32),
            u32::from(u.owner.is_none()),
            u.class.map_or(255, |c| c.0.into()),
            u.initiative.into(),
            u32::from(u.archmonster) + 8 * u32::from(u.leader),
        ]
    }

    /// Local frozen book, including remaining cooldown and casts this turn.
    pub fn combat_spell(&self, slot: u8) -> Vec<u16> {
        let app = self.0.borrow();
        let s = app.world.state();
        let Some(u) = s
            .combat
            .battle
            .as_ref()
            .and_then(|b| b.units.get(usize::from(s.ally_slot(s.hero.local.id))))
        else {
            return vec![];
        };
        let Some(sp) = u.equipped_spell(slot) else {
            return vec![];
        };
        let damage = u16::try_from(u.spell_damage(sp)).unwrap_or(u16::MAX);
        vec![
            sp.ap_cost.into(),
            sp.lp_cost.into(),
            sp.min_range.into(),
            sp.max_range.into(),
            effect_code(sp.effect).into(),
            damage,
            sp.shield,
            sp.heal,
            sp.id.into(),
            if let SpellEffect::Push(n) = sp.effect {
                n.into()
            } else {
                0
            },
            sp.element as u16,
            u.book.cooldown[usize::from(slot)].into(),
            u.book.casts[usize::from(slot)].into(),
        ]
    }

    /// Cache key for the forecast only. A pointer move need not rebuild the spell cards.
    pub fn combat_hover(&self) -> u8 {
        self.0
            .borrow()
            .world
            .state()
            .combat
            .tactics
            .hover
            .and_then(|p| u8::try_from(p.y * 13 + p.x).ok())
            .unwrap_or(255)
    }

    /// Local hover data, recomputed only on tile, locale or action changes.
    pub fn combat_forecast(&self) -> Vec<u32> {
        self.0.borrow().world.state().forecast()
    }

    /// Spell slots 0..3, then the name of the unit at index minus four.
    pub fn combat_name(&self, index: usize) -> String {
        let app = self.0.borrow();
        let s = app.world.state();
        let key = if index < 4 {
            sim_core::class_spells(s.hero.local.class).map(|k| k[index].key)
        } else {
            let Some(b) = &s.combat.battle else {
                return String::new();
            };
            let Some(u) = b.units.get(index - 4) else {
                return String::new();
            };
            if let Some(hero) = s
                .heroes()
                .find(|h| Some(h.id) == u.owner && !h.name.is_empty())
            {
                return hero.name.clone();
            }
            if let Some(name) = u.kind.and_then(|k| crate::zone_view::species(k as u8)) {
                return name.into();
            }
            u.mob_name_key(b.mob_id).or(Some("hero"))
        };
        crate::locales::translate(s.ui.locale, key.unwrap_or_default()).into()
    }

    /// Translate dynamic combat labels from the same five-locale catalog.
    pub fn label(&self, key: &str) -> String {
        crate::locales::translate(self.0.borrow().world.state().ui.locale, key).into()
    }

    /// Clockwise from north. Reuse the turn, placement and pending checks.
    pub fn face_direction(&self, direction: u8) -> JsResult {
        if direction < 4 {
            self.0.borrow_mut().combat_action(13 + direction)?;
        }
        Ok(())
    }

    /// Slots 0..9, end turn, retreat or dismiss the terminal receipt.
    pub fn combat_action(&self, action: u8) -> JsResult {
        self.0.borrow_mut().combat_action(action)
    }

    /// Project each event to CSS pixels: kind plus 256 per unit, amount, age in ms.
    #[expect(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        reason = "CSS dimensions fit in 24 bits and burst ages are bounded by 1.1 seconds"
    )]
    pub fn combat_floaters(&self) -> Vec<i32> {
        let app = self.0.borrow();
        let s = app.world.state();
        let mut out = vec![];
        if s.combat.battle.is_some() {
            let c = &app.hud.canvas;
            let (w, h) = (c.client_width(), c.client_height());
            let vp = s.camera.view_proj(w as f32 / h.max(1) as f32);
            hud::plate_anchors(&s, vp, w, h, &mut out);
            hud::forecast_anchors(&s, vp, w, h, &mut out);
            for fx in &s.combat.tactics.bursts {
                if !matches!(
                    fx.kind,
                    world_state::Impact::Departure | world_state::Impact::Area
                ) && fx.age >= 0.
                    && let Some((x, y)) = hud::head_pixel(vp, fx.pos, w, h)
                {
                    out.extend([
                        x,
                        y,
                        fx.kind as i32 | (i32::from(fx.unit) << 8),
                        i32::try_from(fx.amount).unwrap_or(i32::MAX),
                        (fx.age * 1000.) as i32,
                    ]);
                }
            }
        }
        out
    }
}
