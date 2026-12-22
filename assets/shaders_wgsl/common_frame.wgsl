// @part abi
// Prepend once to each stage file. Column-major matrices use WebGPU depth [0,1].
struct Lantern {
    position_flicker: vec4<f32>,
}

struct FrameUniforms {
    view_proj: mat4x4<f32>,
    light_vp: mat4x4<f32>,
    cam_pos: vec4<f32>,
    cam_ray_inv_dist: vec4<f32>, // focus to eye, reciprocal distance
    climate: vec4<f32>, // day permille, weather, intensity, lamp switch
    biome: vec4<f32>,
    arena: vec4<f32>,
    arena_rows: array<vec4<f32>, 8>,
    lanterns: array<Lantern, 6>,
    u_time: vec4<f32>, // visual seconds, step seconds, wind seconds, portrait flag
    sun_dir: vec4<f32>,
    combat_fx: vec4<f32>, // dim, architecture opacity, grid style, fighter radius in metres
}

struct Surface {
    color: vec4<f32>,
    finish: vec4<f32>, // roughness, metal, material mode, actor flash or crown clearance
    emission_zone: vec4<f32>, // radiance, optional 1-based solid dye zone
    rig: vec4<f32>, // palette base (-1 rigid), then gait phase, weight and look, or jaw opening
    dyes: array<vec4<f32>, 6>,
}

struct Particle {
    position_age: vec4<f32>, // metres, normalized age
    velocity_life: vec4<f32>, // metres/second, lifetime seconds
    tint_kind: vec4<f32>, // RGB, rain 0 / petal 1 / firefly 2 / spell 3
}

@group(0) @binding(0) var<uniform> frame: FrameUniforms;
@group(0) @binding(1) var<uniform> player: vec4<f32>; // feet, speed

// @part classic_textures
@group(1) @binding(0) var linear_repeat: sampler;
@group(1) @binding(1) var terrain_albedo: texture_2d<f32>;
@group(1) @binding(2) var terrain_normal_ao: texture_2d<f32>;
@group(1) @binding(3) var cloud_mist: texture_2d<f32>;
@group(1) @binding(4) var bed: texture_2d<f32>;
@group(1) @binding(5) var shadow_depth: texture_depth_2d;
@group(1) @binding(6) var shadow_compare: sampler_comparison;
@group(1) @binding(7) var hero_albedo: texture_2d<f32>;
@group(1) @binding(8) var hero_normal: texture_2d<f32>;
@group(1) @binding(9) var hero_dye_mask: texture_2d<f32>;
@group(1) @binding(10) var botanical_atlas: texture_2d<f32>;

fn bent(p: vec3<f32>, id: u32, weight: f32) -> vec3<f32> { return p; }

// @part geometry
@group(2) @binding(0) var<storage, read> transforms: array<vec4<f32>>;
@group(2) @binding(1) var<storage, read> spheres: array<vec4<f32>>;
@group(2) @binding(2) var<storage, read> bones: array<mat4x4<f32>>;
@group(2) @binding(3) var<storage, read> particles: array<Particle>;
@group(2) @binding(4) var<storage, read> instance_ids: array<u32>;
@group(2) @binding(5) var<storage, read> surfaces: array<Surface>;

// Four SoA column planes of equal capacity.
fn model_matrix(id: u32) -> mat4x4<f32> {
    let n = arrayLength(&transforms) / 4u;
    return mat4x4<f32>(transforms[id], transforms[n + id], transforms[2u*n + id], transforms[3u*n + id]);
}

fn basis(m: mat4x4<f32>) -> mat3x3<f32> {
    return mat3x3<f32>(m[0].xyz, m[1].xyz, m[2].xyz);
}

// Cofactors give the inverse transpose up to scale, including reflected props.
fn geometric(m: mat3x3<f32>, n: vec3<f32>) -> vec3<f32> {
    let x = cross(m[1], m[2]);
    let adj = mat3x3<f32>(x, cross(m[2], m[0]), cross(m[0], m[1]));
    return normalize(adj * n) * sign(dot(x, m[0]));
}

fn focus() -> vec3<f32> {
    return frame.cam_pos.xyz - frame.cam_ray_inv_dist.xyz / frame.cam_ray_inv_dist.w;
}

fn square(x: f32) -> f32 { return x*x; }
fn fourth(x: f32) -> f32 { return square(square(x)); }
fn gloss32(x: f32) -> f32 { return square(fourth(fourth(x))); }

// Periodic parabolic approximation with a minimax correction, in radians.
fn wave(a: f32) -> f32 {
    let x = fract(a * 0.159154943 + 0.5) * 2.0 - 1.0;
    let y = 4.0 * x * (1.0 - abs(x));
    return y * (0.775 + 0.225 * abs(y));
}
fn cosine(a: f32) -> f32 { return wave(a + 1.570796); }

// Port of wind.glsl. Bend low foliage away from the hero, sway crowns freely.
fn wind(p: vec3<f32>, height: f32, crown: bool) -> vec3<f32> {
    let t = frame.u_time.z;
    let w = select(smoothstep(0.028,0.39,height),smoothstep(0.55,4.6,height),crown);
    let phase = dot(p.xz,vec2<f32>(0.73,0.41))+1.64*t;
    let gust = 0.65+0.35*wave(0.81*t+dot(p.xz,vec2<f32>(0.31,-0.28)));
    let sway = vec2<f32>(wave(phase)+0.32*wave(2.37*phase),0.62*cosine(0.87*phase));
    let d = p.xz-player.xz;
    let r = length(d);
    let spring = (1.0-smoothstep(0.08,1.4,r))*(1.0-smoothstep(0.83,1.75,abs(p.y-player.y)));
    let bend = select(spring*(0.113+0.034*min(5.0,player.w)),0.0,crown);
    let motion = select(0.061,0.095,crown)*gust*sway + bend*d/max(0.08,r);
    return p + w*vec3<f32>(motion.x,-bend*bend*1.63,motion.y);
}

fn noise(p: vec2<f32>) -> f32 {
    return fract(52.982 * fract(dot(p, vec2<f32>(0.06711, 0.00584))));
}

fn to_linear(c: vec3<f32>) -> vec3<f32> {
    return c * (c * (c * 0.305306011 + 0.682171111) + 0.012522878);
}

// The resolved bed and leaf colors use the reference renderer's gamma 2.2 curve.
fn decode_gamma(c: vec3<f32>) -> vec3<f32> {
    return saturate(c * (c * (c * (0.38144280 - 0.10198585*c) + 0.73636635) - 0.01582330));
}

// @part classic_film
fn film_aces(rgb: vec3<f32>) -> vec3<f32> {
    let x = max(rgb, vec3<f32>(0.0));
    let y = saturate(x * (2.51*x + 0.03) / (x * (2.43*x + 0.59) + 0.14));
    // Fit the display transfer in fourth-root space to preserve shadow detail.
    let q = sqrt(sqrt(y));
    return saturate(q * (q * (q * (0.13035729*q - 0.39724849) + 1.23228633) + 0.03460488));
}

// @part air
struct Atmosphere {
    night: f32,
    amber: f32,
    rain: f32,
    haze: f32,
}

fn atmosphere() -> Atmosphere {
    let t = frame.climate.x;
    let night = 1.0 - smoothstep(0.0,126.0,t) + smoothstep(690.0,837.0,t);
    let amber = smoothstep(0.0,95.0,t)*(1.0-smoothstep(125.0,295.0,t))
              + smoothstep(530.0,693.0,t)*(1.0-smoothstep(723.0,831.0,t));
    let rain = select(0.0, frame.climate.z, frame.climate.y == 3.0);
    return Atmosphere(night, amber, rain, select(0.51*rain, frame.climate.z, frame.climate.y == 2.0));
}

fn ambient(a: Atmosphere) -> vec3<f32> {
    let tint = mix(vec3<f32>(1.0), vec3<f32>(0.92,0.69,0.78), a.amber);
    return mix(tint, vec3<f32>(0.22,0.31,0.57), a.night)*(1.0-0.27*a.rain);
}

fn direct(day: vec3<f32>, a: Atmosphere) -> vec3<f32> {
    let key = mix(day, vec3<f32>(2.46,0.78,0.23), a.amber);
    return mix(key, vec3<f32>(0.21,0.32,0.61), a.night)*(1.0-0.72*a.rain-0.16*a.haze);
}

fn daylight(a: Atmosphere) -> vec3<f32> {
    let keys = mat4x3<f32>(vec3<f32>(1.38,0.93,0.54), vec3<f32>(1.29,1.0,0.72),
                           vec3<f32>(1.45,0.81,0.41), vec3<f32>(0.39,0.36,0.53));
    return direct(keys * frame.biome, a);
}

fn fog_color(day: vec3<f32>, a: Atmosphere) -> vec3<f32> {
    let dawn = mix(day, vec3<f32>(1.0,0.61,0.37), a.amber);
    return mix(mix(dawn, vec3<f32>(0.69,0.80,0.86), a.haze), vec3<f32>(0.145,0.195,0.37), a.night);
}

fn mist_tint(a: Atmosphere) -> vec3<f32> {
    let colors = mat4x3<f32>(vec3<f32>(0.94,0.92,0.78), vec3<f32>(0.68,0.87,1.0),
                             vec3<f32>(1.0,0.81,0.61), vec3<f32>(0.17,0.18,0.33));
    return fog_color(colors * frame.biome, a);
}

fn in_arena_mask(delta: vec2<f32>, layer: u32) -> bool {
    let cell = floor(delta + 6.5);
    if (any(cell < vec2<f32>(0.0)) || any(cell > vec2<f32>(12.0))) { return false; }
    let i = vec2<u32>(cell);
    let row = u32(frame.arena_rows[layer + i.y/4u][i.y%4u]);
    return (row & (1u << i.x)) != 0u;
}

fn on_board(p: vec3<f32>) -> bool {
    return frame.arena.w > 0.0 && in_arena_mask(p.xz - frame.arena.xz, 0u);
}

// Distance to the nearest occupied square of the shaped 13-row mask.
// The first tile centre outside the boundary reaches 0.68 luma.
fn dim_weight(p: vec2<f32>) -> f32 {
    if (max(abs(p.x),abs(p.y)) > 7.5) { return 1.0; }
    if (in_arena_mask(p,0u)) { return 0.0; }
    let cell = floor(p+0.5);
    var d2 = 1.0;
    for (var y=-1; y<=1; y++) {
        for (var x=-1; x<=1; x++) {
            let c = cell+vec2<f32>(f32(x),f32(y));
            if (in_arena_mask(c,0u)) {
                let q = max(abs(p-c)-0.5,vec2<f32>(0.0));
                d2 = min(d2,dot(q,q));
            }
        }
    }
    let d = sqrt(d2);
    return smoothstep(0.0,1.0,d)+2.24*d2*(1.0-d)*(1.0-d);
}

fn exterior_tint(rgb: vec3<f32>, p: vec3<f32>) -> vec3<f32> {
    if (frame.combat_fx.x <= 0.001) { return rgb; }
    let dim = mix(vec3<f32>(1.0),vec3<f32>(0.50,0.50,0.52),frame.combat_fx.x);
    return rgb*mix(vec3<f32>(1.0),dim,dim_weight(p.xz-frame.arena.xz));
}

// A blended window opens the nearest leaf layer of a crown over the hero.
fn crown_alpha(p: vec3<f32>, clearance: f32) -> f32 {
    let ray = frame.cam_ray_inv_dist;
    let rel = p - focus();
    let depth = dot(rel, ray.xyz);
    let r = length(rel - ray.xyz*depth) / max(0.25, 1.0-depth*ray.w);
    return select(1.0, mix(1.0,smoothstep(0.58,5.0,r),clearance), depth > 0.5);
}

fn sight_line_cutaway(p: vec3<f32>, pixel: vec2<f32>, plant: bool) -> bool {
    let ray = frame.cam_ray_inv_dist;
    let rel = p - focus();
    let depth = dot(rel, ray.xyz);
    let r = length(rel - ray.xyz*depth);
    if (plant) { return depth > 0.65 && noise(pixel) > smoothstep(0.61,1.4,r); }
    let projected = r / max(0.25, 1.0-depth*ray.w);
    return depth > 0.86 && p.y > 0.54 && noise(pixel) > smoothstep(0.50,0.85,projected);
}

fn fire_color(z: f32) -> vec3<f32> {
    if (frame.climate.w < 1.5) { return vec3<f32>(1.0,0.42,0.095); }
    let flame = mix(vec3<f32>(255,178,89),vec3<f32>(255,155,61),smoothstep(-11.5,-6.5,z));
    return decode_gamma(mix(flame,vec3<f32>(217,130,54),1.0-smoothstep(-31.5,-26.5,z))/255.0);
}

fn lamp_light(p: vec3<f32>, base: vec3<f32>, n: vec3<f32>, reflection: vec3<f32>) -> vec3<f32> {
    var lit = vec3<f32>(0.0);
    if (frame.climate.w < 0.5) { return lit; }
    for (var i = 0u; i < 6u; i++) {
        let lamp = frame.lanterns[i].position_flicker;
        let path = lamp.xyz - p;
        let r2 = dot(path,path) + 0.045;
        if (r2 > 36.0 || lamp.w == 0.0) { continue; }
        let l = path * inverseSqrt(r2);
        let pool = (1.0 - smoothstep(12.0,36.0,r2)) / (0.85+r2);
        let glint = gloss32(saturate(dot(l,reflection)));
        let energy = (0.038 + base * max(0.0,dot(n,l)) + glint*3.0) * (3.25+frame.biome.w);
        lit += fire_color(lamp.z) * lamp.w * (pool*energy + 0.062/(r2+0.04));
    }
    return lit;
}

// @part classic_shadow
// Keep all implicit derivatives in uniform control flow, even outside the light box.
fn visibility(pos: vec3<f32>, n: vec3<f32>) -> f32 {
    let m = frame.light_vp;
    let texel = 1.0 / f32(textureDimensions(shadow_depth).x);
    let metres = 2.0 * texel / length(transpose(m)[0].xyz);
    let c = saturate(dot(n, frame.sun_dir.xyz));
    let slope = sqrt(1.0-c*c);
    let p = (m * vec4<f32>(pos + n*(metres*slope*0.85),1.0)).xyz;
    let uv = p.xy * vec2<f32>(0.5,-0.5) + 0.5;
    let reference_depth = p.z - metres*(0.32+min(2.4,slope/max(0.26,c)))/49.9;
    let rotation = mat2x2<f32>(1.38,0.52,-0.52,1.38);
    var lit = 0.0;
    for (var i = 0; i < 9; i++) {
        let cell = vec2<f32>(f32(i%3-1), f32(i/3-1));
        let offset = rotation * cell * texel;
        let weight = (2.0-abs(cell.x))*(2.0-abs(cell.y));
        lit += weight * textureSampleCompare(shadow_depth, shadow_compare, uv+offset, reference_depth);
    }
    let edge = 0.5 * max(abs(p.x),abs(p.y));
    return select(mix(lit/16.0,1.0,smoothstep(0.44,0.5,edge)), 1.0, p.z < 0.0 || p.z >= 1.0);
}

// @part gloss
fn hemisphere(n: vec3<f32>, a: Atmosphere) -> vec3<f32> {
    let sky = mix(vec3<f32>(0.31,0.185,0.115), vec3<f32>(0.29,0.46,0.71), n.y*0.5+0.5);
    return mix(sky, vec3<f32>(0.13,0.16,0.32), frame.biome.w)*ambient(a);
}

fn highlights(base: vec3<f32>, n: vec3<f32>, v: vec3<f32>, rough: f32, metal: f32,
              key: vec3<f32>, light: f32, rim: f32) -> vec3<f32> {
    let sun = frame.sun_dir.xyz;
    let ndl = saturate(dot(n,sun));
    let nh = saturate(dot(n,normalize(v+sun)));
    let a2 = fourth(max(rough,0.21));
    let d = nh*nh*(a2-1.0)+1.0;
    let f0 = mix(vec3<f32>(0.036),base,metal);
    let back = smoothstep(-0.4,0.74,dot(-v,sun));
    return light*ndl*f0*min(6.0,a2/(3.14159*d*d)) + key*light*rim*(0.06+0.27*back)*(0.35+0.65*ndl);
}

// @part classic_finish
fn finish_light(lit: vec3<f32>, p: vec3<f32>, pixel: vec2<f32>, n: vec3<f32>,
                light: f32, a: Atmosphere) -> vec4<f32> {
    let film = film_aces(lit*0.9) + (noise(pixel)-0.5)*0.018;
    let rgb = mix(film, vec3<f32>(0.85,0.95,1.0), 0.045*max(0.0,n.y)*(1.0-light));
    let beyond = max(0.0,distance(frame.cam_pos.xyz,p)-1.0/frame.cam_ray_inv_dist.w-1.8);
    let valley = 1.0 - smoothstep(-6.0,2.0,p.y);
    var mist = (1.0-exp(-(0.023+0.068*a.haze)*beyond))*(0.75+0.25*valley);
    mist += 0.36*smoothstep(2.0,14.0,-p.y)*(1.0-mist);
    let fogged = mix(rgb,mist_tint(a),select(mist,0.0,on_board(p)));
    let height = select(saturate(0.6-p.y*0.1),1.0,frame.u_time.w > 0.0);
    return vec4<f32>(exterior_tint(fogged,p),height);
}

// @part shore
// Signed metres inside the West Brook shoreline.
fn bank(p: vec2<f32>) -> f32 {
    if (p.y > 26.0) { return -24.0; }
    let pond = 7.24-length((p+vec2<f32>(63.0,4.0))*vec2<f32>(0.86,1.0));
    let race = select(-100.0,1.94-length(vec2<f32>(p.x+56.16,max(0.0,p.y-5.23))),p.y > -3.0);
    let mid = 4.0+0.85*wave(0.41*(p.x+51.0))+0.44*wave(0.87*(p.x+51.0));
    let brook = 2.43+1.26*smoothstep(70.0,75.0,-p.x)-length(vec2<f32>(max(0.0,p.x+35.0),p.y+mid));
    let channel = vec2<f32>(p.x+35.0-0.92*wave(0.44*p.y),max(0.0,-p.y-3.6));
    return max(max(pond,race),max(brook,2.14+1.32*smoothstep(12.0,19.0,p.y)-length(channel)));
}

fn drop_rings(pos: vec2<f32>, pixel: f32, rain: f32) -> f32 {
    let p = pos * 1.6;
    let seed = noise(floor(p));
    let age = fract(frame.u_time.x*(1.2+seed) + 101.0*seed);
    let q = fract(p)-0.5+0.15*vec2<f32>(wave(seed*42.0),wave(seed*18.0));
    let rim = 1.0-smoothstep(0.002,0.016+pixel,abs(length(q)-age*0.34));
    return rain*rim*(1.0-age)*(1.0-smoothstep(0.015,0.074,pixel));
}
