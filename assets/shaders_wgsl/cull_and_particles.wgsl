// WebGPU drawIndexedIndirect consumes exactly five words, with a signed base vertex.
struct DrawIndexedIndirectArgs {
    index_count: u32,
    instance_count: atomic<u32>,
    first_index: u32,
    base_vertex: i32,
    first_instance: u32,
}

@group(2) @binding(6) var<storage, read_write> particle_state: array<Particle>;
@group(2) @binding(7) var<storage, read_write> visible_ids: array<u32>;
@group(2) @binding(8) var<storage, read_write> args: DrawIndexedIndirectArgs;

// One range per mesh/material batch. Bind exactly N candidate IDs and >= N output
// words. Clear args byte 4 before dispatch, never from a competing workgroup.
var<workgroup> planes: array<vec4<f32>, 6>;

@compute @workgroup_size(64)
fn cull(@builtin(global_invocation_id) gid: vec3<u32>, @builtin(local_invocation_index) lane: u32) {
    if (lane < 6u) {
        let r = transpose(frame.view_proj);
        let side = select(-1.0,1.0,(lane & 1u) == 0u);
        // Near is z >= 0. Far is w-z >= 0. The remaining planes are w +/- x,y.
        let plane = select(r[3]+side*r[lane/2u],r[2],lane == 4u);
        planes[lane] = plane * inverseSqrt(max(1e-20,dot(plane.xyz,plane.xyz)));
    }
    workgroupBarrier();
    if (gid.x >= arrayLength(&instance_ids) || gid.x >= arrayLength(&visible_ids)) { return; }
    let id = instance_ids[gid.x];
    if (id >= arrayLength(&spheres)) { return; }
    let sphere = spheres[id];
    let center = vec4<f32>(sphere.xyz,1.0);
    for (var i = 0u; i < 6u; i++) {
        if (dot(planes[i],center) < -sphere.w) { return; }
    }
    let slot = atomicAdd(&args.instance_count,1u);
    visible_ids[slot] = id;
}

// Ambient slots wrap around the focus without rotating with the camera.
// Spell slots are world-space one-shots. The host recycles them on visual events.
fn air_motion(kind: f32, phase: f32) -> vec3<f32> {
    if (kind == 0.0) { return vec3<f32>(2.76,-14.362,-1.34); }
    if (kind == 1.0) {
        return vec3<f32>(1.6+0.72*wave(phase),-1.118,0.32+0.61*wave(phase+1.570796));
    }
    return vec3<f32>(0.128+0.72*wave(phase),0.71*wave(phase*1.3),0.026+0.61*wave(phase+1.570796));
}

@compute @workgroup_size(64)
fn step_particles(@builtin(global_invocation_id) gid: vec3<u32>) {
    if (gid.x >= arrayLength(&particle_state)) { return; }
    var state = particle_state[gid.x];
    let dt = clamp(frame.u_time.y,0.0,0.05);
    let kind = state.tint_kind.w;
    let life = state.velocity_life.w;
    if (dt <= 0.0 || life <= 0.0 || (kind == 3.0 && state.position_age.w >= 1.0)) { return; }
    var age = state.position_age.w + dt/life;
    var v = state.velocity_life.xyz;
    var p = state.position_age.xyz;
    if (kind == 3.0) {
        let gravity = vec3<f32>(0.0,-9.81,0.0);
        p += dt*(v+gravity*(0.5*dt));
        v += gravity*dt;
        age = min(1.0,age);
    } else {
        let seed = noise(vec2<f32>(f32(gid.x),37.0));
        let phase = f32(gid.x)*2.39+frame.u_time.x*(0.8+seed);
        v = air_motion(kind,phase);
        let origin = focus();
        let delta = p.xz+v.xz*dt-origin.xz;
        let xz = origin.xz + (fract(delta/24.0+0.5)-0.5)*24.0;
        age = fract(age);
        let altitude = select(6.8-age*8.6,0.5+seed+0.71*wave(phase),kind == 2.0);
        p = vec3<f32>(xz.x,origin.y+altitude,xz.y);
    }
    state.position_age = vec4<f32>(p,age);
    state.velocity_life = vec4<f32>(v,life);
    particle_state[gid.x] = state;
}
