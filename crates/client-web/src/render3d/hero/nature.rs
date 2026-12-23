//! Ground the exported root pivots once, then animate only visible plants.
use super::{Frustum, Mat4, Rigid, Vec3};
use crate::world_state::ground;
use crate::zone_view::MAINLAND;
use kernel::RegionId;
use sim_core::{FreeWorldMap as Map, POND_CENTER, SKIFF_SOLMERE_WATER};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Species {
    Oak,
    Cypress,
    Maple,
    Shrub,
    Grass,
    Boulder,
    Lily,
    Reed,
}
use Species::{Boulder, Cypress, Grass, Lily, Maple, Oak, Reed, Shrub};

// Mesh in GLB order, X/Z in mm, uniform scale as a percentage.
// Large roots occupy blocked cells, leaving the server's walk grid unchanged.
#[rustfmt::skip]
const FOUNDING: &[(Species, i16, i16, u8)] = &[
    // Valdoria meadow, waterfall and the back of the Guild Shrine.
    (Oak, -5960, -4840, 94), (Oak, -4480, -5680, 85),
    (Oak, 640, -6160, 91), (Oak, 4320, -5860, 103),
    (Oak, 8020, -1680, 86), (Oak, 7260, 4260, 98), (Oak, -6500, 4340, 102),
    (Boulder, -150, -3760, 68), (Boulder, 2360, -1760, 89),
    (Boulder, 1920, 5800, 71), (Boulder, -2860, 4060, 82),
    // The two medallions and their planted margins.
    (Shrub, -5280, -960, 72), (Shrub, -2660, 2580, 68), (Shrub, -2650, 3300, 77),
    (Shrub, 2680, 2280, 69), (Shrub, 5800, 2400, 78), (Shrub, 6540, 2300, 65),
    (Shrub, -5920, 2800, 80),
    (Grass, -6880, 2470, 94), (Grass, -5360, 2980, 86), (Grass, -4180, 3820, 95),
    (Grass, -3940, 4520, 104), (Grass, -5960, -3680, 82), (Grass, -3380, -5390, 94),
    (Grass, 4430, 4040, 98), (Grass, 5300, 3200, 83),
    // Keep an open channel through the middle for the koi.
    (Lily, -1400, 3170, 94), (Lily, 180, 4670, 91),
    (Lily, 1520, 3970, 76), (Lily, 960, 2700, 88),
    (Reed, -2140, 2450, 75), (Reed, -1700, 5570, 86),
    (Reed, 2500, 3160, 88), (Reed, 2540, 4930, 74),

    // Solmere, from the abbey walk to the upper cloister and drowned columns.
    (Cypress, 18680, -2280, 81), (Cypress, 16460, 4280, 68),
    (Cypress, 27260, -1200, 84), (Cypress, 32610, -2240, 75),
    (Cypress, 30680, 4180, 78), (Cypress, 29020, 4200, 64),
    (Boulder, 16020, 6890, 62), (Boulder, 27310, 4100, 53),
    (Shrub, 17500, 3220, 68), (Shrub, 18260, 3180, 57),
    (Shrub, 14960, 3490, 63), (Shrub, 28480, 4230, 61), (Shrub, 31840, -2080, 63),
    (Lily, 22160, 4720, 68), (Lily, 22740, 5450, 82), (Lily, 22280, -1660, 90),
    (Reed, 19660, 4880, 88), (Reed, 20030, 6080, 73), (Reed, 27270, -100, 79),

    // Aethelwood watchtower, amber glades and Singing Spring.
    (Maple, -6840, -27240, 69), (Maple, -10340, -22420, 81),
    (Maple, -3920, -21420, 102), (Maple, -2960, -26280, 67),
    (Maple, -7960, -17000, 92), (Maple, 2930, -27030, 97),
    (Boulder, -7050, -16520, 66), (Boulder, -2060, -24600, 69),
    (Shrub, -8180, -17990, 75), (Shrub, -10350, -19340, 63),
    (Shrub, 210, -17800, 68), (Shrub, -6800, -28060, 84),
    (Grass, -5740, -16240, 89), (Grass, -4180, -16140, 78),
    (Grass, -1210, -17170, 96), (Grass, -7840, -20630, 88), (Grass, 3120, -25480, 94),
    (Reed, -2380, -21320, 87), (Reed, 1710, -21510, 92),
    (Reed, -1410, -25010, 70), (Reed, 1460, -20680, 85),
];

/// The list was planted by hand on the 96-cell map. A larger export carries its
/// own flora in the chunks, and these roots would stand in its streets.
const fn planted(grid_width: u16) -> &'static [(Species, i16, i16, u8)] {
    if grid_width == 96 { FOUNDING } else { &[] }
}
const NATURE_INSTANCES: &[(Species, i16, i16, u8)] = planted(sim_core::GRID_WIDTH);

pub(crate) fn under_tree(p: Vec3) -> bool {
    NATURE_INSTANCES.iter().any(|&(kind, x, z, size)| {
        let delta = Vec3::new(p.x - f32::from(x) * 0.001, 0., p.z - f32::from(z) * 0.001);
        matches!(kind, Oak | Maple) && delta.length_squared() < (0.024 * f32::from(size)).powi(2)
    })
}

pub(super) fn flexible(mesh: usize) -> bool {
    mesh != Boulder as usize && mesh != Lily as usize
}

pub(super) fn tree(mesh: usize) -> bool {
    mesh <= Maple as usize
}

#[derive(Default)]
pub(super) struct Plantings {
    positions: super::super::columns::Positions,
    scale: Vec<f32>,
    basis: Vec<Mat4>,
}

impl Plantings {
    pub fn iter(&self) -> impl Iterator<Item = Plant<'_>> {
        self.positions.iter().enumerate().map(|(i, pos)| Plant {
            pos,
            species: NATURE_INSTANCES[i].0,
            scale: self.scale[i],
            basis: &self.basis[i],
        })
    }
}

pub(super) const LILY: u16 = Lily as u16;
pub(super) const BOULDER: u16 = Boulder as u16;
pub(super) const COUNT: usize = NATURE_INSTANCES.len();

pub(super) struct Plant<'a> {
    species: Species,
    pub(super) pos: Vec3,
    scale: f32,
    basis: &'a Mat4,
}

pub(super) fn layout() -> Plantings {
    let mut positions = super::super::columns::Positions::new(COUNT);
    let mut scales = Vec::with_capacity(COUNT);
    let mut basis = Vec::with_capacity(COUNT);
    for &(species, x, z, size) in NATURE_INSTANCES {
        let (x, z) = (i32::from(x), i32::from(z));
        let scale = f32::from(size) * 0.01;
        let mut pos = ground(MAINLAND, (x, z));
        if species == Lily {
            // The koi pivot is 25 mm below Anim_Pond. Leave half the pad's
            // 20 mm offset above the water, even at the trough of the bob.
            let surface = if Map::region_at_mm(x, z) == RegionId::Solmere {
                SKIFF_SOLMERE_WATER.y_mm
            } else {
                POND_CENTER.y_mm + 25
            };
            pos.y = crate::camera::meters(surface) - 0.01 * scale;
        }
        positions.push(pos);
        scales.push(scale);
        let yaw = pos.x * 2.37 + pos.z * 1.73;
        basis.push(Mat4::from_rotation_y(yaw) * Mat4::from_scale(Vec3::splat(scale)));
    }
    Plantings {
        positions,
        scale: scales,
        basis,
    }
}

impl Plant<'_> {
    pub(super) fn visible(&self, view: &Frustum, time: f32) -> Option<Rigid> {
        // The small standing sphere alone would pop tall crowns at the edge.
        if !(view.actor(self.pos)
            || matches!(self.species, Oak | Cypress | Maple)
                && view.sphere(self.pos + Vec3::Y * (2.1 * self.scale), 2.8 * self.scale))
        {
            return None;
        }
        let mut pos = self.pos;
        let phase = time * 1.35 + pos.x * 0.7 - pos.z * 0.42;
        let strength = match self.species {
            Oak | Maple => 0.014,
            Cypress => 0.009,
            Shrub => 0.022,
            Grass => 0.095,
            Reed => 0.065,
            Boulder => 0.,
            Lily => {
                pos.y += 0.004 * phase.sin();
                0.
            }
        };
        let mut model = Mat4::from_translation(pos);
        if strength > 0. {
            model *= Mat4::from_rotation_z(strength * phase.sin())
                * Mat4::from_rotation_x(0.55 * strength * (phase * 0.73).cos());
        }
        model *= *self.basis;
        Some(Rigid {
            mesh: self.species as u16,
            tint: [1.; 3],
            gait: Default::default(),
            model,
            flash: 0.,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{camera::Camera, world_state::position};
    use kernel::SurfaceKind;
    use sim_core::{
        GRID_DEPTH, GRID_WIDTH, HARVEST_NODES, ROAMING_MOBS, SHRINE_ENTRANCE_POS, TALLY_ALTAR_POS,
    };

    #[test]
    fn regional_plantings_are_grounded_animated_and_culled() -> Result<(), &'static str> {
        let mut counts = [[0; 8]; 3];
        for (plant, &(species, x, z, _)) in layout().iter().zip(NATURE_INSTANCES) {
            let (x, z) = (i32::from(x), i32::from(z));
            let region = Map::region_at_mm(x, z);
            let surface = Map::surface_at_mm(MAINLAND, x, z);
            let vp = Camera::new(plant.pos).view_proj(1.);
            let first = plant
                .visible(&Frustum::new(vp), 0.)
                .ok_or("missing plant")?;
            let next = plant
                .visible(&Frustum::new(vp), 0.6)
                .ok_or("missing plant")?;
            counts[region as usize][usize::from(first.mesh)] += 1;
            assert_eq!(first.model == next.model, species == Boulder);
            let far = Camera::new(plant.pos + Vec3::X * 100.).view_proj(1.);
            assert!(plant.visible(&Frustum::new(far), 0.).is_none());
            if species == Lily {
                assert_eq!(surface, SurfaceKind::Water);
                let water = if region == RegionId::Valdoria {
                    -0.19
                } else {
                    -0.35
                };
                for model in [first.model, next.model] {
                    let pad = model.transform_point3(Vec3::Y * 0.02);
                    assert!((0.0..0.015).contains(&(pad.y - water)));
                }
            } else {
                assert_eq!(plant.pos, ground(MAINLAND, (x, z)));
                assert!(matches!(surface, SurfaceKind::Grass | SurfaceKind::Blocked));
            }
        }
        assert_eq!(planted(480), []);
        if NATURE_INSTANCES.is_empty() {
            return Ok(());
        }
        assert_eq!(
            counts,
            [
                [7, 0, 0, 7, 8, 4, 4, 4],
                [0, 6, 0, 5, 0, 2, 3, 3],
                [0, 0, 6, 4, 5, 2, 0, 4],
            ]
        );
        Ok(())
    }

    #[test]
    fn trees_and_boulders_clear_walkable_centers_landmarks_and_patrol_routes() {
        for (plant, &(kind, x, z, _)) in layout().iter().zip(NATURE_INSTANCES) {
            // Radial clearance of roots and boulders at their authored scale.
            let radius = plant.scale
                * match kind {
                    Oak => 0.76,
                    Cypress => 0.63,
                    Maple => 0.60,
                    Boulder => 0.83,
                    _ => continue,
                };
            assert_eq!(
                Map::surface_at_mm(MAINLAND, x.into(), z.into()),
                SurfaceKind::Blocked
            );
            let clear = |p: Vec3, margin: f32| {
                let d = (p - plant.pos).with_y(0.).length();
                assert!(d > radius + margin, "{kind:?} ({x},{z}) to {p:?} = {d}");
            };
            for row in 0..GRID_DEPTH {
                for col in 0..GRID_WIDTH {
                    let center = Map::cell_center_mm(MAINLAND, col, row);
                    let surface = Map::surface_at_mm(MAINLAND, center.0, center.1);
                    if surface.is_walkable() {
                        let margin = if surface == SurfaceKind::Bridge {
                            0.4
                        } else {
                            0.08
                        };
                        clear(ground(MAINLAND, center), margin);
                    }
                }
            }
            clear(position(SHRINE_ENTRANCE_POS), 1.5);
            clear(
                ground(MAINLAND, (TALLY_ALTAR_POS.x_mm, TALLY_ALTAR_POS.z_mm)),
                1.5,
            );
            for site in HARVEST_NODES {
                clear(position(site.pos), 0.45);
            }
            for group in ROAMING_MOBS {
                let (left, top) = group.start;
                let px = i32::from(x).clamp(left, left + 1000);
                let pz = i32::from(z).clamp(top, top + 1000);
                clear(ground(MAINLAND, (px, pz)), 0.55);
            }
            for id in 0..3 {
                for tick in 0..512 {
                    clear(position(sim_core::npc_pose(id, tick).0), 0.4);
                }
            }
        }
    }
}
