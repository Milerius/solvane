//! One compact transform stream per template, shared by color and depth.
use super::columns::{HEROES, PATROLS, Positions};
use super::environment::FrameLight;
use super::webgpu::{Packet, Passes, Surface};
use super::{
    Cached, Gl, GlStateCache, JsResult, Mat4, Program, State, Uniform, Vec3, matrix, scene::Draw,
    shaders,
};
use crate::{camera::Frustum, glb};
use web_sys::WebGlBuffer;

pub fn visible(s: &State) -> bool {
    s.hero.preview_monster.is_none()
        && s.dungeon().is_none()
        && crate::zone_view::island(s.zone.space)
        && (s.combat.battle.is_none() || !s.combat.tactics.tactical())
}

struct Batch {
    mesh: usize,
    draws: Vec<Draw>,
    roots: Vec<Mat4>,
    positions: Positions,
    stream: Stream,
    buffer: Option<WebGlBuffer>,
    count: i32,
    tree: bool,
}

impl Batch {
    fn visible(&self, s: &State, view: &Frustum, p: Vec3) -> bool {
        let radius = if self.tree { 10. } else { 3.8 };
        s.outside_arena(p, radius)
            && (p.distance_squared(s.camera.target) <= (24. + radius).powi(2)
                || view.sphere(p, radius * 1.6))
    }
}

struct Pass {
    program: Program,
    vp: Uniform,
    time: Uniform,
    material: Cached<i32>,
    lighting: Option<[Uniform; 4]>,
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
            // Linked shadow samplers default to unit 0. Unit 11 is the optional detail array.
            gl.uniform1i(Some(&u("u_shadow")?), 0);
            gl.uniform1i(Some(&u("pbr")?), 11);
            Some(program.uniforms(gl, &["u_light", "camera[0]", "climate", "u_combat_fx"])?)
        };
        Ok(Self {
            vp: u("vp")?,
            time: u("time")?,
            material: u("material")?.into(),
            lighting,
            program,
        })
    }
}

pub struct Plants {
    batches: Vec<Batch>,
    actors: Positions,
    speeds: Vec<f32>,
    passes: Option<[Pass; 2]>,
}

fn instance_buffer(gl: &Gl, count: usize, draws: &[Draw]) -> JsResult<WebGlBuffer> {
    let size = i32::try_from(count * 80).map_err(|_| "plant buffer size")?;
    let buffer = gl.create_buffer().ok_or("plant transforms")?;
    gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&buffer));
    gl.buffer_data_with_i32(Gl::ARRAY_BUFFER, size, Gl::DYNAMIC_DRAW);
    for d in draws {
        gl.bind_vertex_array(d.vao.as_ref());
        // Four columns of the model matrix followed by the nearest actor.
        for (location, offset) in (4..9).zip([0, 16, 32, 48, 64]) {
            gl.enable_vertex_attrib_array(location);
            gl.vertex_attrib_pointer_with_i32(location, 4, Gl::FLOAT, false, 80, offset);
            gl.vertex_attrib_divisor(location, 1);
        }
    }
    gl.bind_vertex_array(None);
    Ok(buffer)
}

impl Plants {
    pub fn upload(gl: Option<&Gl>, bytes: &[u8]) -> JsResult<Self> {
        let scene = glb::load(bytes, glb::Layout::Botanical)?;
        let mut batches = Vec::with_capacity(scene.roots.len());
        for &id in &scene.roots {
            let node = &scene.nodes[id];
            let mesh = node.mesh.ok_or("botanical template")?;
            let draws = Draw::mesh(gl, &scene.meshes[mesh])?;
            let roots: Vec<_> = scene
                .placements
                .iter()
                .map(|&i| &scene.nodes[i])
                .filter(|n| n.mesh == Some(mesh))
                .map(|n| n.transform)
                .collect();
            let mut positions = Positions::new(roots.len());
            for root in &roots {
                positions.push(root.w_axis.truncate());
            }
            let buffer = gl
                .map(|ctx| instance_buffer(ctx, roots.len(), &draws))
                .transpose()?;
            batches.push(Batch {
                mesh,
                draws,
                positions,
                stream: Stream::new(roots.len()),
                roots,
                buffer,
                count: 0,
                tree: node.name.starts_with("Tree_"),
            });
        }
        let passes = if let Some(gl) = gl {
            Some([Pass::new(gl, true)?, Pass::new(gl, false)?])
        } else {
            None
        };
        Ok(Self {
            batches,
            actors: Positions::new(HEROES + PATROLS + 10),
            speeds: Vec::with_capacity(HEROES + PATROLS + 10),
            passes,
        })
    }

    pub fn crowns(&self) -> Vec<Vec3> {
        self.batches
            .iter()
            .filter(|b| b.tree)
            .flat_map(|b| b.positions.iter())
            .collect()
    }
    pub fn pack_gpu(&self, packet: &mut Packet, frame: super::FrameView<'_>) {
        for b in &self.batches {
            for (p, draw) in b.draws.iter().enumerate() {
                let mode = f32::from(u8::try_from(draw.material).unwrap_or_default());
                let surface = Surface::new(mode);
                let start = packet.len();
                for &root in &b.roots {
                    if b.visible(frame.state, frame.view, root.w_axis.truncate()) {
                        packet.instance(root, &surface);
                    }
                }
                packet.draw([7, b.mesh, p], 0, draw.count, start, Passes::ColorAndShadow);
            }
        }
    }

    pub fn prepare(&mut self, gl: &Gl, s: &State, view: &Frustum) {
        self.actors.clear();
        self.speeds.clear();
        if !s.ui.reduced_motion {
            let peers = s.visible_heroes(view).map(|p| (p.pos, p.speed));
            let residents = s.residents().map(|(_, p, _, _)| (p, 0.5));
            let mobs = s
                .combat
                .mobs
                .iter()
                .zip(&s.combat.tactics.patrols)
                .filter(|(m, _)| m.alive)
                .map(|(_, p)| (p.pos, p.trot()));
            for (p, speed) in peers.chain(residents).chain(mobs) {
                self.actors.push(p);
                self.speeds.push(speed);
            }
        }
        for b in &mut self.batches {
            let mut count = 0;
            for (id, p) in b.positions.iter().enumerate() {
                if !b.visible(s, view, p) {
                    continue;
                }
                let mut actor = [500.; 4];
                if !b.tree {
                    let mut best = 16.;
                    for (i, a) in self.actors.iter().enumerate() {
                        let d = p.distance_squared(a);
                        if d < best {
                            best = d;
                            actor = a.extend(self.speeds[i]).to_array();
                        }
                    }
                }
                b.stream.write(count, id, &b.roots, actor);
                count += 1;
            }
            b.count = i32::try_from(count).unwrap_or_default();
            if let Some((offset, bytes)) = b.stream.changed() {
                gl.bind_buffer(Gl::ARRAY_BUFFER, b.buffer.as_ref());
                gl.buffer_sub_data_with_i32_and_u8_array(Gl::ARRAY_BUFFER, offset, bytes);
            }
        }
    }

    pub fn draw(&self, gl: &GlStateCache, time: f32, vp: Mat4, frame: Option<&FrameLight>) {
        let Some([depth, color]) = &self.passes else {
            return;
        };
        let pass = if frame.is_some() { color } else { depth };
        gl.program(&pass.program);
        gl.cull(false);
        matrix(gl, &pass.vp, vp);
        gl.uniform1f(Some(&pass.time), time);
        if let (Some([light, camera, climate, fx]), Some(frame)) = (&pass.lighting, frame) {
            matrix(gl, light, frame.sun);
            gl.uniform4fv_with_f32_array(Some(climate), &frame.climate);
            gl.uniform4fv_with_f32_array(Some(fx), &frame.combat_fx);
            gl.uniform4fv_with_f32_array(Some(camera), frame.camera.as_flattened());
        }
        for b in self.batches.iter().filter(|b| b.count > 0) {
            for d in &b.draws {
                pass.material
                    .set(gl, i32::try_from(d.material).unwrap_or_default());
                gl.vao(d.vao.as_ref());
                gl.draw_elements_instanced_with_i32(
                    Gl::TRIANGLES,
                    d.count,
                    Gl::UNSIGNED_SHORT,
                    0,
                    b.count,
                );
            }
        }
        if frame.is_some() {
            gl.cull(true);
        }
    }
}

// Matrices are immutable. Remember which source occupies each compacted
// slot, then update only changed slots and their nearest-actor attributes.
// The byte representation passes a borrowed WASM slice to bufferSubData.
struct Stream {
    ids: Vec<u32>,
    words: Vec<[u8; 4]>,
    dirty: Option<std::ops::Range<usize>>,
}

impl Stream {
    fn new(count: usize) -> Self {
        Self {
            ids: vec![u32::MAX; count],
            words: vec![[0; 4]; count * 20],
            dirty: None,
        }
    }

    fn write(&mut self, slot: usize, id: usize, roots: &[Mat4], actor: [f32; 4]) {
        // The GL buffer byte count was checked against i32 at upload.
        let key = u32::try_from(id).unwrap_or_default();
        let data = &mut self.words[slot * 20..][..20];
        let moved = self.ids[slot] != key;
        if moved {
            data[..16].copy_from_slice(&roots[id].to_cols_array().map(f32::to_ne_bytes));
            self.ids[slot] = key;
        }
        let actor = actor.map(f32::to_ne_bytes);
        if !moved && data[16..] == actor {
            return;
        }
        data[16..].copy_from_slice(&actor);
        // Visible slots arrive in order. Coalesce into one FFI call, starting
        // after the matrix when only the nearest actor changed.
        let first = slot * 20 + if moved { 0 } else { 16 };
        self.dirty.get_or_insert(first..first).end = (slot + 1) * 20;
    }

    fn changed(&mut self) -> Option<(i32, &[u8])> {
        let span = self.dirty.take()?;
        let offset = i32::try_from(span.start * 4).ok()?;
        Some((offset, self.words[span].as_flattened()))
    }
}

#[test]
fn unchanged_stream_skips_upload_and_preserves_compacted_slots() {
    let roots = [Mat4::IDENTITY, Mat4::from_translation(Vec3::Y)];
    let mut stream = Stream::new(roots.len());
    let current = [500.; 4];
    let actor = [0., 1., 2., 3.];
    let ptr = stream.words.as_ptr();
    for frame in 0..60 {
        for slot in 0..2 {
            stream.write(slot, slot, &roots, current);
        }
        let upload = stream.changed().map(|(start, data)| (start, data.len()));
        assert_eq!(upload, (frame == 0).then_some((0, 160)));
    }
    stream.write(0, 1, &roots, current);
    let Some((0, data)) = stream.changed() else {
        panic!("missing compacted root");
    };
    assert_eq!(data.len(), 80);
    assert_eq!(&data[52..56], &1_f32.to_ne_bytes());
    stream.write(0, 1, &roots, actor);
    assert_eq!(
        stream.changed(),
        Some((64, actor.map(f32::to_ne_bytes).as_flattened()))
    );
    stream.write(0, 1, &roots, actor);
    stream.write(1, 1, &roots, actor);
    assert_eq!(stream.changed().map(|(o, b)| (o, b.len())), Some((144, 16)));
    stream.write(0, 0, &roots, current);
    stream.write(1, 1, &roots, current);
    assert_eq!(stream.changed().map(|(o, b)| (o, b.len())), Some((0, 160)));
    assert_eq!(stream.words.as_ptr(), ptr);
}
