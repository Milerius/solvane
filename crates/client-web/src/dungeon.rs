//! Dungeon and mainland commands share the world's sequenced intent channel.
use crate::{Game, Intent, JsResult};
use wasm_bindgen::prelude::wasm_bindgen;

#[wasm_bindgen]
impl Game {
    /// Flags, crossed mask, proximity action, tower, HP, max HP, enemies, pending.
    pub fn room_stats(&self) -> Vec<u32> {
        let app = self.0.borrow();
        let s = app.world.state();
        let Some(v) = &s.combat.room else {
            return vec![];
        };
        let (hp, max) =
            crate::world_state::seat(v, s.hero.local.id).map_or((0, 0), |(_, hp, max)| (hp, max));
        let action = match s.room_action() {
            Some(Intent::EngagePack { .. }) => 1,
            Some(Intent::OpenBossChest { .. }) => 2,
            _ => 0,
        };
        vec![
            v.flags.into(),
            v.crossed.into(),
            action,
            u32::from(v.belfry()),
            hp,
            max,
            u32::try_from(
                v.pack
                    .iter()
                    .filter(|p| sim_core::spine::room(p.1) == v.flags & 3)
                    .count(),
            )
            .unwrap_or_default(),
            u32::from(s.combat.tactics.pending.is_some()),
        ]
    }

    /// Keep the authoritative stamp in Rust for the button and both keys.
    pub fn room_interact(&self) -> JsResult {
        let mut app = self.0.borrow_mut();
        if app.world.state().combat.room.is_some() {
            app.interact()?;
        }
        Ok(())
    }

    /// Drain each committed receipt once. Item keys contain no whitespace.
    pub fn take_boss_loot(&self) -> String {
        std::mem::take(&mut self.0.borrow_mut().world.state_mut().combat.loot)
    }

    /// Live character ID for a nearby player's Join command.
    pub fn dungeon_host(&self) -> u64 {
        let app = self.0.borrow();
        let s = app.world.state();
        let host = s
            .combat
            .battle
            .as_ref()
            .and_then(|b| b.units.first()?.owner);
        host.unwrap_or(s.hero.local.id).0
    }

    /// The server checks reach, unlocks and key stock again at Ready.
    pub fn descend(&self, mob: u8, tier: u8) -> JsResult {
        if kernel::dungeon::key(mob).is_none() || tier > 3 {
            return Err("invalid dungeon".into());
        }
        self.admit(Intent::Descend { mob, tier })
    }

    /// Join the named host before either player has readied.
    pub fn join_dungeon(&self, host: u64) -> JsResult {
        self.admit(Intent::JoinDungeon(kernel::CharId(host)))
    }

    /// Send only the recipe code. Healing and consumption are authoritative.
    pub fn use_tonic(&self, code: u8) -> JsResult {
        let mut app = self.0.borrow_mut();
        let s = app.world.state();
        if let Some(v) = &s.combat.room {
            if v.flags & 4 != 0
                && v.chest.is_none()
                && s.combat.tactics.pending.is_none()
                && kernel::dungeon::TONICS.iter().any(|t| t.0 == code)
            {
                app.send(Intent::UseTonic(code))?;
            }
            return Ok(());
        }
        let Some(b) = &s.combat.battle else {
            return Ok(());
        };
        if b.hero_turn
            && b.phase == proto::BattlePhase::Active
            && b.resonance_tier > 0
            && !s.combat.tactics.enemy_playback
            && s.combat.tactics.pending.is_none()
            && b.tonic_mask & (1 << s.ally_slot(s.hero.local.id)) == 0
            && kernel::dungeon::TONICS.iter().any(|t| t.0 == code)
        {
            app.send(Intent::UseTonic(code))?;
        }
        Ok(())
    }

    /// Room, phase, tier, pulse, exposure, ready and tonic bits, signed pillar,
    /// then the thirteen authoritative warning rows. Missing pillars use -2.
    pub fn dungeon_stats(&self) -> Vec<i16> {
        let app = self.0.borrow();
        let s = app.world.state();
        let Some(b) = &s.combat.battle else {
            return vec![];
        };
        let p = b.active_pillar.unwrap_or(kernel::CellCoord::new(-2, -2));
        let mut out = vec![
            b.dungeon_room.into(),
            b.boss_phase.into(),
            b.resonance_tier.into(),
            b.pulse.into(),
            b.exposed.into(),
            b.ready_mask.into(),
            b.tonic_mask.into(),
            p.x,
            p.y,
        ];
        out.extend(
            b.warning
                .map(|row| i16::try_from(row & 8191).unwrap_or_default()),
        );
        out
    }

    /// Query the last acknowledged location, never the predicted destination.
    pub fn story_near(&self, x: i32, z: i32) -> bool {
        self.0.borrow().world.state().near_story(x, z)
    }

    /// Request durable step evidence at the current stand.
    pub fn story_step(&self, code: u8) -> JsResult {
        let mut app = self.0.borrow_mut();
        let s = app.world.state();
        if s.ui.story.is_none() && s.combat.battle.is_none() && s.net.online {
            app.send(Intent::StoryStep(code))?;
        }
        Ok(())
    }

    /// Wait for reconciliation before refreshing the character sheet.
    pub fn story_pending(&self) -> bool {
        self.0.borrow().world.state().ui.story.is_some()
    }
}

impl Game {
    fn admit(&self, intent: Intent) -> JsResult {
        let mut app = self.0.borrow_mut();
        let s = app.world.state();
        if s.net.online && s.combat.battle.is_none() && s.combat.tactics.pending.is_none() {
            app.send(intent)?;
        }
        Ok(())
    }
}

// A managed run stores a personal chest instead of a patrol reward. Wipes
// and retreats must never surface the player's most recent saved chest.
pub(crate) fn chest_victory(b: &proto::BattleSnapshot) -> bool {
    b.phase == proto::BattlePhase::Finished
        && kernel::dungeon::key(b.mob_id).is_some()
        && b.outcome.is_none()
        && b.units
            .iter()
            .any(|u| u.team == kernel::Team::Ally && u.hp > 0)
        && !b
            .units
            .iter()
            .any(|u| u.team == kernel::Team::Enemy && u.hp > 0)
}
