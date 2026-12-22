use super::{App, Cell, Intent, JsResult, PointerEvent, State, Vec3, camera, world_state};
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
        if down {
            self.hud.regions(false)?;
            self.hud.canvas.focus()?;
            if e.button() == 0 && self.world.state().hero.preview.is_none() {
                let aspect = self.hud.resize(self.window.device_pixel_ratio());
                self.click_world(aspect)?;
            } else {
                self.hud.canvas.set_pointer_capture(e.pointer_id())?;
            }
        } else if (e.buttons() & 4 != 0
            || (e.buttons() & 2 != 0 && self.world.state().combat.battle.is_none())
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

    pub(crate) fn combat_click(&mut self, x: i32, y: i32) -> JsResult<bool> {
        self.input.cursor = Some((x, y));
        let s = self.world.state();
        if s.combat.battle.is_none() {
            return Ok(false);
        }
        // Consume the press. A moving lens must neither cast nor disarm.
        if s.camera.reframing() {
            return Ok(true);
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
        let mob = ray.patrol(&s);
        let goal = if let Some(m) = mob {
            if s.in_reach(*m) {
                if m.id == sim_core::SILENT_CRYPT {
                    return self.use_poi(Some(super::Poi::Site(6)));
                }
                if s.challengeable(m) {
                    return self.challenge(m.id, m.in_combat);
                }
                return Ok(());
            }
            Some((m.pos.x_mm, m.pos.z_mm))
        } else {
            ray.terrain(&s)
        };
        if let Some((x_mm, z_mm)) = goal {
            self.send(Intent::MoveTo { x_mm, z_mm })?;
        }
        Ok(())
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
        } else if let Some(room) = &s.combat.room {
            s.motion.hover = ray.and_then(|r| r.floor(room)).map(world_state::position);
        } else {
            s.combat.tactics.patrol_hover =
                ray.as_ref().and_then(|r| r.patrol(&s.view())).map(|m| m.id);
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

    fn patrol<'a>(&self, s: &State<'a>) -> Option<&'a proto::MobSnapshot> {
        s.combat
            .mobs
            .iter()
            .zip(&s.combat.tactics.patrols)
            .zip(&s.combat.tactics.followers)
            .filter(|((m, _), _)| s.challengeable(m) || (m.in_combat && m.pack.watchable))
            .filter_map(|((m, lead), pack)| {
                // Every drawn member stands for the whole pack.
                let score = crate::world_state::followers(m)
                    .map(|(i, kind)| (pack[i].pos, kind))
                    .chain([(lead.pos, m.kind)])
                    .filter_map(|(pos, kind)| self.hit(pos, kind))
                    .min_by(f32::total_cmp)?;
                Some((score, m))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, m)| m)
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
pub(super) fn pixels(v: i32) -> f32 {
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
