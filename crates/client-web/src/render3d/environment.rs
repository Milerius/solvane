use super::{Cached, Gl, JsResult, Mat4, Material, Program, State, Uniform, matrix, position};
use bevy_math::{Vec3, Vec4};

pub(super) fn climate<'a>(s: &'a State) -> &'a [f32; 4] {
    // Lamp switch 2 selects the three coastal light palettes independently
    // of the other indoor sky preset (the guild hall).
    if s.dungeon().is_some() {
        &[470., 0., 0., 2.]
    } else if s.hero.preview.is_some() || palette(s)[3] > 0.5 {
        &[470., 0., 0., 1.]
    } else {
        &s.zone.climate
    }
}

// The server publishes azimuth modulo 360. Use unwrapped degrees between
// the same knots to interpolate sub-permille samples without a midnight seam.
// Compare every knot and intermediate tick with sim-core in the native test.
pub(super) fn sun_axis(day: f32) -> Vec3 {
    let mut previous = Vec3::new(0., -16., 58.);
    for [at, altitude, azimuth] in [
        [90_i16, 0, 90],
        [180, 13, 110],
        [360, 58, 150],
        [470, 72, 180],
        [580, 47, 214],
        [720, 0, 270],
        [840, -18, 308],
        [930, -32, 360],
        [1000, -16, 418],
    ] {
        let next = Vec3::new(f32::from(at), f32::from(altitude), f32::from(azimuth));
        if day <= next.x {
            previous = previous.lerp(next, (day - previous.x) / (next.x - previous.x));
            break;
        }
        previous = next;
    }
    let moon = (-previous.y / 20.).clamp(0., 1.);
    let angle = previous.z + 180. * moon * moon * (3. - 2. * moon);
    let (x, z) = angle.to_radians().sin_cos();
    let (y, r) = previous.y.abs().max(11.).to_radians().sin_cos();
    Vec3::new(x * r, y, -z * r)
}
pub(super) fn palette<'a>(s: &'a State) -> &'a [f32; 4] {
    if s.dungeon().is_some() {
        &[0., 0., 0., 1.]
    } else {
        &s.zone.biome
    }
}

// Mirrored east and west. A contract test compares these centres to both GLBs.
pub(super) fn brazier(i: usize) -> Vec3 {
    let [x, y, z] = [
        [3.1, 1.52, 6.72],
        [6.65, 1.52, -3.58],
        [1.75, 1.84, -8.42],
        [4.12, 2.52, -11.42],
        [6.78, 2.52, -21.15],
        [3.24, 2.52, -26.69],
        [2.03, 3.04, -28.42],
        [4.21, 3.92, -31.34],
        [7.74, 3.92, -40.86],
        [6.32, 4.52, -46.74],
        [2.75, 4.52, -48.66],
    ][i / 2];
    Vec3::new(if i & 1 == 0 { -x } else { x }, y, z)
}

pub(super) struct Environment {
    eye: Uniform,
    sight: Uniform,
    arena: Cached<[f32; 4]>,
    combat_fx: Cached<[f32; 4]>,
    rows: Uniform,
    finish: Cached<[f32; 2]>,
    emissive: Cached<[f32; 3]>,
    biome: Cached<[f32; 4]>,
    light: Uniform,
    lamps: Uniform,
    climate: Cached<[f32; 4]>,
}

impl Environment {
    pub(super) fn new(gl: &Gl, shader: &Program) -> JsResult<Self> {
        let u = |key| shader.uniform(gl, key);
        gl.uniform1i(Some(&u("u_shadow")?), 0);
        let [
            eye,
            sight,
            arena,
            rows,
            finish,
            emissive,
            light,
            lamps,
            climate,
            biome,
        ] = shader.uniforms(
            gl,
            &[
                "u_cam_pos",
                "u_sight",
                "arena",
                "arenaRows[0]",
                "u_rough_metal",
                "u_emissive",
                "u_light",
                "u_lanterns[0]",
                "climate",
                "biome",
            ],
        )?;
        Ok(Self {
            eye,
            sight,
            arena: arena.into(),
            combat_fx: u("u_combat_fx")?.into(),
            rows,
            finish: finish.into(),
            emissive: emissive.into(),
            light,
            lamps,
            climate: climate.into(),
            biome: biome.into(),
        })
    }

    pub(super) fn set(&self, gl: &Gl, frame: &FrameLight, sight: Vec4) {
        self.combat_fx.set(gl, frame.combat_fx);
        if frame.arena.w != 0. || frame.combat_fx[3] > 0. {
            gl.uniform4fv_with_f32_array(Some(&self.rows), &frame.rows);
        }
        self.arena.set(gl, frame.arena.to_array());
        gl.uniform4fv_with_f32_array(Some(&self.eye), &frame.camera[0]);
        gl.uniform4fv_with_f32_array(Some(&self.sight), &sight.to_array());
        matrix(gl, &self.light, frame.sun);
        if frame.climate[3] >= 0.5 {
            gl.uniform4fv_with_f32_array(Some(&self.lamps), frame.lamps.as_flattened());
        }
        self.biome.set(gl, frame.biome);
        self.climate.set(gl, frame.climate);
    }

    pub(super) fn portrait(&self, gl: &Gl, eye: Vec3, focus: Vec3) {
        gl.uniform4fv_with_f32_array(Some(&self.eye), &eye.extend(eye.distance(focus)).to_array());
        self.arena.set(gl, [0.; 4]);
        self.combat_fx.set(gl, [0., 1., 0., 0.]);
        self.biome.set(gl, [0.62, 0.38, 0., 0.]);
        self.climate.set(gl, [470., 0., 0., 0.]);
        // The studio sits outside the field's projected shadow map.
        matrix(
            gl,
            &self.light,
            Mat4::from_translation(bevy_math::Vec3::X * 5.),
        );
    }

    pub(super) fn surface(&self, gl: &Gl, m: &Material) {
        self.finish.set(gl, m.rough_metal);
        self.emissive.set(gl, m.emission);
    }
}

// Shared by the vertex-colored and textured programs. Close-ups target
// the speaker, but the vegetation cutaway must still follow the player.
pub(super) struct FrameLight {
    pub sun: Mat4,
    pub focus: Vec3,
    pub sight: Vec4,
    pub plants: Vec4,
    // Eye and target, with distance and reciprocal for the foliage cutaway.
    pub camera: [[f32; 4]; 2],
    pub arena: Vec4,
    pub combat_fx: [f32; 4],
    pub rows: [f32; 32],
    pub lamps: [[f32; 4]; 6],
    pub biome: [f32; 4],
    pub climate: [f32; 4],
}

fn camera_ray(eye: Vec3, focus: Vec3) -> Vec4 {
    let line = eye - focus;
    let inv = line.length().max(0.0001).recip();
    (line * inv).extend(inv)
}

// Two 13-row bitfields leave two vec3s free. Store screen centres (NDC XY,
// positive eye distance), unchanged by WebGPU depth remapping or reverse Z.
fn board(s: &State, vp: Mat4, fx: [f32; 4]) -> (Vec4, [f32; 32]) {
    let t = &s.combat.tactics;
    let mut rows = [0.; 32];
    let project = |p: Vec3| {
        let clip = vp * (p + Vec3::Y * 0.96).extend(1.);
        let w = clip.w.max(0.001);
        [clip.x / w, clip.y / w, clip.w]
    };
    if let Some(b) = s.combat.battle.as_ref() {
        for i in 0..13 {
            rows[i] = f32::from(b.walkable_mask[i] | b.pillar_mask[i] | b.pit_mask[i]);
            rows[i + 16] = f32::from(b.pit_mask[i]);
        }
        let pose = |id| {
            let v = t.visual[usize::from(id)];
            project(v.pos + Vec3::Y * v.hop + t.life(b, id).recoil)
        };
        let active = t.displayed_actor(b.active_unit);
        let local = b
            .units
            .iter()
            .find(|u| u.owner == Some(s.hero.local.id))
            .map_or(active, |u| u.id);
        rows[13..16].copy_from_slice(&pose(local));
        rows[29..].copy_from_slice(&pose(active));
        return (crate::world_state::arena_center(b).extend(1.), rows);
    }
    if fx[3] > 0. {
        rows[13..16].copy_from_slice(&project(s.hero.local.pos));
    }
    if fx[0] > 0. || fx[1] < 1. {
        rows[..13].copy_from_slice(&t.display.mask.map(f32::from));
        return (t.display.center.extend(-1.), rows);
    }
    (Vec4::ZERO, rows)
}

impl FrameLight {
    pub fn new(s: &State, time: f32, sun: Mat4, vp: Mat4) -> Self {
        let eye = s.camera.eye();
        let player = s.hero.local.pos + Vec3::Y * 0.55;
        let plants = camera_ray(eye, player);
        let (focus, sight) = if s.camera.close_up() {
            (s.camera.target, camera_ray(eye, s.camera.target))
        } else {
            (player, plants)
        };
        let display = &s.combat.tactics.display;
        let combat_fx = display.uniforms(s.combat.battle.is_some(), s.combat.room.is_some());
        let (arena, rows) = board(s, vp, combat_fx);
        let climate = *climate(s);
        let lamps = if climate[3] >= 0.5 {
            Self::lamps(s, time)
        } else {
            [[0.; 4]; 6]
        };
        let distance = eye.distance(s.camera.target).max(0.0001);
        Self {
            sun,
            focus,
            sight,
            plants,
            camera: [
                eye.extend(distance).to_array(),
                s.camera.target.extend(distance.recip()).to_array(),
            ],
            rows,
            arena,
            combat_fx,
            lamps,
            biome: *palette(s),
            climate,
        }
    }

    fn lamps(s: &State, time: f32) -> [[f32; 4]; 6] {
        // Keep the six nearest fixtures, including bridge lamps near a border.
        let mut distances = [f32::INFINITY; 6];
        let mut lamps = [[0., -100., 0.]; 6];
        let hearth = crate::zone_view::interior(s.zone.space)
            .then(|| position(sim_core::AUDIO_ANCHORS[3].1));
        let fixtures = sim_core::LANTERN_POSITIONS
            .iter()
            .enumerate()
            .filter(|(i, _)| crate::zone_view::has_lamps(s.zone.space, *i))
            .flat_map(|(_, lights)| lights.iter().copied().map(position))
            .chain(hearth);
        let mut consider = |v: Vec3| {
            let mut distance = v.distance_squared(s.camera.target);
            if distance >= distances[5] {
                return;
            }
            let mut point = v.to_array();
            for (best, slot) in distances.iter_mut().zip(&mut lamps) {
                if distance < *best {
                    std::mem::swap(best, &mut distance);
                    std::mem::swap(slot, &mut point);
                }
            }
        };
        if s.dungeon().is_some() {
            for i in 0..22 {
                consider(brazier(i));
            }
        } else {
            for point in fixtures.chain(s.zone.view.lamps.iter().copied()) {
                consider(point);
            }
        }
        let mut lights = [[0.; 4]; 6];
        for (slot, [x, y, z]) in lights.iter_mut().zip(lamps) {
            let phase = x * 1.7 + z * 0.6;
            let flicker =
                0.98 + 0.025 * (time * 3.2 + phase).sin() + 0.015 * (time * 5.1 + phase).sin();
            if y > -100. {
                *slot = [x, y, z, flicker];
            }
        }
        lights
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_nearest_six_lights_reach_the_wings_and_both_levels() {
        use crate::render3d::shadow::Shadow;
        use crate::world_state::tests::{joined, snapshot_tick};
        let (mut client, mut peer) = joined();
        peer.pos = sim_core::SHRINE_SPAWN_POS;
        peer.space = crate::zone_view::SHRINE;
        snapshot_tick(&mut client, vec![peer], 2, 2);
        client.frame(0.02);
        let hearth = position(sim_core::AUDIO_ANCHORS[3].1);
        let sun = Shadow::matrix(&client.state());
        for &p in sim_core::LANTERN_POSITIONS[3] {
            let clip = sun.project_point3(position(p)).abs();
            assert!(clip.max_element() < 0.88, "shadow map fades at {p:?}");
        }
        for (x, z) in [
            (0, 8750),
            (250, 1750),
            (250, -4750),
            (-9750, 1250),
            (9750, 1250),
            (-4750, -3750),
            (4750, -3750),
            (250, -8750),
        ] {
            let at = crate::world_state::ground(crate::zone_view::SHRINE, (x, z)) + Vec3::Y;
            client.state_mut().camera.target = at;
            assert_eq!(Shadow::matrix(&client.state()), sun);
            let frame = FrameLight::new(&client.state(), 0.2, sun, Mat4::IDENTITY);
            assert_eq!(frame.climate[3], 1.);
            let mut last = 0.;
            for [lx, ly, lz, power] in frame.lamps {
                let p = Vec3::new(lx, ly, lz);
                let d = p.distance(at);
                assert!(d >= last && power > 0.9);
                if last == 0. {
                    assert!(d < 4.2, "no light near {at:?}");
                    if z == -4750 {
                        assert_eq!(p, hearth);
                    }
                }
                last = d;
            }
        }
    }

    #[test]
    fn sight_projection_matches_the_fragment_equation() {
        let focus = Vec3::new(-20., 0.55, 37.);
        for line in [Vec3::X, Vec3::Y * 5., Vec3::new(6., 12., -7.)] {
            let eye = focus + line;
            let ray = camera_ray(eye, focus);
            let unit = (eye - focus).normalize();
            assert!(ray.truncate().distance(unit) < 1e-6);
            for depth in [-4., 0., 0.86, 3., 16.] {
                let rel = Vec3::new(0.8, 0.2, 0.) + unit * depth;
                let d = rel.dot(unit);
                let before = (rel - unit * d).length() / (1. - d / eye.distance(focus)).max(0.25);
                let d = rel.dot(ray.truncate());
                let after = (rel - ray.truncate() * d).length() / (1. - d * ray.w).max(0.25);
                assert!((before - after).abs() < 0.00002);
            }
        }
        assert!(camera_ray(focus, focus).is_finite());
    }

    #[test]
    fn orbit_tracks_the_published_sky_for_every_tick() {
        for phase in 0..1000_u16 {
            let sun = sim_core::world_time::EnvironmentState {
                tick: 0,
                day_phase_permille: phase,
            };
            let el = sun.sun_elevation_deg();
            let moon = (-el / 20.).clamp(0., 1.);
            let angle = sun.sun_azimuth_deg() + 180. * moon * moon * (3. - 2. * moon);
            let dir = sun_axis(f32::from(phase)).as_dvec3();
            assert!((dir.y - el.abs().max(11.).to_radians().sin()).abs() < 0.00001);
            assert!((angle.to_radians() - dir.x.atan2(-dir.z)).sin().abs() < 0.00001);
        }
    }

    #[test]
    fn orbit_matches_solar_noon_and_moonlight_stays_above_the_horizon() {
        let noon = sun_axis(470.);
        assert!((noon.y - 72_f32.to_radians().sin()).abs() < 0.00001);
        assert!(noon.z > 0.3 && noon.x.abs() < 0.00001);
        assert!(sun_axis(90.).x > 0.9 && sun_axis(720.).x < -0.9);
        let mut last = sun_axis(999.99);
        for i in 0..10_000_u16 {
            let axis = sun_axis(f32::from(i) * 0.1);
            assert!(axis.is_normalized() || (axis.length() - 1.).abs() < 0.0004);
            assert!(axis.y > 0.18);
            assert!(axis.distance(last) < 0.009);
            last = axis;
        }
    }
}
