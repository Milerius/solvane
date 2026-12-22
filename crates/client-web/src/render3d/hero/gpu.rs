//! Use the exact pose, socket transforms and hood coverage of the GL passes.
use super::{Heroes, Instance, Mat4, Pack, wearables};
use crate::render3d::webgpu::{Packet, Passes, Surface, textured};

impl Heroes {
    pub(in crate::render3d) fn pack_gpu(&self, out: &mut Packet) {
        for (k, h) in self.keys.iter().zip(&self.instances) {
            let (class, mesh) = k.body();
            let Some((_, body)) = &self.bodies[class] else {
                continue;
            };
            let passes = Passes::opaque(k.shadow);
            let base = f32::from(u16::try_from(out.bones.len()).unwrap_or_default());
            out.bones.extend_from_slice(&h.pose.bones);
            let actor = Actor {
                instance: h,
                passes,
            };
            for (p, draw) in body.meshes[mesh].iter().enumerate() {
                let hidden = wearables::hidden_hair(k.gear[0], class, p);
                let mut surface = actor.surface(body, draw.material);
                surface.0[12] = base;
                out.instance(h.model, &surface);
                let key = [textured(10 + class), mesh, p];
                draw.uncovered(hidden, |first, count| {
                    out.draw(key, first, count, out.len() - 1, passes);
                });
            }
            for (idx, pack) in [&self.gear, &self.wearables].into_iter().enumerate() {
                let Some(pack) = pack else { continue };
                for (slot, &item) in k.gear.iter().enumerate() {
                    if let Some(mesh) = wearables::mesh(idx, slot, item) {
                        let model = h.model * h.pose.sockets[slot];
                        actor.gear(
                            out,
                            pack,
                            model,
                            textured(if idx == 0 { 6 } else { 17 }),
                            mesh,
                        );
                    }
                }
            }
        }
        for (id, pack, rigids) in [
            (textured(7), &self.monsters, &self.enemies),
            (textured(8), &self.world_props, &self.props),
            (textured(9), &self.nature, &self.foliage),
        ] {
            if let Some(pack) = pack {
                rigids.pack_gpu(out, pack, id, self.target);
            }
        }
    }
}

struct Actor<'a> {
    instance: &'a Instance,
    passes: Passes,
}

impl Actor<'_> {
    fn surface(&self, pack: &Pack, material: usize) -> Surface {
        let mut s = Surface::material(&pack.materials[material], 0.);
        s.dye(&self.instance.dyes);
        s.0[7] = self.instance.flash;
        s
    }

    fn gear(&self, out: &mut Packet, pack: &Pack, model: Mat4, id: usize, mesh: usize) {
        for (p, d) in pack.meshes[mesh].iter().enumerate() {
            let surface = self.surface(pack, d.material);
            out.part([id, mesh, p], d.count, &model, &surface, self.passes);
        }
    }
}
