//! Shadow and contact passes scan positions and mesh IDs. Only submitted
//! props need the remaining three affine columns and surface parameters.
use super::super::columns::Positions;
use super::{
    Environment, GlStateCache, Heroes, Mat4, Pass, Rigid, Vec3, casts_shadow, matrix, nature,
};
use bevy_math::Vec4;

struct Surface {
    basis: [Vec4; 3],
    gait: Option<(f32, f32, f32)>,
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
    pub(super) fn draw_props(&self, gl: &GlStateCache, heroes: &Heroes, env: Option<&Environment>) {
        for (pack, instances, plants, props) in [
            (&heroes.monsters, &heroes.enemies, false, false),
            (&heroes.world_props, &heroes.props, false, true),
            (&heroes.nature, &heroes.foliage, true, false),
        ] {
            let Some(pack) = pack else { continue };
            if instances.meshes.is_empty() {
                continue;
            }
            if env.is_some() {
                pack.bind(gl);
                if plants {
                    heroes.tone.set(gl, [1.; 3]);
                    let p = heroes.focus;
                    gl.uniform4f(Some(&heroes.plant_focus), p.x, p.y, p.z, 1.);
                    heroes.tint(gl, &[[1.; 3]; 4], 0.);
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
                } else if props {
                    if let Some((phase, weight, look)) = rigid.gait {
                        self.skinned.set(gl, 2);
                        gl.uniform1i(Some(&self.guide), i32::from(id));
                        gl.uniform4f(Some(&self.gait), phase, weight, heroes.wind + pos.x, look);
                    } else {
                        self.skinned.set(gl, 0);
                    }
                }
                if env.is_some() && !plants {
                    heroes.tone.set(gl, rigid.tint);
                    heroes.tint(gl, &[[1.; 3]; 4], rigid.flash);
                }
                matrix(gl, &self.model, rigid.model(pos));
                pack.draw(gl, mesh, env);
            }
            if env.is_some() && plants {
                gl.uniform4f(Some(&heroes.plant_focus), 0., 0., 0., 0.);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
