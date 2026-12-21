//! One compact transform stream per template, shared by color and depth.
use super::{Gl, JsResult, Mat4, Program, State, Uniform, Vec3, matrix, scene::Draw, shaders};
use crate::{camera::in_frustum, glb};
use web_sys::WebGlBuffer;

pub fn visible(s: &State) -> bool {
    s.hero.preview_monster.is_none()
        && crate::zone_view::island(s.zone.space)
        && (s.combat.battle.is_none() || !s.combat.tactics.tactical())
}

struct Batch {
    draws: Vec<Draw>,
    roots: Vec<Mat4>,
    buffer: WebGlBuffer,
    count: i32,
    tree: bool,
}

struct Pass {
    program: Program,
    vp: Uniform,
    time: Uniform,
    material: Uniform,
    lighting: Option<[Uniform; 3]>,
}

impl Pass {
    fn new(gl: &Gl, depth: bool) -> JsResult<Self> {
        let frag = if depth {
            shaders::LEAF_DEPTH.into()
        } else {
            shaders::botanical()?
        };
        let program = Program::new(gl, &shaders::plant()?, &frag)?;
        let u = |name| program.uniform(gl, name);
        gl.uniform1i(Some(&u("leaves")?), 9);
        let lighting = if depth {
            None
        } else {
            gl.uniform1i(Some(&u("bark")?), 10);
            gl.uniform1i(Some(&u("u_shadow")?), 0);
            Some([u("u_light")?, u("eye")?, u("focus")?])
        };
        Ok(Self {
            vp: u("vp")?,
            time: u("time")?,
            material: u("material")?,
            lighting,
            program,
        })
    }
}

pub struct Plants {
    batches: Vec<Batch>,
    stream: Vec<f32>,
    actors: Vec<[f32; 4]>,
    depth: Pass,
    color: Pass,
}

impl Plants {
    pub fn upload(gl: &Gl, bytes: &[u8]) -> JsResult<Self> {
        let scene = glb::load(bytes, glb::Layout::Botanical)?;
        let mut batches = Vec::new();
        for &id in &scene.roots {
            let node = &scene.nodes[id];
            let mesh = node.mesh.ok_or("botanical template")?;
            let draws = Draw::mesh(gl, &scene.meshes[mesh])?;
            let roots = scene
                .placements
                .iter()
                .map(|&i| &scene.nodes[i])
                .filter(|n| n.mesh == Some(mesh))
                .map(|n| n.transform)
                .collect();
            let buffer = gl.create_buffer().ok_or("plant transforms")?;
            gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&buffer));
            for d in &draws {
                gl.bind_vertex_array(Some(&d.vao));
                // Four columns of the model matrix followed by the nearest actor.
                for (location, offset) in (4..9).zip([0, 16, 32, 48, 64]) {
                    gl.enable_vertex_attrib_array(location);
                    gl.vertex_attrib_pointer_with_i32(location, 4, Gl::FLOAT, false, 80, offset);
                    gl.vertex_attrib_divisor(location, 1);
                }
            }
            batches.push(Batch {
                draws,
                roots,
                buffer,
                count: 0,
                tree: node.name.starts_with("Tree_"),
            });
        }
        gl.bind_vertex_array(None);
        Ok(Self {
            batches,
            stream: vec![],
            actors: vec![],
            depth: Pass::new(gl, true)?,
            color: Pass::new(gl, false)?,
        })
    }

    pub fn crowns(&self) -> Vec<Vec3> {
        self.batches
            .iter()
            .filter(|b| b.tree)
            .flat_map(|b| b.roots.iter().map(|m| m.w_axis.truncate()))
            .collect()
    }
    pub fn prepare(&mut self, gl: &Gl, s: &State, vp: Mat4) {
        self.actors.clear();
        if !s.ui.reduced_motion {
            self.actors.extend(
                s.visible_heroes(vp)
                    .map(|p| p.pos.extend(p.speed).to_array()),
            );
            self.actors
                .extend(s.residents().map(|(_, p, _, _)| p.extend(0.5).to_array()));
            self.actors.extend(
                s.combat
                    .mobs
                    .iter()
                    .zip(s.combat.tactics.patrols)
                    .filter(|(m, _)| m.alive)
                    .map(|(_, p)| p.pos.extend(p.trot).to_array()),
            );
        }
        for b in &mut self.batches {
            self.stream.clear();
            for &m in &b.roots {
                let p = m.w_axis.truncate();
                let radius = if b.tree { 10. } else { 3.8 };
                if !s.outside_arena(p, radius)
                    || (p.distance_squared(s.camera.target) > (24. + radius).powi(2)
                        && !in_frustum(vp, p, radius * 1.6))
                {
                    continue;
                }
                let mut actor = [500.; 4];
                if !b.tree {
                    let mut best = 16.;
                    for &a in &self.actors {
                        let d = p.distance_squared(Vec3::new(a[0], a[1], a[2]));
                        if d < best {
                            best = d;
                            actor = a;
                        }
                    }
                }
                self.stream.extend(m.to_cols_array());
                self.stream.extend(actor);
            }
            b.count = i32::try_from(self.stream.len() / 20).unwrap_or_default();
            if b.count > 0 {
                gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&b.buffer));
                let data = js_sys::Float32Array::from(self.stream.as_slice());
                gl.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, &data, Gl::DYNAMIC_DRAW);
            }
        }
    }

    pub fn draw(&self, gl: &Gl, s: &State, time: f32, sun: Mat4, vp: Option<Mat4>) {
        let pass = if vp.is_some() {
            &self.color
        } else {
            &self.depth
        };
        gl.use_program(Some(&pass.program.0));
        gl.disable(Gl::CULL_FACE);
        matrix(gl, &pass.vp, vp.unwrap_or(sun));
        gl.uniform1f(Some(&pass.time), time);
        if let Some([light, eye, focus]) = &pass.lighting {
            matrix(gl, light, sun);
            gl.uniform3fv_with_f32_array(Some(eye), &s.camera.eye().to_array());
            gl.uniform3fv_with_f32_array(Some(focus), &(s.hero.local.pos + Vec3::Y).to_array());
        }
        for b in self.batches.iter().filter(|b| b.count > 0) {
            for d in &b.draws {
                gl.uniform1i(
                    Some(&pass.material),
                    i32::try_from(d.material).unwrap_or_default(),
                );
                gl.bind_vertex_array(Some(&d.vao));
                gl.draw_elements_instanced_with_i32(
                    Gl::TRIANGLES,
                    d.count,
                    Gl::UNSIGNED_SHORT,
                    0,
                    b.count,
                );
            }
        }
        if vp.is_some() {
            gl.enable(Gl::CULL_FACE);
        }
    }
}
