//! Group 2. A draw references a contiguous run of CPU-selected instances.
//! Each shader reads column c of instance i at transforms[c * count + i].
use super::{FrameView, Scene};
use crate::render3d::{Chunk, Dyes, Mat4, Material, crown_fade, layer, palette, scene, tint};
use kernel::ClassId;

// Two vec4s per contact, shared with the 169-lane WebGL sprite uniform.
// The first holds the origin and phase, the second the direction (or
// projectile destination) and a small integer tag. Keep the newest contacts
// if a run of fast receipts overtakes the 650 ms visual lifetime.
impl FrameView<'_> {
    pub(in crate::render3d) fn contacts<'b>(
        state: &crate::world_state::State,
        out: &'b mut [[f32; 8]; 64],
    ) -> &'b [[f32; 8]] {
        let t = &state.combat.tactics;
        let calm = state.ui.reduced_motion;
        let mut n = 0;
        if !calm {
            for shot in t.projectiles() {
                let tag =
                    0xe | u16::from(t.cast_tint()) << 4 | u16::from(shot.class.is_none()) << 9;
                let (p, q) = (shot.from, shot.to);
                out[n] = [p.x, p.y, p.z, shot.progress, q.x, q.y, q.z, f32::from(tag)];
                n += 1;
            }
        }
        let mut defeat = None;
        for fx in t.bursts.iter().rev() {
            if n == out.len() || fx.age >= 0.65 {
                break;
            }
            let (p, d) = (fx.pos, fx.direction);
            let mut tag = fx.signature() | u16::from(calm) << 12;
            // The resolver emits Defeated immediately after the lethal
            // hit or tick. Share one flare, keeping both combat records.
            if defeat == Some((fx.unit, fx.age)) {
                n -= 1;
                tag |= 1 << 7;
            }
            defeat = (fx.kind == crate::world_state::Impact::Defeated).then_some((fx.unit, fx.age));
            out[n] = [p.x, p.y, p.z, fx.age / 0.65, d.x, d.y, d.z, f32::from(tag)];
            n += 1;
        }
        &out[..n]
    }
}

// Mirrored by the bit masks in gpu/passes.js. Only the color and shadow
// flags may be combined. Transparent draws keep their stable ordering.
#[derive(Clone, Copy)]
#[repr(u32)]
pub(in crate::render3d) enum Passes {
    Color = 1,
    ColorAndShadow = 3,
    Water = 4,
    Cascade = 8,
    Ambient = 16,
    CrownAndShadow = 34,
}

impl Passes {
    pub fn opaque(shadow: bool) -> Self {
        if shadow {
            Self::ColorAndShadow
        } else {
            Self::Color
        }
    }
}

pub(in crate::render3d) struct Surface(pub [f32; 40]);

impl Surface {
    pub fn new(mode: f32) -> Self {
        let mut words = [0.; 40];
        words[..4].fill(1.);
        words[4] = 0.8;
        words[6] = mode;
        words[12] = -1.;
        words[16..].fill(1.);
        Self(words)
    }

    pub fn material(m: &Material, mode: f32) -> Self {
        let mut out = Self::new(mode);
        out.0[..4].copy_from_slice(&m.base);
        out.0[4..6].copy_from_slice(&m.rough_metal);
        out.0[8..11].copy_from_slice(&m.emission);
        out.0[11] = f32::from(m.dye_zone);
        out
    }

    pub fn dye(&mut self, dyes: &Dyes) {
        for (lane, rgb) in self.0[16..].as_chunks_mut::<4>().0.iter_mut().zip(dyes) {
            lane[..3].copy_from_slice(rgb);
        }
    }

    // Phase, weight and look for a walking resident. A speaker stands still
    // and reuses the first lane for the jaw. The hinges live in hero.wgsl.
    pub fn gait(&mut self, (phase, weight, look): (f32, f32, f32)) {
        self.0[13..16].copy_from_slice(&[phase, weight, look]);
    }
}

#[derive(Default)]
pub(in crate::render3d) struct Packet {
    models: Vec<Mat4>,
    pub transforms: Vec<[f32; 4]>,
    pub surfaces: Vec<[f32; 40]>,
    pub bones: Vec<[f32; 16]>,
    pub commands: Vec<[u32; 6]>,
    pub peers: u32,
}

impl Packet {
    pub fn instance(&mut self, model: Mat4, surface: &Surface) {
        self.models.push(model);
        self.surfaces.push(surface.0);
    }

    pub fn len(&self) -> usize {
        self.models.len()
    }

    // One word for (asset, mesh, primitive), then the index and instance
    // ranges and pass mask. All counts are bounded by the validated GLB.
    pub fn draw(&mut self, key: [usize; 3], first: i32, count: i32, start: usize, passes: Passes) {
        let [asset, mesh, primitive] = key;
        let id = (asset << 16) | (mesh << 8) | primitive;
        let instances = self.len() - start;
        if count > 0 && instances > 0 {
            self.commands.push([
                u32::try_from(id).unwrap_or_default(),
                first.cast_unsigned(),
                count.cast_unsigned(),
                u32::try_from(start).unwrap_or_default(),
                u32::try_from(instances).unwrap_or_default(),
                passes as u32,
            ]);
        }
    }

    // Most parts are one whole primitive with its own instance.
    #[inline(never)]
    pub fn part(
        &mut self,
        key: [usize; 3],
        count: i32,
        model: &Mat4,
        surface: &Surface,
        passes: Passes,
    ) {
        self.instance(*model, surface);
        self.draw(key, 0, count, self.len() - 1, passes);
    }

    fn transpose(&mut self) {
        self.transforms.clear();
        for column in 0..4 {
            for model in &self.models {
                self.transforms.push(model.col(column).to_array());
            }
        }
    }

    pub fn prepare(&mut self, scene: &Scene, frame: FrameView<'_>) {
        self.models.clear();
        self.surfaces.clear();
        self.bones.clear();
        self.commands.clear();
        let s = frame.state;
        let outside = crate::zone_view::mainland(s.zone.space) && s.dungeon().is_none();
        let mut mask = layer::OPAQUE | layer::BLEND;
        if outside {
            mask |= layer::BAY;
            if s.combat.battle.is_none() {
                mask |= layer::CROWN;
            }
        }
        for chunk in &scene.chunks {
            self.chunk(chunk, mask, frame);
        }
        if outside {
            let tide = scene.chunks.iter().any(|c| c.index == 2);
            // The final six indices fill the opening until Solmere arrives.
            self.plane(4., if tide { 24 } else { 30 }, Passes::Water);
        }
        if s.zone.view.has_cloud_sea && s.dungeon().is_none() {
            // The far bank first, then the near one. water_vs sets their depth.
            self.plane(13., 30, Passes::Cascade);
            self.plane(14., 30, Passes::Cascade);
        }
        scene.heroes.pack_gpu(self);
        if let Some(plants) = scene.botany(s) {
            plants.pack_gpu(self, frame);
        }
        if let Some((start, count)) = frame.weather_particles() {
            // Generated quad vertices, with instance IDs in particle storage.
            self.commands.push([
                0,
                0,
                4,
                u32::from(start),
                u32::from(count),
                Passes::Ambient as u32,
            ]);
        }
        self.peers = scene.heroes.visible_peers();
        self.transpose();
    }

    fn plane(&mut self, mode: f32, count: i32, passes: Passes) {
        self.part(
            [15, 0, 0],
            count,
            &Mat4::IDENTITY,
            &Surface::new(mode),
            passes,
        );
    }

    #[expect(
        clippy::cast_precision_loss,
        reason = "Material modes are small exact integers"
    )]
    fn chunk(&mut self, c: &Chunk, mask: u8, frame: FrameView<'_>) {
        for (node, model, mode) in c.draws(mask) {
            let Some(mesh) = node.mesh else { continue };
            let fade = if node.name.ends_with("_Canopy") {
                crown_fade(c.index, model, frame.light)
            } else {
                0.
            };
            for (p, draw) in c.meshes[mesh].iter().enumerate() {
                let m = &c.materials[draw.material];
                let mode = draw.mode(mode);
                let mut surface = Surface::material(m, mode as f32);
                surface.0[7] = fade;
                if mode == 16 {
                    surface.gait(frame.state.resident_motion(0));
                } else if (19..=22).contains(&mode) && frame.state.dungeon().is_none() {
                    surface.0[13] = frame.state.camera.speaker().1;
                }
                // The mainland exporter labels translucent Cascade material 5.
                // On Dawnbreak, mode 12 also includes the opaque spray strips.
                let passes = if fade > 0. {
                    Passes::CrownAndShadow
                } else if mode == 12 || (m.blend && draw.material == 5) {
                    Passes::Cascade
                } else if m.blend || mode == 5 {
                    Passes::Water
                } else {
                    Passes::opaque(c.casts(node))
                };
                self.part([c.index, mesh, p], draw.count, &model, &surface, passes);
            }
        }
        if let Some(i) = c.cairn {
            let node = &c.nodes[i];
            let Some(mesh) = node.mesh else { return };
            for hero in frame.state.visible_heroes(frame.view) {
                let look = frame.state.look(hero);
                if ClassId(look[0]) != ClassId::GOLEMSMITH {
                    continue;
                }
                let model = scene::cairn(node, hero, frame.t);
                for (p, draw) in c.meshes[mesh].iter().enumerate() {
                    let mat = &c.materials[draw.material];
                    let mut surface = Surface::material(mat, 7.);
                    surface.0[..4].copy_from_slice(&tint(mat, Some(&palette(look))));
                    let key = [c.index, mesh, p];
                    self.part(key, draw.count, &model, &surface, Passes::ColorAndShadow);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
