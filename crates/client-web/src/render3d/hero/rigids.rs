//! Shadow and contact passes scan positions and mesh IDs. Only submitted
//! props need the remaining three affine columns and surface parameters.
use super::super::columns::Positions;
use super::{
    GlStateCache, Heroes, Mat4, Pass, Programs, Rigid, Vec3, casts_shadow, matrix, nature,
};
use crate::render3d::webgpu::{Packet, Passes, Surface as GpuSurface, textured};
use bevy_math::Vec4;

// The first props are the walking guides.
const GUIDES: u16 = 3;

struct Surface {
    basis: [Vec4; 3],
    gait: (f32, f32, f32),
    tint: [f32; 3],
    flash: f32,
}

impl Surface {
    fn model(&self, pos: Vec3) -> Mat4 {
        let [x, y, z] = self.basis;
        Mat4::from_cols(x, y, z, pos.extend(1.))
    }
}

pub(super) struct Rigids {
    pub(super) positions: Positions,
    meshes: Vec<u16>,
    surfaces: Vec<Surface>,
}

impl Rigids {
    pub(super) fn new(count: usize) -> Self {
        Self {
            positions: Positions::new(count),
            meshes: Vec::with_capacity(count),
            surfaces: Vec::with_capacity(count),
        }
    }

    pub(super) fn push(&mut self, r: &Rigid) {
        let m = r.model;
        self.positions.push(m.w_axis.truncate());
        self.meshes.push(r.mesh);
        self.surfaces.push(Surface {
            basis: [m.x_axis, m.y_axis, m.z_axis],
            gait: r.gait,
            tint: r.tint,
            flash: r.flash,
        });
    }

    pub(super) fn extend(&mut self, rigids: impl IntoIterator<Item = Rigid>) {
        for r in rigids {
            self.push(&r);
        }
    }

    pub(super) fn pack_gpu(&self, out: &mut Packet, pack: &super::Pack, id: usize, target: Vec3) {
        for ((pos, mesh), rigid) in self.roots().zip(&self.surfaces) {
            // Deformation modes of hero.wgsl. Guides are 4 to 6, plants 8 to 15,
            // the three animals -1 to -3.
            let mesh_mode = f32::from(mesh);
            let mode = if id == textured(9) {
                8. + mesh_mode
            } else if id == textured(8) && mesh < GUIDES {
                4. + mesh_mode
            } else if id == textured(7) {
                -1. - mesh_mode
            } else {
                0.
            };
            let model = rigid.model(pos);
            let mesh = usize::from(mesh);
            let passes = Passes::opaque(casts_shadow(target, pos));
            for (p, d) in pack.meshes[mesh].iter().enumerate() {
                let mut surface = GpuSurface::material(&pack.materials[d.material], mode);
                surface.0[..3].copy_from_slice(&rigid.tint);
                surface.0[7] = rigid.flash;
                surface.gait(rigid.gait);
                out.part([id, mesh, p], d.count, &model, &surface, passes);
            }
        }
    }

    pub(super) fn clear(&mut self) {
        self.positions.clear();
        self.meshes.clear();
        self.surfaces.clear();
    }

    pub(super) fn roots(&self) -> impl Iterator<Item = (Vec3, u16)> + '_ {
        self.positions.iter().zip(self.meshes.iter().copied())
    }
}

impl Pass {
    pub(super) fn draw_props(&self, gl: &GlStateCache, heroes: &Heroes, color: Option<&Programs>) {
        let env = color.map(|programs| &programs.env);
        for (pack, instances, plants, props) in [
            (&heroes.monsters, &heroes.enemies, false, false),
            (&heroes.world_props, &heroes.props, false, true),
            (&heroes.nature, &heroes.foliage, true, false),
        ] {
            let Some(pack) = pack else { continue };
            if instances.meshes.is_empty() {
                continue;
            }
            if let Some(programs) = color {
                pack.bind(gl);
                if plants {
                    let p = heroes.focus;
                    gl.uniform4f(Some(&programs.plant_focus), p.x, p.y, p.z, 1.);
                    programs.tint(gl, &[[1.; 3]; 4], 0.);
                }
            }
            for ((pos, id), rigid) in instances.roots().zip(&instances.surfaces) {
                if env.is_none() && !casts_shadow(heroes.target, pos) {
                    continue;
                }
                let mesh = usize::from(id);
                if plants {
                    let crown = nature::tree(mesh);
                    let t = if nature::flexible(mesh) {
                        heroes.wind
                    } else {
                        -1.
                    };
                    self.skinned.set(gl, if crown { 3 } else { 0 });
                    self.breeze.set(gl, t);
                } else if !props || id < GUIDES {
                    let (phase, weight, look) = rigid.gait;
                    self.skinned.set(gl, if props { 2 } else { 4 });
                    gl.uniform1i(Some(&self.guide), i32::from(id));
                    gl.uniform4f(Some(&self.gait), phase, weight, heroes.wind + pos.x, look);
                } else {
                    self.skinned.set(gl, 0);
                }
                if let Some(programs) = color {
                    programs.tone.set(gl, rigid.tint);
                    if !plants {
                        programs.tint(gl, &[[1.; 3]; 4], rigid.flash);
                    }
                }
                matrix(gl, &self.model, rigid.model(pos));
                pack.draw(gl, mesh, env);
            }
            if let Some(programs) = color
                && plants
            {
                gl.uniform4f(Some(&programs.plant_focus), 0., 0., 0., 0.);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Draw, Pack, glb};
    use super::*;
    use crate::JsResult;

    #[test]
    fn rigid_columns_stay_aligned_across_reorders() {
        let mut batch = Rigids::new(4);
        let capacity = batch.surfaces.capacity();
        for order in [[0, 2, 4, 10], [4, 2, 10, 0]] {
            batch.clear();
            for id in order {
                batch.push(&Rigid::patrol(id, Vec3::X, 0.51, 2.));
            }
            assert_eq!(batch.surfaces.capacity(), capacity);
            assert_eq!(batch.roots().count(), order.len());
            for ((p, mesh), (surface, id)) in batch.roots().zip(batch.surfaces.iter().zip(order)) {
                let input = Rigid::patrol(id, Vec3::X, 0.51, 2.);
                assert_eq!(input.mesh, mesh);
                assert_eq!(input.model, surface.model(p));
            }
        }
    }

    fn packed(bytes: &[u8], layout: glb::Layout, id: usize, rigids: &Rigids) -> JsResult<Packet> {
        let scene = glb::load(bytes, layout)?;
        let mut meshes = Vec::new();
        for mesh in &scene.meshes {
            meshes.push(Draw::mesh(None, mesh)?);
        }
        let pack = Pack {
            meshes,
            materials: scene.materials,
            textures: vec![],
        };
        let mut out = Packet::default();
        rigids.pack_gpu(&mut out, &pack, id, Vec3::ZERO);
        assert!(
            out.commands
                .iter()
                .all(|c| c[0] >> 16 == u32::try_from(id).unwrap_or_default())
        );
        Ok(out)
    }

    #[test]
    fn walking_guides_reach_webgpu_with_their_mesh_and_gait() -> JsResult {
        let mut props = Rigids::new(4);
        for id in 0..4_u8 {
            let mut guide = Rigid::patrol(id, Vec3::X, 0.51, 2.);
            if id < 3 {
                guide.gait = (1.7, 0.9, -0.3 * f32::from(id));
            }
            props.push(&guide);
        }
        let out = packed(
            include_bytes!("../../../../../assets/runtime/world_npcs_and_altars.glb"),
            glb::Layout::WorldProps,
            textured(8),
            &props,
        )?;
        let mut seen = [0; 4];
        for command in &out.commands {
            let mesh = command[0] >> 8 & 255;
            let words = &out.surfaces[usize::try_from(command[3]).unwrap_or_default()];
            seen[usize::try_from(mesh).unwrap_or_default()] += 1;
            assert_eq!(words[12], -1.);
            if mesh < 3 {
                let mesh = f32::from(u8::try_from(mesh).unwrap_or_default());
                assert_eq!(words[6], 4. + mesh);
                assert_eq!(words[13..16], [1.7, 0.9, -0.3 * mesh]);
            } else {
                assert_eq!(words[6], 0., "the Tally Altar stays put");
                assert_eq!(words[13..16], [0.; 3]);
            }
        }
        assert!(seen.iter().all(|&n| n > 0));
        Ok(())
    }

    #[test]
    fn plants_tag_their_species_and_wgsl_agrees_on_crowns_and_stiff_roots() -> JsResult {
        let mut foliage = Rigids::new(8);
        for species in 0..8 {
            foliage.push(&Rigid::patrol(species, Vec3::X, 0., 0.));
        }
        let out = packed(
            include_bytes!("../../../../../assets/runtime/nature_foliage_pack.glb"),
            glb::Layout::Nature,
            textured(9),
            &foliage,
        )?;
        let shader = include_str!("../../../../../assets/shaders_wgsl/hero.wgsl");
        assert!(shader.contains("return mode >= 8.0 && mode <= 15.0;"));
        assert!(shader.contains("plant(mode) && mode != 13.0 && mode != 14.0"));
        assert!(shader.contains("out.world.y-model[3].y,mode <= 10.0"));
        for command in &out.commands {
            let mesh = u16::try_from(command[0] >> 8 & 255).unwrap_or_default();
            let words = &out.surfaces[usize::try_from(command[3]).unwrap_or_default()];
            let mode = 8 + mesh;
            assert_eq!(words[6], f32::from(mode));
            assert_eq!(nature::flexible(mesh.into()), mode != 13 && mode != 14);
            assert_eq!(nature::tree(mesh.into()), mode <= 10);
        }
        assert!(out.commands.len() >= 8);
        Ok(())
    }
}
