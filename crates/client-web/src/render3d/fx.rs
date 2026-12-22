//! Instanced camera-facing particles, shafts and terrain-aligned markers.
use super::{
    Cached, Gl, GlStateCache, JsResult, Mat4, Program, State, Uniform, Vec3, position, shaders,
};
use crate::{
    camera::{Frustum, millimeters},
    world_state::{arena_space, ground, tile},
};
use kernel::{CellCoord as Cell, Team, WorldPos};
use proto::BattleSnapshot;
use sim_core::TileMark;

// Sixteen sub-quads per tile. Cache the sampled patch while the arena is fixed.
struct Patch {
    cell: Cell,
    center: Vec3,
    heights: [f32; 25],
    walkable: bool,
}

impl Patch {
    fn new(b: &BattleSnapshot, x: i16, z: i16, mask: u16) -> Self {
        let cell = Cell::new(x, z);
        let center = tile(b, cell);
        let space = arena_space(b);
        let mut heights = [0.; 25];
        for (i, h) in (0..25).zip(&mut heights) {
            let px = millimeters(center.x) + (i % 5 - 2) * 250;
            let pz = millimeters(center.z) + (i / 5 - 2) * 250;
            *h = if b.board_id.0 != 0 {
                center.y
            } else {
                ground(space, (px, pz)).y
            };
        }
        Self {
            cell,
            center,
            heights,
            walkable: mask & (1 << x) != 0,
        }
    }

    fn mode(&self, s: &State, b: &BattleSnapshot) -> u8 {
        let t = &s.combat.tactics;
        let hover = t.hover == Some(self.cell);
        if !self.walkable {
            let row = usize::try_from(self.cell.y).unwrap_or_default();
            let bit = 1 << self.cell.x;
            return if b.pillar_mask[row] & bit != 0 {
                if matches!(b.board_id.0, 14 | 15) {
                    49
                } else {
                    45
                }
            } else if b.pit_mask[row] & bit != 0 {
                46
            } else {
                0
            };
        }
        if b.phase == proto::BattlePhase::Placement && b.red_slots.contains(&self.cell) {
            return 47;
        }
        if b.phase == proto::BattlePhase::Placement && b.placement_slots.contains(&self.cell) {
            return if hover { 44 } else { 43 };
        }
        if t.footprint[usize::try_from(self.cell.y).unwrap_or_default()] & (1 << self.cell.x) != 0 {
            return 19;
        }
        match t.mark(self.cell) {
            TileMark::None => 14,
            TileMark::SpellBlockedLoS => 48,
            TileMark::MoveReachable => {
                if hover {
                    18
                } else {
                    15
                }
            }
            TileMark::SpellInRange => {
                if hover {
                    42
                } else {
                    40
                }
            }
            TileMark::SpellValidTarget => 16,
        }
    }
}

pub struct Effects {
    arena: Option<(WorldPos, [u16; 13])>,
    patches: Vec<Patch>,
    heights: Uniform,
    progress: Cached<f32>,
    endpoint: Cached<[f32; 3]>,
    shader: Program,
    vp: Cached<Mat4>,
    center: Uniform,
    mode: Cached<i32>,
    clock: Uniform,
    right: Cached<[f32; 3]>,
    slope: Cached<[f32; 2]>,
    particles: Uniform,
    light: Cached<Mat4>,
    pub(super) pool: super::vfx::Pool,
    bounds: [f32; 2],
}

impl Effects {
    pub fn new(gl: &Gl) -> JsResult<Self> {
        let shader = Program::new(gl, &shaders::fx_vertex()?, &shaders::fx_fragment()?)?;
        let u = |key| shader.uniform(gl, key);
        gl.uniform1i(Some(&u("vfx_sprites")?), 7);
        // As in the surface programs, the linked shadow sampler defaults to unit zero.
        let [
            heights,
            progress,
            endpoint,
            vp,
            center,
            mode,
            clock,
            right,
            slope,
            particles,
            light,
        ] = shader.uniforms(
            gl,
            &[
                "heights[0]",
                "progress",
                "endpoint",
                "vp",
                "center",
                "mode",
                "u_clock",
                "right",
                "slope",
                "particles[0]",
                "u_light",
            ],
        )?;
        Ok(Self {
            arena: None,
            patches: Vec::with_capacity(13 * 13),
            heights,
            progress: progress.into(),
            endpoint: endpoint.into(),
            vp: vp.into(),
            center,
            mode: mode.into(),
            clock,
            right: right.into(),
            slope: slope.into(),
            particles,
            light: light.into(),
            pool: super::vfx::Pool::default(),
            bounds: [0.; 2],
            shader,
        })
    }

    fn quad(&self, gl: &GlStateCache, mode: i32, pos: Vec3, size: f32, count: i32) {
        self.mode.set(gl, mode);
        gl.uniform4f(Some(&self.center), pos.x, pos.y, pos.z, size);
        gl.draw_arrays_instanced(Gl::TRIANGLE_STRIP, 0, 4, count);
    }

    fn mark(&self, gl: &GlStateCache, s: &State, mode: i32, p: Vec3, size: f32) {
        if s.dungeon().is_some() {
            self.slope.set(gl, [0.; 2]);
            self.quad(gl, mode, p + Vec3::Y * 0.079, size, 1);
            return;
        }
        if let Some(b) = s.combat.battle.as_ref().filter(|b| b.board_id.0 != 0) {
            self.slope.set(gl, [0.; 2]);
            self.quad(gl, mode, p.with_y(position(b.origin).y + 0.055), size, 1);
            return;
        }
        let space = s.zone.space;
        let (x, z) = (millimeters(p.x), millimeters(p.z));
        let height = |dx, dz| ground(space, (x + dx, z + dz)).y;
        self.slope.set(
            gl,
            [
                (height(150, 0) - height(-150, 0)) / 0.3,
                (height(0, 150) - height(0, -150)) / 0.3,
            ],
        );
        self.quad(gl, mode, ground(space, (x, z)) + Vec3::Y * 0.055, size, 1);
    }

    fn room(&self, gl: &GlStateCache, s: &State, v: &sim_core::RoomView, t: f32) {
        let at = |cell| position(sim_core::spine::point(cell));
        if let Some(cell) = v.chest
            && v.flags & 32 == 0
        {
            self.mark(gl, s, 3, at(cell), 0.49);
        }
        for p in s.staged(t) {
            // Only the bodies that fight here stand on a team ring.
            if p.fights && p.stage == v.flags & 3 {
                self.mark(gl, s, 24, p.pos, 0.52);
            }
            if p.nap > 0. {
                self.quad(gl, 59, p.pos, p.nap, 3);
            }
        }
        if let Some(cell) = v.guide {
            self.mark(gl, s, 3, at(cell), 0.42);
        }
    }

    fn gatherables(&self, gl: &GlStateCache, s: &State, view: &Frustum) {
        for node in sim_core::harvest_sites(s.zone.space) {
            let p = position(node.pos);
            // The 0.42 m half-width halo encloses the sprout and its sparks.
            let halo = p + Vec3::Y * 0.32;
            if !view.sphere(halo, 0.6) {
                continue;
            }
            if s.zone.harvest_ready_mask & (1 << node.id) == 0 {
                self.quad(gl, 7, p + Vec3::Y * 0.08, 0.085, 1);
                continue;
            }
            let kind = node.kind as i32;
            self.mode.set(gl, 8 + kind);
            gl.uniform4f(Some(&self.center), p.x, p.y, p.z, 1.);
            // Each strip spans a pair of rings. Five leaves, one pearl or three crystals.
            let (sides, strips) = [(6, 15), (12, 8), (6, 9)][node.kind as usize];
            gl.depth_mask(true);
            gl.draw_arrays_instanced(Gl::TRIANGLE_STRIP, 0, (sides + 1) * 2, strips);
            gl.depth_mask(false);
            self.quad(gl, 11 + kind, halo, 0.42, 5);
        }
    }

    fn board(&mut self, gl: &GlStateCache, s: &State, b: &BattleSnapshot) {
        let arena = (b.origin, b.walkable_mask);
        if self.arena != Some(arena) {
            self.arena = Some(arena);
            self.patches.clear();
            self.bounds = [f32::INFINITY, f32::NEG_INFINITY];
            for (z, mask) in (0..13).zip(b.walkable_mask) {
                for x in 0..13 {
                    let patch = Patch::new(b, x, z, mask);
                    for y in patch.heights {
                        self.bounds[0] = self.bounds[0].min(y);
                        self.bounds[1] = self.bounds[1].max(y);
                    }
                    self.patches.push(patch);
                }
            }
        }
        let t = &s.combat.tactics;
        // Flat dungeon treads need a single instanced draw. Reuse the sprite
        // uniform bank, which the subsequent particle pass always refreshes.
        let mut tiles = [[0.; 4]; 169];
        let mut count = 0;
        let [lo, high] = self.bounds;
        self.slope.set(gl, [lo, (high - lo).max(0.001).recip()]);
        let center = self.patches[84].center;
        self.endpoint
            .set(gl, [center.x, center.z, f32::from(t.view.tactical as u8)]);
        let hazards = b.crypt_hazards().map_or(b.warning, |(_, rows)| rows);
        let pad = b.active_pillar.map(crate::world_state::bell_pad);
        for (threat, patch) in t.threats.iter().flatten().zip(&self.patches) {
            let mode = patch.mode(s, b);
            if mode == 0 {
                continue;
            }
            let line = match threat {
                _ if t.blocker == Some(patch.cell) => 1.,
                sim_core::Threat::None => 0.,
                sim_core::Threat::Immediate => 1.,
                sim_core::Threat::AfterMove => 2.,
            };
            let z = usize::try_from(patch.cell.y).unwrap_or_default();
            let danger = hazards[z] & (1 << patch.cell.x) != 0;
            let flags =
                line + if danger { 3. } else { 0. } + if Some(patch.cell) == pad { 6. } else { 0. };
            if matches!(b.board_id.0, 14 | 15) && mode != 46 {
                tiles[count] = patch
                    .center
                    .extend(f32::from(mode) + 64. * flags)
                    .to_array();
                count += 1;
                continue;
            }
            self.progress.set(gl, flags);
            let mode = i32::from(mode);
            if mode == 45 || mode == 46 {
                gl.depth_mask(true);
                self.quad(gl, mode, patch.center, 0.46, if mode == 45 { 5 } else { 6 });
                gl.depth_mask(false);
            } else {
                gl.uniform1fv_with_f32_array(Some(&self.heights), &patch.heights);
                self.quad(gl, mode, patch.center, 0.5, 16);
            }
        }
        if count > 0 {
            gl.uniform4fv_with_f32_array(Some(&self.particles), tiles[..count].as_flattened());
            self.quad(
                gl,
                58,
                center,
                0.5,
                i32::try_from(count).unwrap_or_default(),
            );
        }
    }

    fn battle(&mut self, gl: &GlStateCache, s: &State, b: &BattleSnapshot) {
        self.board(gl, s, b);
        let t = &s.combat.tactics;
        // The next hero's path preview must not appear under an enemy action.
        if t.selected_spell.is_none()
            && !t.enemy_playback
            && let Some(mut p) = t.hover
        {
            while let Some(prev) = t.predecessor(p) {
                let from = tile(b, p);
                self.mark(gl, s, 2, from, 0.12);
                self.mark(gl, s, 2, from.lerp(tile(b, prev), 0.5), 0.08);
                p = prev;
            }
        }
        let acting =
            (b.phase == proto::BattlePhase::Active).then(|| t.displayed_actor(b.active_unit));
        for (u, pose) in b.units.iter().zip(&t.visual) {
            if pose.hp == 0 || pose.shrink >= 1. {
                continue;
            }
            // Four facing orientations for each team.
            let mode = if u.team == Team::Ally { 20 } else { 24 } + i32::from(u.facing.axis());
            self.mark(gl, s, mode, pose.pos, 0.57);
            if acting == Some(u.id) {
                self.mark(gl, s, 3, pose.pos, 0.74);
            } else if t.hover == Some(u.pos) {
                self.mark(gl, s, 1, pose.pos, 0.7);
            }
        }
        // A forced landing can lie outside the spell diamond. A gold marker
        // shows the actual stop, including an early collision with terrain.
        for hit in &t.hits {
            if let Some(p) = hit.landing {
                self.mark(gl, s, 3, tile(b, p), 0.39);
            }
        }
        for shot in t.projectiles() {
            self.progress.set(gl, shot.progress);
            self.endpoint.set(gl, shot.to.to_array());
            let order = shot.class.map_or(-1., |class| f32::from(class.0));
            self.quad(gl, 29, shot.from, order, 7);
        }
        for fx in &t.bursts {
            if (0.0..0.65).contains(&fx.age) {
                self.progress.set(gl, fx.age / 0.65);
                let d = fx.direction;
                self.endpoint
                    .set(gl, [d.x, f32::from(s.ui.reduced_motion), d.z]);
                let kind = fx.kind as i32;
                self.quad(
                    gl,
                    if kind < 10 { 30 + kind } else { 40 + kind },
                    fx.pos,
                    f32::from(fx.element),
                    if s.ui.reduced_motion { 5 } else { 22 },
                );
            }
        }
    }

    fn camera(&self, gl: &GlStateCache, vp: Mat4, yaw: f32) {
        gl.program(&self.shader);
        self.vp.set(gl, vp);
        let (sin, cos) = yaw.sin_cos();
        self.right.set(gl, [cos, 0., -sin]);
    }

    // Draw fish into the bed resolve so rays refract their silhouettes.
    // Above the native scene, coverage replaces the encoded height in alpha.
    pub fn wildlife(&self, gl: &GlStateCache, s: &State, vp: Mat4, coverage: f32) {
        let data = &s.zone.wildlife;
        if data.is_empty()
            || s.dungeon().is_some()
            || !crate::zone_view::island(s.zone.space)
            || s.hero.preview.is_some()
            || s.combat.battle.is_some()
        {
            return;
        }
        gl.cull(false);
        gl.vao(None);
        self.camera(gl, vp, s.camera.yaw);
        self.mode.set(gl, 5);
        self.progress.set(gl, coverage);
        gl.uniform4fv_with_f32_array(Some(&self.particles), data.as_flattened());
        gl.draw_arrays_instanced(
            Gl::TRIANGLE_STRIP,
            0,
            4,
            i32::try_from(data.len() / 2).unwrap_or_default(),
        );
        gl.cull(true);
    }

    fn weather(&self, gl: &GlStateCache, frame: super::FrameView<'_>, overlay: bool) {
        let [_, code, strength, lamps] = frame.light.climate;
        self.endpoint.set(gl, [code, strength, lamps]);
        if !overlay && let Some((_, count)) = frame.weather_particles() {
            self.quad(gl, 57, frame.state.camera.target, 0., i32::from(count));
        }
    }

    pub fn frame(
        &mut self,
        gl: &GlStateCache,
        frame: super::FrameView<'_>,
        overlay: bool,
        actors: &super::hero::Heroes,
        chunks: &[super::Chunk],
    ) {
        let (s, view, t) = (frame.state, frame.view, frame.t);
        let vp = view.vp;
        self.camera(gl, vp, s.camera.yaw);
        gl.enable(Gl::POLYGON_OFFSET_FILL);
        gl.polygon_offset(-2., -2.);
        self.light.set(gl, frame.light.sun);
        let clock = if s.ui.reduced_motion { 0. } else { t };
        gl.uniform3f(
            Some(&self.clock),
            clock,
            0.5 + 0.5 * (3.2 * clock).sin(),
            0.28 * (clock * 0.8).sin(),
        );
        if let Some(v) = &s.combat.room {
            self.room(gl, s, v, t);
        }
        if let Some(p) = s.motion.hover {
            self.mark(gl, s, 1, p, 0.3);
        }
        if let Some((last, path)) = s.motion.path.split_last() {
            for &p in path {
                self.mark(gl, s, 2, p, 0.087);
            }
            self.mark(gl, s, 3, *last, 0.38);
        }
        if let Some(b) = &s.combat.battle {
            self.battle(gl, s, b);
        } else if s.combat.room.is_none() {
            self.gatherables(gl, s, view);
        }
        for (p, radius, aboard) in actors.contacts() {
            if aboard {
                self.slope.set(gl, [0.; 2]);
                self.quad(gl, 0, p + Vec3::Y * 0.035, radius, 1);
            } else {
                self.mark(gl, s, 0, p, radius);
            }
        }
        for p in chunks.iter().flat_map(super::Chunk::contacts) {
            self.mark(gl, s, 0, p, 0.58);
        }
        self.weather(gl, frame, overlay);
        let cards = self.pool.fill(s, vp, t, self.bounds);
        if !cards.is_empty() {
            gl.uniform4fv_with_f32_array(Some(&self.particles), cards.as_flattened());
            self.mode.set(gl, 4);
            let p = s.hero.local.pos;
            gl.uniform4f(
                Some(&self.center),
                p.x,
                p.y,
                p.z,
                if s.combat.battle.is_some() { 13. } else { 6.5 },
            );
            gl.draw_arrays_instanced(
                Gl::TRIANGLE_STRIP,
                0,
                4,
                i32::try_from(cards.len()).unwrap_or_default(),
            );
        }
        gl.disable(Gl::POLYGON_OFFSET_FILL);
    }
}

#[cfg(test)]
mod tests;
