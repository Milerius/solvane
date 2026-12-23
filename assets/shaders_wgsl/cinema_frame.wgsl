// Group zero extends the view. FrameUniforms and Surface remain byte-identical.
struct CinemaView {
    cascades: array<mat4x4<f32>,3>,
    inverse_vp: mat4x4<f32>,
    previous_vp: mat4x4<f32>,
    previous_inverse_vp: mat4x4<f32>,
    splits: vec4<f32>,
    texel: vec4<f32>,
    light_span: vec4<f32>,
    viewport: vec4<f32>,
    output_size: vec4<f32>,
    solar: vec4<f32>,
    lens: vec4<f32>, // exposure, focus in metres, CoC gain, load shedding
    wind: vec4<f32>, // XZ gust, sea under the island, secondary motion
    film: vec4<f32>,
    pool: vec4<f32>,
    projection: vec4<f32>, // reverse depth = x + y / positive metres, focal pixels, cut
    right: vec4<f32>,
    up: vec4<f32>,
    toward: vec4<f32>,
    frustum: vec4<f32>,
    clock: vec4<f32>,
}

override CINEMA: bool = true;

@group(0) @binding(2) var<uniform> camera: CinemaView;
@group(1) @binding(0) var linear_repeat: sampler;
@group(1) @binding(3) var cloud_mist: texture_2d<f32>;
@group(1) @binding(4) var bed: texture_2d<f32>;
@group(1) @binding(5) var shadow_depth: texture_depth_2d_array;
@group(1) @binding(6) var shadow_compare: sampler_comparison;
@group(1) @binding(7) var hero_albedo: texture_2d<f32>;
@group(1) @binding(8) var hero_normal: texture_2d<f32>;
@group(1) @binding(9) var hero_dye_mask: texture_2d<f32>;
@group(1) @binding(10) var botanical_atlas: texture_2d<f32>;
@group(1) @binding(18) var terrain_albedo: texture_2d<f32>;
@group(1) @binding(19) var terrain_normal_ao: texture_2d<f32>;
@group(1) @binding(20) var occlusion: texture_2d<f32>;
@group(1) @binding(21) var pyramid: texture_2d<f32>;
@group(1) @binding(22) var eye_depth: texture_depth_2d;
@group(1) @binding(23) var scene: texture_2d<f32>;
@group(1) @binding(24) var surface_data: texture_2d<f32>;
@group(1) @binding(25) var secondary: texture_2d<f32>;
@group(1) @binding(26) var tertiary: texture_2d<f32>;
@group(1) @binding(27) var transmittance: texture_2d<f32>;
@group(1) @binding(28) var multiple: texture_2d<f32>;
@group(1) @binding(29) var sky_view: texture_2d<f32>;
@group(1) @binding(30) var linear_clamp: sampler;
@group(1) @binding(31) var far_field: texture_2d<f32>;
@group(1) @binding(33) var height_repeat: sampler;

fn unit(v: vec3<f32>) -> vec3<f32> {
    return v*inverseSqrt(max(1e-16,dot(v,v)));
}

fn metres(z: f32) -> f32 {
    return camera.projection.y / max(0.00001,z-camera.projection.x);
}

fn view_depth(p: vec3<f32>) -> f32 {
    return dot(frame.cam_pos.xyz-p,camera.toward.xyz);
}

fn eye_ray(uv: vec2<f32>) -> vec3<f32> {
    let xy = (uv*vec2<f32>(2,-2)+vec2<f32>(-1,1)-camera.frustum.zw)*camera.frustum.xy;
    return camera.right.xyz*xy.x+camera.up.xyz*xy.y-camera.toward.xyz;
}

fn world_at(uv: vec2<f32>, z: f32) -> vec3<f32> {
    let p = camera.inverse_vp*vec4<f32>(uv*vec2<f32>(2,-2)+vec2<f32>(-1,1),z,1.0);
    return p.xyz/max(p.w,1e-6);
}

fn project(p: vec3<f32>) -> vec3<f32> {
    let clip = frame.view_proj*vec4<f32>(p,1.0);
    return vec3<f32>(clip.xy*vec2<f32>(0.5,-0.5)/max(clip.w,0.0001)+0.5,clip.w);
}

fn fold(v: vec2<f32>) -> vec2<f32> {
    let s = select(vec2<f32>(-1.0),vec2<f32>(1.0),v>=vec2<f32>(0.0));
    return (1.0-abs(v.yx))*s;
}

fn oct_encode(n: vec3<f32>) -> vec2<f32> {
    let v = vec3<f32>(dot(camera.right.xyz,n),dot(camera.up.xyz,n),dot(camera.toward.xyz,n));
    let p = v.xy/max(1e-6,dot(abs(v),vec3<f32>(1)));
    return select(p,fold(p),v.z<0.0)*0.5+0.5;
}

fn oct_decode(p: vec2<f32>) -> vec3<f32> {
    let uv = p*2.0-1.0;
    let z = 1.0-abs(uv.x)-abs(uv.y);
    let xy = select(uv,fold(uv),z<0.0);
    return unit(xy.x*camera.right.xyz+xy.y*camera.up.xyz+z*camera.toward.xyz);
}

fn bilateral(z: f32, other: f32, n: vec3<f32>, other_n: vec3<f32>) -> f32 {
    let weight = saturate(1.0-abs(other-z)/max(0.06,0.015*z));
    return weight*weight*fourth(saturate(dot(n,other_n)));
}

fn edge_coord(uv: vec2<f32>, size: vec2<u32>) -> vec2<i32> {
    return clamp(vec2<i32>(uv*vec2<f32>(size)),vec2<i32>(0),vec2<i32>(size)-1);
}

fn luminance(rgb: vec3<f32>) -> f32 {
    return dot(rgb,vec3<f32>(0.2126,0.7152,0.0722));
}

struct Screen {
    @invariant @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
}

@vertex
fn screen_vs(@builtin(vertex_index) id: u32) -> Screen {
    let uv = vec2<f32>(f32((id<<1u)&2u),f32(id&2u));
    return Screen(vec4<f32>(uv*vec2<f32>(2,-2)+vec2<f32>(-1,1),0.0,1.0),uv);
}
