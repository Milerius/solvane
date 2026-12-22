use super::{App, Cell, Intent, JsResult, PointerEvent, State, Vec3, camera, world_state};

/// One press of a lens button in a fight. A press that stays within 14 CSS
/// pixels is a click. Past them it is a drag, and never becomes a click again.
#[derive(Clone, Copy)]
pub struct Drag {
    from: (i32, i32),
    last: (i32, i32),
    moved: bool,
}

impl Drag {
    pub const fn new(at: (i32, i32)) -> Self {
        Self {
            from: at,
            last: at,
            moved: false,
        }
    }

    /// Pixels to pan. The first step holds the whole way, so the ground that
    /// was pressed stays under the pointer.
    pub fn travel(&mut self, at: (i32, i32)) -> Option<(i32, i32)> {
        let (dx, dy) = (at.0 - self.from.0, at.1 - self.from.1);
        self.moved |= dx * dx + dy * dy >= 196;
        let step = (at.0 - self.last.0, at.1 - self.last.1);
        self.moved.then(|| {
            self.last = at;
            step
        })
    }

    pub const fn is_click(&self) -> bool {
        !self.moved
    }
}

impl App {
    pub(super) fn pointer(&mut self, e: &PointerEvent, down: bool) -> JsResult {
        let cursor = (e.client_x(), e.client_y());
        if self.backdrop {
            if down {
                self.hud.canvas.set_pointer_capture(e.pointer_id())?;
                self.input.cursor = Some(cursor);
            } else if let Some(dx) = self.input.studio_drag(cursor.0, e.buttons()) {
                self.world.state_mut().camera.orbit(dx, 0.);
            }
            return Ok(());
        }
        let prev = self.input.cursor.replace(cursor);
        let fighting = self.world.state().combat.battle.is_some();
        if down {
            self.hud.regions(false)?;
            self.hud.canvas.focus()?;
            if e.button() == 0 && self.world.state().hero.preview.is_none() {
                let aspect = self.hud.resize(self.window.device_pixel_ratio());
                self.click_world(aspect)?;
            } else {
                self.hud.canvas.set_pointer_capture(e.pointer_id())?;
                self.input.drag = (fighting && !e.alt_key()).then(|| Drag::new(cursor));
            }
        } else if let Some(drag) = &mut self.input.drag {
            if let Some((x, y)) = drag.travel(cursor) {
                let height = pixels(self.hud.canvas.client_height().max(1));
                self.world
                    .state_mut()
                    .camera
                    .pan(-pixels(x) / height, pixels(y) / height);
            }
        } else if (e.buttons() & 6 != 0
            || (self.world.state().hero.preview.is_some() && e.buttons() & 1 != 0))
            && let Some((x, y)) = prev
        {
            self.world
                .state_mut()
                .camera
                .orbit(pixels(cursor.0 - x), pixels(cursor.1 - y));
        }
        Ok(())
    }

    /// Only a click disarms. A drag moved the lens and leaves the spell ready.
    pub(super) fn lift(&mut self) {
        if self.input.drag.take().is_some_and(|d| d.is_click()) {
            self.world.state_mut().cancel_selection();
        }
    }

    pub(crate) fn combat_click(&mut self, x: i32, y: i32) -> JsResult<bool> {
        self.input.cursor = Some((x, y));
        let s = self.world.state();
        if s.combat.battle.is_none() {
            return Ok(false);
        }
        let aspect = self.hud.resize(self.window.device_pixel_ratio());
        let Some(intent) = self
            .ray(aspect)
            .and_then(|r| r.target(&s))
            .and_then(|p| s.tile_intent(p))
        else {
            return Ok(false);
        };
        self.send(intent)?;
        Ok(true)
    }

    fn click_world(&mut self, aspect: f32) -> JsResult {
        let Some(ray) = self.ray(aspect) else {
            return Ok(());
        };
        self.input.keys = 0;
        let s = self.world.state();
        if s.combat.battle.is_some() {
            return Ok(());
        }
        // The page opens the pack wheel for this press. It must see the pack
        // under the pointer now, not the one of the last frame.
        let pack = ray.pack(&s);
        self.world.state_mut().combat.tactics.patrol_hover = pack;
        if pack.is_some() {
            return Ok(());
        }
        let s = self.world.state();
        if let Some(room) = &s.combat.room {
            if let Some(p) = ray.floor(room) {
                return self.send(Intent::MoveTo {
                    x_mm: p.x_mm,
                    z_mm: p.z_mm,
                });
            }
            return Ok(());
        }
        if crate::zone_view::island(s.zone.space)
            && let Some((_, poi, approach, near)) = s
                .island_sites()
                .filter_map(|(poi, p, near, approach)| Some((ray.hit(p, 1)?, poi, approach, near)))
                .min_by(|a, b| a.0.total_cmp(&b.0))
        {
            if near {
                return self.use_poi(Some(poi));
            }
            return self.send(Intent::MoveTo {
                x_mm: approach.x_mm,
                z_mm: approach.z_mm,
            });
        }
        if let Some((x_mm, z_mm)) = ray.terrain(&s) {
            self.send(Intent::MoveTo { x_mm, z_mm })?;
        }
        Ok(())
    }

    /// Fight the pack, or take one more step toward it. True ends the chase.
    pub(crate) fn engage(&mut self, id: u8) -> JsResult<bool> {
        let s = self.world.state();
        let goal = if let Some(v) = &s.combat.room {
            if matches!(s.room_action(), Some(Intent::EngagePack { .. })) {
                self.interact()?;
                return Ok(true);
            }
            let Some(m) = v.pack.first() else {
                return Ok(true);
            };
            v.point(m.1)
        } else {
            let Some(m) = s.combat.mobs.iter().find(|m| m.id == id) else {
                return Ok(true);
            };
            if s.in_reach(*m) {
                if id == sim_core::SILENT_CRYPT {
                    self.use_poi(Some(super::Poi::Site(6)))?;
                } else if s.challengeable(m) {
                    self.challenge(id, m.in_combat)?;
                }
                return Ok(true);
            }
            m.pos
        };
        self.send(Intent::MoveTo {
            x_mm: goal.x_mm,
            z_mm: goal.z_mm,
        })?;
        Ok(false)
    }

    pub(crate) fn hover(&mut self, aspect: f32) {
        let ray = self.ray(aspect);
        let mut s = self.world.state_mut();
        if let Some(b) = &s.combat.battle {
            s.motion.hover = None;
            let card = s
                .combat
                .tactics
                .card
                .and_then(|id| b.units.get(usize::from(id)))
                .map(|u| u.pos);
            s.hover_cell(card.or_else(|| ray.and_then(|r| r.target(&s.view()))));
            return;
        }
        s.combat.tactics.patrol_hover = ray.as_ref().and_then(|r| r.pack(&s.view()));
        if let Some(room) = &s.combat.room {
            s.motion.hover = ray.and_then(|r| r.floor(room)).map(world_state::position);
        } else {
            s.motion.hover = ray
                .and_then(|r| r.terrain(&s.view()))
                .filter(|&(x, z)| {
                    sim_core::FreeWorldMap::surface_at_mm(s.zone.space, x, z).is_walkable()
                })
                .map(|p| world_state::ground(s.zone.space, p));
        }
    }

    fn ray(&self, aspect: f32) -> Option<Ray> {
        let s = self.world.state();
        if s.hero.preview.is_some()
            || s.hero.local.aboard
            || s.net.pending_travel.is_some()
            // Fighters stay inspectable during enemy turns and open requests.
            // Every battle intent passes `tile_intent`, which rejects both.
            || (s.combat.tactics.pending.is_some() && s.combat.battle.is_none())
        {
            return None;
        }
        let (x, y) = self.input.cursor?;
        let c = &self.hud.canvas;
        let (origin, dir) = self.world.state().camera.screen_ray(
            2. * pixels(x) / pixels(c.client_width()) - 1.,
            1. - 2. * pixels(y) / pixels(c.client_height()),
            aspect,
        );
        Some(Ray { origin, dir })
    }
}

struct Ray {
    origin: Vec3,
    dir: Vec3,
}

impl Ray {
    fn floor(&self, v: &sim_core::RoomView) -> Option<kernel::WorldPos> {
        let origin = world_state::position(v.origin);
        let t = (origin.y - self.origin.y) / self.dir.y;
        if !t.is_finite() || t <= 0. {
            return None;
        }
        let delta = self.origin + self.dir * t - origin;
        let axis = |x| {
            u8::try_from((camera::millimeters(x) + 500).div_euclid(1000))
                .ok()
                .filter(|&n| n < 13)
        };
        let (x, z) = (axis(delta.x)?, axis(delta.z)?);
        (v.floor[usize::from(z)] & (1 << x) != 0).then(|| v.point(z * 13 + x))
    }

    fn terrain(&self, s: &State) -> Option<(i32, i32)> {
        camera::pick_terrain(s.zone.space, self.origin, self.dir)
    }

    // Test the visible body above its feet. A terrain-only ray would
    // overshoot a standing target by a tile or more on low orbits.
    fn hit(&self, pos: Vec3, kind: u8) -> Option<f32> {
        let (height, radius) = if kind == 0 { (0.57, 0.56) } else { (0.9, 0.67) };
        // Overlapping silhouettes are common in melee. Favor the closest
        // projected body or footprint over the edge of a foreground ally.
        let error = |delta: Vec3, r: f32| {
            (delta - self.dir * self.dir.dot(delta)).length_squared() / (r * r)
        };
        let feet = pos - self.origin;
        let score = error(feet, 0.32).min(error(feet + Vec3::Y * height, radius));
        (self.dir.dot(feet) > 0. && score <= 1.).then_some(score)
    }

    // Every drawn body stands for its whole pack, on a chamber floor as well.
    fn pack(&self, s: &State) -> Option<u8> {
        let (mut best, mut found) = (f32::MAX, None);
        let mut offer = |pos, kind, id| {
            if let Some(score) = self.hit(pos, kind)
                && score < best
            {
                best = score;
                found = Some(id);
            }
        };
        let tactics = &s.combat.tactics;
        for p in s.staged(0.) {
            offer(p.pos, p.kind as u8, world_state::ROOM_PACK);
        }
        for ((m, lead), pack) in s
            .combat
            .mobs
            .iter()
            .zip(&tactics.patrols)
            .zip(&tactics.followers)
        {
            if s.combat.room.is_none() && (s.challengeable(m) || (m.in_combat && m.pack.watchable))
            {
                offer(lead.pos, m.kind, m.id);
                for (i, kind) in world_state::followers(m) {
                    offer(pack[i].pos, kind, m.id);
                }
            }
        }
        found
    }

    fn target(&self, s: &State) -> Option<Cell> {
        let b = s.combat.battle.as_ref()?;
        if let Some((_, p)) = b
            .units
            .iter()
            .zip(s.combat.tactics.visual)
            .filter(|(u, _)| u.hp > 0)
            .filter_map(|(u, pose)| {
                // A moving model still represents its latest authoritative tile.
                Some((self.hit(pose.pos, u.kind.map_or(3, |k| k as u8))?, u.pos))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
        {
            return Some(p);
        }
        let (x, z) = if b.board_id.0 != 0 || s.belfry().is_some() {
            let room = b;
            if let Some(p) = room.active_pillar
                && s.combat.tactics.selected_spell.is_some()
                && [0., 1.4].iter().any(|&h| {
                    self.hit(world_state::tile(room, p) + Vec3::Y * h, 1)
                        .is_some()
                })
            {
                return Some(p);
            }
            let distance = (world_state::position(room.origin).y - self.origin.y) / self.dir.y;
            if !distance.is_finite() || distance <= 0. {
                return None;
            }
            let point = self.origin + self.dir * distance;
            (camera::millimeters(point.x), camera::millimeters(point.z))
        } else {
            self.terrain(s)?
        };
        let axis = |mm: i32, base: i32| i16::try_from((mm - base + 500).div_euclid(1000)).ok();
        let cell = Cell::new(axis(x, b.origin.x_mm)?, axis(z, b.origin.z_mm)?);
        let row = *b.walkable_mask.get(usize::try_from(cell.y).ok()?)?;
        ((0..13).contains(&cell.x) && row & (1 << cell.x) != 0).then_some(cell)
    }
}

#[expect(
    clippy::cast_precision_loss,
    reason = "CSS viewport coordinates fit in 24 bits"
)]
pub(crate) fn pixels(v: i32) -> f32 {
    v as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shaped_arena_picks_cell_168_but_never_void_pillars_or_pits() {
        let (mut client, _) = world_state::tests::joined();
        let mut b = world_state::tests::encounter();
        b.board_id = kernel::BoardId(1);
        b.walkable_mask[12] = 1 << 12;
        b.pit_mask[12] = 1 << 10;
        b.pillar_mask[12] = 1 << 11;
        client.receive(crate::Reply::BattleUpdate(Some(b.clone())), 0);
        let aim = |x| {
            let origin = world_state::tile(&b, Cell::new(x, 12)) + Vec3::Y * 5.;
            Ray {
                origin,
                dir: -Vec3::Y,
            }
            .target(&client.state())
        };
        assert_eq!(aim(12), Some(Cell::new(12, 12)));
        for x in [9, 10, 11, 13] {
            assert_eq!(aim(x), None);
        }
    }

    #[test]
    fn spire_picking_hits_the_upper_bell_and_preserves_signed_rows() {
        let (mut client, _) = world_state::tests::joined();
        let mut b = world_state::tests::encounter();
        b.mob_id = sim_core::BELFRY_DUNGEON;
        b.dungeon_room = 3;
        b.origin = kernel::WorldPos {
            x_mm: 14000,
            y_mm: 4000,
            z_mm: -4000,
        };
        b.units[0].pos = Cell::new(4, 0);
        let bell = Cell::new(4, -1);
        b.active_pillar = Some(bell);
        client.receive(crate::Reply::BattleUpdate(Some(b.clone())), 0);
        let mut s = client.state_mut();
        s.camera.follow(world_state::tile(&b, Cell::new(4, 4)), 3.);
        s.select_spell(Some(0));
        let target = world_state::tile(&b, bell) + Vec3::Y * 2.35;
        let screen = s.camera.view_proj(1.6).project_point3(target);
        let (origin, dir) = s.camera.screen_ray(screen.x, screen.y, 1.6);
        assert_eq!(Ray { origin, dir }.target(&s.view()), Some(bell));
        assert_eq!(
            s.view().tile_intent(bell),
            Some(Intent::CombatCast {
                gx: 4,
                gz: -1,
                spell_slot: 0
            })
        );
    }

    #[test]
    fn raw_picking_separates_unit_hits_from_legal_centers() {
        let (mut client, _) = crate::world_state::tests::joined();
        let battle = crate::world_state::tests::encounter();
        client.receive(crate::Reply::BattleUpdate(Some(battle.clone())), 0);
        let mut s = client.state_mut();
        let center = world_state::tile(&battle, Cell::new(4, 4));
        s.camera.follow(center, 3.);
        let aim = |s: &State, target: Vec3| {
            let screen = s.camera.view_proj(1.6).project_point3(target);
            let (origin, dir) = s.camera.screen_ray(screen.x, screen.y, 1.6);
            Ray { origin, dir }.target(s)
        };
        let enemy = battle.units[1].pos;
        let head = center + Vec3::Y * 0.57;
        assert_eq!(aim(&s.view(), head), Some(enemy));
        assert_eq!(aim(&s.view(), center), Some(enemy));
        assert!(s.view().tile_intent(enemy).is_none());
        s.select_spell(Some(0));
        assert_eq!(aim(&s.view(), head), Some(enemy));
        assert!(matches!(
            s.view().tile_intent(enemy),
            Some(Intent::CombatCast { .. })
        ));
        let empty = Cell::new(3, 5);
        assert_eq!(
            aim(&s.view(), world_state::tile(&battle, empty)),
            Some(empty)
        );
        assert!(s.view().tile_intent(empty).is_none());
        assert_eq!(aim(&s.view(), center + Vec3::X * 10.), None);
    }

    #[test]
    fn studio_drag_requires_a_canvas_press_and_accepts_either_mouse_button() {
        let mut input = super::super::Input::default();
        for button in [1, 2] {
            assert_eq!(input.studio_drag(100, button), None);
            input.cursor = Some((100, 200));
            assert_eq!(input.studio_drag(140, button), Some(40.));
            assert_eq!(input.studio_drag(115, button), Some(-25.));
            assert_eq!(input.studio_drag(150, 0), None);
        }
    }
}
