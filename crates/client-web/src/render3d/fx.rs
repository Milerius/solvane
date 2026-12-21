//! Instanced camera-facing particles, shafts and terrain-aligned markers.
use super::{Gl, JsResult, Mat4, Program, State, Uniform, Vec3, matrix, position, shaders};
use crate::{
    camera::{in_frustum, millimeters},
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

    fn mode(&self, s: &State, b: &BattleSnapshot) -> i32 {
        let t = &s.combat.tactics;
        let hover = t.hover == Some(self.cell);
        if !self.walkable {
            let row = usize::try_from(self.cell.y).unwrap_or_default();
            let bit = 1 << self.cell.x;
            return if b.pillar_mask[row] & bit != 0 {
                45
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
            TileMark::None | TileMark::SpellBlockedLoS => 14,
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
    progress: Uniform,
    endpoint: Uniform,
    shader: Program,
    vp: Uniform,
    center: Uniform,
    mode: Uniform,
    time: Uniform,
    right: Uniform,
    slope: Uniform,
    particles: Uniform,
    light: Uniform,
    pub(super) pool: super::vfx::Pool,
    bounds: [f32; 2],
}

impl Effects {
    pub fn new(gl: &Gl) -> JsResult<Self> {
        let shader = Program::new(gl, &shaders::fx_vertex()?, &shaders::fx_fragment()?)?;
        let u = |key| shader.uniform(gl, key);
        gl.uniform1i(Some(&u("vfx_sprites")?), 7);
        gl.uniform1i(Some(&u("u_shadow")?), 0);
        Ok(Self {
            arena: None,
            patches: Vec::new(),
            heights: u("heights[0]")?,
            progress: u("progress")?,
            endpoint: u("endpoint")?,
            vp: u("vp")?,
            center: u("center")?,
            mode: u("mode")?,
            time: u("time")?,
            right: u("right")?,
            slope: u("slope")?,
            particles: u("particles[0]")?,
            light: u("u_light")?,
            pool: super::vfx::Pool::default(),
            bounds: [0.; 2],
            shader,
        })
    }

    fn quad(&self, gl: &Gl, mode: i32, pos: Vec3, size: f32, count: i32) {
        gl.uniform1i(Some(&self.mode), mode);
        gl.uniform4f(Some(&self.center), pos.x, pos.y, pos.z, size);
        gl.draw_arrays_instanced(Gl::TRIANGLE_STRIP, 0, 4, count);
    }

    fn mark(&self, gl: &Gl, s: &State, mode: i32, p: Vec3, size: f32) {
        if let Some(v) = &s.combat.room {
            gl.uniform2f(Some(&self.slope), 0., 0.);
            self.quad(gl, mode, p.with_y(position(v.origin).y + 0.07), size, 1);
            return;
        }
        if let Some(b) = s
            .combat
            .battle
            .as_ref()
            .filter(|b| b.board_id.0 != 0 || s.belfry().is_some())
        {
            gl.uniform2f(Some(&self.slope), 0., 0.);
            self.quad(gl, mode, p.with_y(position(b.origin).y + 0.055), size, 1);
            return;
        }
        let space = s.zone.space;
        let (x, z) = (millimeters(p.x), millimeters(p.z));
        let height = |dx, dz| ground(space, (x + dx, z + dz)).y;
        gl.uniform2f(
            Some(&self.slope),
            (height(150, 0) - height(-150, 0)) / 0.3,
            (height(0, 150) - height(0, -150)) / 0.3,
        );
        self.quad(gl, mode, ground(space, (x, z)) + Vec3::Y * 0.055, size, 1);
    }

    fn room(&self, gl: &Gl, s: &State, v: &sim_core::RoomView) {
        let at = |cell| position(v.point(cell));
        gl.depth_mask(true);
        gl.uniform1fv_with_f32_array(Some(&self.heights), &v.floor.map(f32::from));
        let tower = s.walking_tower();
        // The tower has authored stonework. Extrude the exposed edges of the crypt floor.
        self.quad(
            gl,
            54,
            position(v.origin),
            f32::from(tower),
            if tower { 169 } else { 169 * 5 },
        );
        if let Some(cell) = v.chest {
            self.quad(gl, 56, at(cell), f32::from(v.flags & 32 != 0), 12);
        }
        gl.depth_mask(false);
        self.quad(
            gl,
            55,
            at(v.door.cell),
            if v.flags & 4 == 0 { 0. } else { s.combat.seal },
            2,
        );
        for &(_, cell, _) in &v.pack {
            self.mark(gl, s, 24, at(cell), 0.52);
        }
        if let Some(cell) = v.guide {
            self.mark(gl, s, 3, at(cell), 0.42);
        }
    }

    fn gatherables(&self, gl: &Gl, s: &State, vp: Mat4) {
        for node in sim_core::harvest_sites(s.zone.space) {
            let p = position(node.pos);
            // The 0.42 m half-width halo encloses the sprout and its sparks.
            let halo = p + Vec3::Y * 0.32;
            if !in_frustum(vp, halo, 0.6) {
                continue;
            }
            if s.zone.harvest_ready_mask & (1 << node.id) == 0 {
                self.quad(gl, 7, p + Vec3::Y * 0.08, 0.085, 1);
                continue;
            }
            let kind = node.kind as i32;
            gl.uniform1i(Some(&self.mode), 8 + kind);
            gl.uniform4f(Some(&self.center), p.x, p.y, p.z, 1.);
            // Each strip spans a pair of rings. Five leaves, one pearl or three crystals.
            let (sides, strips) = [(6, 15), (12, 8), (6, 9)][node.kind as usize];
            gl.depth_mask(true);
            gl.draw_arrays_instanced(Gl::TRIANGLE_STRIP, 0, (sides + 1) * 2, strips);
            gl.depth_mask(false);
            self.quad(gl, 11 + kind, halo, 0.42, 5);
        }
    }

    fn board(&mut self, gl: &Gl, s: &State, b: &BattleSnapshot) {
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
        // The shot endpoint doubles as the fixed board center and display flag during the tile pass.
        let center = self.patches[84].center;
        gl.uniform3f(
            Some(&self.endpoint),
            center.x,
            center.z,
            f32::from(t.tactical()),
        );
        let hazards = b.crypt_hazards().map_or(b.warning, |(_, rows)| rows);
        let pad = b.active_pillar.map(crate::world_state::bell_pad);
        for (threat, patch) in t.threats.iter().flatten().zip(&self.patches) {
            let mode = patch.mode(s, b);
            if mode == 0 {
                continue;
            }
            let line = match threat {
                sim_core::Threat::None => 0.,
                sim_core::Threat::Immediate => 1.,
                sim_core::Threat::AfterMove => 2.,
            };
            let z = usize::try_from(patch.cell.y).unwrap_or_default();
            let danger = hazards[z] & (1 << patch.cell.x) != 0;
            gl.uniform1f(
                Some(&self.progress),
                line + if danger { 3. } else { 0. } + if Some(patch.cell) == pad { 6. } else { 0. },
            );
            gl.uniform1fv_with_f32_array(Some(&self.heights), &patch.heights);
            if mode == 45 || mode == 46 {
                gl.depth_mask(true);
                self.quad(gl, mode, patch.center, 0.46, if mode == 45 { 5 } else { 6 });
                gl.depth_mask(false);
            } else {
                self.quad(gl, mode, patch.center, 0.5, 16);
            }
        }
    }

    fn battle(&mut self, gl: &Gl, s: &State, b: &BattleSnapshot) {
        self.board(gl, s, b);
        let t = &s.combat.tactics;
        if t.selected_spell.is_none()
            && let Some(mut p) = t.hover
        {
            while let Some(prev) = t.predecessor(p) {
                let from = tile(b, p);
                self.mark(gl, s, 2, from, 0.12);
                self.mark(gl, s, 2, from.lerp(tile(b, prev), 0.5), 0.08);
                p = prev;
            }
        }
        for (u, pose) in b.units.iter().zip(t.visual) {
            if pose.hp == 0 || pose.shrink >= 1. {
                continue;
            }
            // Four facing orientations for each team.
            let mode = if u.team == Team::Ally { 20 } else { 24 } + i32::from(u.facing.axis());
            self.mark(gl, s, mode, pose.pos, 0.57);
        }
        // A forced landing can lie outside the spell diamond. A gold marker
        // shows the actual stop, including an early collision with terrain.
        for hit in &t.hits {
            if let Some(p) = hit.landing {
                self.mark(gl, s, 3, tile(b, p), 0.39);
            }
        }
        for shot in t.projectiles() {
            gl.uniform1f(Some(&self.progress), shot.progress);
            gl.uniform3f(Some(&self.endpoint), shot.to.x, shot.to.y, shot.to.z);
            let order = shot.class.map_or(-1., |class| f32::from(class.0));
            self.quad(gl, 29, shot.from, order, 7);
        }
        for fx in &t.bursts {
            if (0.0..0.65).contains(&fx.age) {
                gl.uniform1f(Some(&self.progress), fx.age / 0.65);
                let d = fx.direction;
                gl.uniform3f(
                    Some(&self.endpoint),
                    d.x,
                    f32::from(s.ui.reduced_motion),
                    d.z,
                );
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

    // Draw fish into the bed resolve so rays refract their silhouettes.
    pub fn wildlife(&self, gl: &Gl, s: &State, vp: Mat4) {
        if !crate::zone_view::island(s.zone.space)
            || s.hero.preview.is_some()
            || s.combat.battle.is_some()
        {
            return;
        }
        gl.disable(Gl::CULL_FACE);
        gl.bind_vertex_array(None);
        gl.use_program(Some(&self.shader.0));
        matrix(gl, &self.vp, vp);
        gl.uniform1i(Some(&self.mode), 5);
        let (sin, cos) = s.camera.yaw.sin_cos();
        gl.uniform3f(Some(&self.right), cos, 0., -sin);
        let data = &s.zone.wildlife;
        if !data.is_empty() {
            gl.uniform4fv_with_f32_array(Some(&self.particles), data.as_flattened());
            gl.draw_arrays_instanced(
                Gl::TRIANGLE_STRIP,
                0,
                4,
                i32::try_from(data.len() / 2).unwrap_or_default(),
            );
        }
        gl.enable(Gl::CULL_FACE);
    }

    pub fn frame(
        &mut self,
        gl: &Gl,
        s: &State,
        (vp, light): (Mat4, Mat4),
        t: f32,
        actors: &super::hero::Heroes,
        chunks: &[super::Chunk],
    ) {
        gl.use_program(Some(&self.shader.0));
        gl.enable(Gl::POLYGON_OFFSET_FILL);
        gl.polygon_offset(-2., -2.);
        matrix(gl, &self.vp, vp);
        matrix(gl, &self.light, light);
        let (sin, cos) = s.camera.yaw.sin_cos();
        gl.uniform3f(Some(&self.right), cos, 0., -sin);
        gl.uniform1f(Some(&self.time), t);
        if let Some(v) = &s.combat.room {
            self.room(gl, s, v);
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
            self.gatherables(gl, s, vp);
        }
        for (p, radius, aboard) in actors.contacts() {
            if aboard {
                gl.uniform2f(Some(&self.slope), 0., 0.);
                self.quad(gl, 0, p + Vec3::Y * 0.035, radius, 1);
            } else {
                self.mark(gl, s, 0, p, radius);
            }
        }
        for p in chunks.iter().flat_map(|c| c.contacts(s)) {
            gl.uniform2f(Some(&self.slope), 0., 0.);
            let y = s.combat.room.as_ref().map_or_else(
                || {
                    s.belfry().map_or_else(
                        || ground(s.zone.space, (millimeters(p.x), millimeters(p.z))).y,
                        |b| position(b.origin).y,
                    )
                },
                |v| position(v.origin).y,
            );
            self.quad(gl, 0, p.with_y(y + 0.055), 0.58, 1);
        }
        let cards = self.pool.fill(s, vp, t, self.bounds);
        if !cards.is_empty() {
            gl.uniform4fv_with_f32_array(Some(&self.particles), cards.as_flattened());
            gl.uniform1i(Some(&self.mode), 4);
            gl.uniform1f(Some(&self.time), if s.ui.reduced_motion { 0. } else { t });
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
mod tests {
    use super::*;

    #[test]
    fn distinct_obstacles_and_all_twelve_pads_follow_the_snapshot() {
        let (client, _) = crate::world_state::tests::joined();
        let mut b = crate::world_state::tests::encounter();
        b.phase = proto::BattlePhase::Placement;
        b.board_id = kernel::BoardId(1);
        b.placement_slots = [0, 1, 2, 3, 4, 5].map(|x| Cell::new(x, 12));
        b.red_slots = [7, 8, 9, 10, 11, 12].map(|x| Cell::new(x, 0));
        b.walkable_mask[0] = 0x1f80;
        b.walkable_mask[12] = 0x3f;
        b.pit_mask[12] = 1 << 9;
        b.pillar_mask[12] = 1 << 10;
        let mode = |cell: Cell| {
            let mask = b.walkable_mask[usize::try_from(cell.y).unwrap_or_default()];
            Patch::new(&b, cell.x, cell.y, mask).mode(&client.state(), &b)
        };
        assert_eq!(b.placement_slots.map(mode), [43; 6]);
        assert_eq!(b.red_slots.map(mode), [47; 6]);
        assert_eq!(mode(Cell::new(9, 12)), 46);
        assert_eq!(mode(Cell::new(10, 12)), 45);
        assert_eq!(mode(Cell::new(11, 12)), 0);
    }

    #[test]
    fn all_ring_subdivisions_follow_the_island_plane() {
        let mut b = crate::world_state::tests::encounter();
        b.mob_id = sim_core::HOLLOW_ECHO.id;
        b.board_id = kernel::BoardId(1);
        b.origin = sim_core::HOLLOW_ECHO.pos;
        b.origin.x_mm -= 6000;
        b.origin.z_mm -= 6000;
        for z in 0..13 {
            for x in 0..13 {
                let patch = Patch::new(&b, x, z, 8191);
                assert!((patch.center.y - 1.0).abs() < 0.00001);
                assert!(patch.heights.iter().all(|h| (h - 1.0).abs() < 0.00001));
            }
        }
    }
}
