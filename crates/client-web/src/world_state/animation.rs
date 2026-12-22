//! Advance only the predicted clock on frame callbacks. Present snapshot poses at display rate.
use super::{
    FreePlayer, HudState, MovementState, StateMut, SurfaceKind, Vec3, ecology, focus, position,
};
impl HudState {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "Frame rates are nonnegative and fit in u32"
    )]
    pub fn record_frame(&mut self, seconds: f64) {
        self.elapsed += seconds;
        self.frame_count += 1;
        if self.elapsed >= 0.5 {
            self.fps = (f64::from(self.frame_count) / self.elapsed).round() as u32;
            self.elapsed = 0.;
            self.frame_count = 0;
        }
    }
}

impl MovementState {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "Frame deltas are clamped to 0 through 100 milliseconds"
    )]
    pub(super) fn advance(&mut self, p: &mut FreePlayer, seconds: f64) -> f32 {
        let dt = seconds.clamp(0., 0.1) as f32;
        self.remainder += dt * 1000.;
        let ms = self.remainder as u16;
        self.remainder -= f32::from(ms);
        // The server alone advances riders. Interpolate their seats below.
        let start = position(p.pos);
        if ms > 0 {
            p.step_on_foot(ms);
        }
        self.distance = (position(p.pos) - start).with_y(0.).length();
        dt
    }
}

impl StateMut<'_> {
    pub(super) fn present(&mut self, p: &FreePlayer, dt: f32) -> (bool, bool) {
        if let Some((_, remaining)) = &mut self.ui.toast {
            *remaining -= dt;
            if *remaining <= 0. {
                self.ui.toast = None;
            }
        }
        let combat = &mut *self.combat;
        let tactics = &mut combat.tactics;
        let scene = ecology::Scene {
            hero: self.hero.local.pos,
            space: self.zone.space,
            tick: self.net.tick,
            calm: self.ui.reduced_motion,
        };
        ecology::advance(
            &mut tactics.patrols,
            &mut tactics.followers,
            &combat.mobs,
            &scene,
            dt,
        );
        let (footstep, cast) = tactics.advance(combat.battle.as_ref(), self.hero.local.id, dt);
        let live = combat
            .battle
            .as_ref()
            .is_some_and(|b| b.phase != proto::BattlePhase::Finished || tactics.result_pending());
        let shown = combat.battle.is_some();
        tactics.view.step(shown, live, dt, self.ui.reduced_motion);
        if let Some((_, age)) = &mut self.hero.local.wave {
            *age += dt;
        }
        (self.follow_player(p, dt) || footstep, cast)
    }

    fn follow_player(&mut self, p: &FreePlayer, dt: f32) -> bool {
        if self.combat.room.is_some() {
            return self.walk_room(dt);
        }
        let path = &mut self.motion.path;
        path.drain(..path.len().saturating_sub(p.waypoints.len()));
        // Navigation tags both causeways as Bridge. Only the northern span
        // has oak planks (the Aethelwood pier and skiff already report Wood).
        self.zone.surface = if p.surface == SurfaceKind::Bridge
            && crate::zone_view::timber_bridge(p.space, p.pos.z_mm)
        {
            SurfaceKind::Wood
        } else {
            p.surface
        };
        if let Some(b) = &self.combat.battle
            && !b.units.is_empty()
        {
            for h in std::iter::once(&mut self.hero.local).chain(&mut self.peers.partners) {
                let slot = b
                    .units
                    .iter()
                    .position(|u| {
                        u.team == kernel::Team::Ally && u.owner.unwrap_or(kernel::CharId(0)) == h.id
                    })
                    .unwrap_or_default();
                let hero = self.combat.tactics.visual[slot];
                h.pos = hero.pos;
                h.phase = hero.phase;
                h.stride = hero.stride;
                h.turn = ((hero.yaw - h.yaw) / dt.max(0.001)).clamp(-8., 8.) * 0.125;
                h.speed = 6.25 * hero.stride;
                h.yaw = hero.yaw;
                h.wave = None;
            }
            self.zone.poi = None;
            self.film(dt);
            return false;
        }
        self.motion.correction *= (-12. * dt).exp();
        if self.hero.local.aboard {
            self.hero.local.rest();
            self.hero.local.pos = self.zone.skiff.deck();
            self.hero.local.yaw = self.zone.skiff.yaw;
        } else {
            self.hero.local.pos = position(p.pos) + self.motion.correction;
        }
        self.atmosphere(dt);
        self.zone.poi = self.view().nearby();
        let target = if self.hero.preview.is_some() {
            self.hero.local.pos + Vec3::Y * crate::camera::FIT_HEIGHT
        } else {
            focus(self.hero.local.pos)
        };
        self.camera.follow(target, dt);
        !self.hero.local.aboard
            && self
                .hero
                .local
                .animate(dt, self.motion.distance, p.yaw_mrad, self.motion.run)
    }

    /// Hand the fight as it is shown now to the lens.
    fn film(&mut self, dt: f32) {
        let Some(b) = &self.combat.battle else {
            return;
        };
        let tactics = &self.combat.tactics;
        let kick = tactics.kick;
        if !self.ui.reduced_motion {
            self.camera.kick(kick);
        }
        let actor =
            (b.phase == proto::BattlePhase::Active).then(|| tactics.displayed_actor(b.active_unit));
        let mut living = [(Vec3::ZERO, false); 8];
        let (mut n, mut focus) = (0, None);
        for (u, pose) in b
            .units
            .iter()
            .zip(&tactics.visual)
            .filter(|(_, p)| p.hp > 0)
        {
            if actor == Some(u.id) {
                focus = Some(n);
            }
            living[n] = (pose.pos, u.team == kernel::Team::Ally);
            n += 1;
        }
        let shot = crate::camera::Shot {
            living: &living[..n],
            focus,
            cast: tactics.cast(),
            placement: b.phase == proto::BattlePhase::Placement,
            still: self.ui.reduced_motion,
        };
        self.camera.fight(shot, dt);
        self.combat.tactics.kick = 0.;
    }
}
