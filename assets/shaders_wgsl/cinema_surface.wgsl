struct ScenePixel {
    @location(0) hdr: vec4<f32>,
    @location(1) wet: vec4<f32>,
}

@group(2) @binding(10) var<storage,read> blades: array<vec4<f32>>;

@group(2) @binding(13) var<storage,read> clumps: array<vec2<u32>>;

fn bent(p: vec3<f32>, id: u32, weight: f32) -> vec3<f32> {
    if (weight<=0.0 || id>=arrayLength(&blades) || camera.wind.w==0.0 || clumps[id].y==0u) { return p; }
    let d = p-frame.cam_pos.xyz;
    let force = blades[id].xy*square(saturate(weight))*(1.0-smoothstep(576.0,1024.0,dot(d,d)));
    return p+vec3<f32>(force.x,-dot(force,force)*1.25,force.y);
}

// Keep AO off direct, emissive and transmitted radiance. The B/A pair is
// independent diffuse visibility and a very short direct-light shadow.
fn grounding(pixel: vec2<f32>, p: vec3<f32>, geo: vec3<f32>, baked: f32) -> vec2<f32> {
    let z = view_depth(p);
    if (z>35.0) { return vec2<f32>(baked,1.0); }
    let size = textureDimensions(occlusion);
    let at = pixel*camera.viewport.zw*vec2<f32>(size)-0.5;
    let base = vec2<i32>(floor(at));
    let f = fract(at);
    var total = 0.0;
    var value = vec2<f32>(0.0);
    for (var i=0; i<4; i++) {
        let o = vec2<i32>(i&1,i>>1);
        let q = clamp(base+o,vec2<i32>(0),vec2<i32>(size)-1);
        let d = textureLoad(pyramid,q,0).x;
        if (d==0.0) { continue; }
        let tap = textureLoad(occlusion,q,0);
        let w = mix(1.0-f,f,vec2<f32>(o));
        let k = w.x*w.y*bilateral(z,metres(d),geo,oct_decode(tap.xy));
        total+=k;
        value+=tap.zw*k;
    }
    if (total<=0.00001) { return vec2<f32>(baked,1.0); }
    let ao = value/total;
    return vec2<f32>(min(baked,mix(1.0,ao.x,0.75)),ao.y);
}

fn thin_light(n: vec3<f32>, v: vec3<f32>, thickness: f32, reserve: f32) -> f32 {
    let back = saturate(dot(-n,frame.sun_dir.xyz));
    let wrapped = saturate((dot(-v,frame.sun_dir.xyz)+0.4)/1.4);
    return reserve*(1.0-thickness)*square(back)*(0.35+0.65*wrapped);
}

// Broader forward scattering through a group of needles or overlapping blades.
fn crown_light(n: vec3<f32>, v: vec3<f32>, thickness: f32, reserve: f32) -> f32 {
    let sun = frame.sun_dir.xyz;
    let phase = saturate(dot(-v,sun));
    let edge = saturate(0.47-0.53*dot(n,sun));
    let forward = edge*(0.085+0.62*phase*phase*phase);
    return forward+0.47*thin_light(n,v,thickness,reserve);
}

fn scene_pixel(rgb: vec3<f32>, p: vec3<f32>, n: vec3<f32>, roughness: f32, coverage: f32) -> ScenePixel {
    let a = atmosphere();
    let beyond = max(0.0,distance(frame.cam_pos.xyz,p)-camera.lens.y-1.8);
    let valley = 1.0-smoothstep(-6.0,2.0,p.y);
    var mist = (1.0-exp(-(0.023+0.068*a.haze)*beyond))*(0.75+0.25*valley);
    mist += 0.36*smoothstep(2.0,14.0,-p.y)*(1.0-mist);
    let fogged = mix(rgb,to_linear(mist_tint(a)),select(mist,0.0,on_board(p)));
    let color = clamp(exterior_tint(fogged,p),vec3<f32>(0),vec3<f32>(64));
    let height = select(saturate(0.6-p.y*0.1),1.0,frame.u_time.w>0.0);
    return ScenePixel(vec4<f32>(color,height),vec4<f32>(oct_encode(n),roughness,coverage));
}

struct Material {
    origin: vec4<f32>,
    major: vec4<f32>,
    minor: vec4<f32>,
    params: vec4<f32>, // tiles/m, relief in m, maximum waterline, 1-based id
}

@group(1) @binding(35) var<uniform> family: vec4<u32>;

struct Stone {
    pigment: vec3<f32>,
    slope: vec3<f32>,
    ao: f32,
    rough: f32,
    metal: f32,
    coverage: f32,
}

fn parallax(height: texture_2d<f32>, uv: vec2<f32>, gx: vec2<f32>, gy: vec2<f32>,
            view: vec3<f32>, scale: f32, d2: f32, waterline: f32) -> vec2<f32> {
    let footprint=max(dot(gx,gx),dot(gy,gy));
    if (!CINEMA || d2>=484.0 || scale==0.0 || view.z<=0.16 || footprint>0.0009) { return uv; }
    var path = -view.xy*(scale/max(0.22,view.z));
    path *= min(1.0,0.035/max(length(path),0.00001));
    path *= (1.0-smoothstep(16.0,22.0,sqrt(d2)))*smoothstep(0.16,0.30,view.z);
    if (dot(path,path)<0.25*footprint) { return uv; }
    // The interface is a plane through the relief. Stop at it before tracing
    // submerged mortar. Keep the two final material reads anisotropic.
    let start=textureSampleGrad(height,height_repeat,uv,gx,gy).a;
    if (start<waterline-0.023) { return uv; }
    var previous = 1.0-max(waterline,start);
    for (var i=1; i<=8; i++) {
        let t = f32(i)*0.125;
        let h = textureSampleGrad(height,height_repeat,uv+t*path,gx,gy).a;
        let delta = 1.0-t-max(waterline,h);
        if (delta<=0.0) {
            let at = t+0.125*delta/max(previous-delta,0.00001);
            return uv+path*at;
        }
        previous=delta;
    }
    return uv+path;
}

// Coordinates are never wrapped before differentiation. The two axes point
// to increasing U and to the TOP of an image, respectively.
struct DetailFrame {
    uv: vec2<f32>,
    gx: vec2<f32>,
    gy: vec2<f32>,
    across: vec3<f32>,
    up: vec3<f32>,
}

struct Detail {
    dye: vec3<f32>,
    slope: vec3<f32>,
    ao: f32,
    rough: f32,
    aux: f32,
    height: f32,
}

fn aligned(uv: vec2<f32>, gx: vec2<f32>, gy: vec2<f32>, dx: vec3<f32>, dy: vec3<f32>) -> DetailFrame {
    let dir = sign(gx.x*gy.y-gy.x*gx.y);
    // Differentiate the deformed surface against bind-pose coordinates.
    // The sign handles both mirrored charts and double-sided cutouts.
    let u = unit((dx*gy.y-dy*gx.y)*dir*100000.0);
    let v = unit((dx*gy.x-dy*gx.x)*dir*100000.0);
    return DetailFrame(uv,gx,gy,u,v);
}

fn scaled_frame(at: DetailFrame, rate: f32) -> DetailFrame {
    return DetailFrame(at.uv*rate,at.gx*rate,at.gy*rate,at.across,at.up);
}

fn detail_plane(p: vec3<f32>, dx: vec3<f32>, dy: vec3<f32>, across: vec3<f32>, up: vec3<f32>) -> DetailFrame {
    let axes=transpose(mat2x3<f32>(across,-up));
    return DetailFrame(axes*p,axes*dx,axes*dy,across,up);
}

fn face_axes(n: vec3<f32>) -> mat2x3<f32> {
    let a=abs(n);
    let x=vec3<f32>(1,0,0);
    let z=vec3<f32>(0,0,1);
    if (a.y>max(a.x,a.z)) { return mat2x3<f32>(x,-z); }
    return mat2x3<f32>(select(x,z,a.x>a.z),vec3<f32>(0,1,0));
}

fn sample_detail(m: Material, pigment_tex: texture_2d<f32>, data_tex: texture_2d<f32>,
                 at: DetailFrame, eye: vec3<f32>, geo: vec3<f32>, trace: bool) -> Detail {
    var uv=at.uv;
    if (trace) {
        let v=unit(eye);
        let ray=vec3<f32>(dot(v,at.across),-dot(v,at.up),dot(v,geo));
        let depth=m.params.x*m.params.y;
        if (CINEMA) {
            uv=parallax(data_tex,uv,at.gx,at.gy,ray,depth,dot(eye,eye),0.0);
        } else if (ray.z>0.22 && dot(eye,eye)<100.0) {
            // A single offset keeps nearby joints and furrows legible at 2K.
            let path=ray.xy*depth/max(0.52,ray.z);
            let fade=(1.0-smoothstep(36.0,100.0,dot(eye,eye)))*smoothstep(0.22,0.42,ray.z);
            let h=textureSampleGrad(data_tex,height_repeat,uv,at.gx,at.gy).a;
            uv+=path*(h-1.0)*fade;
        }
    }
    let texel=textureSampleGrad(pigment_tex,linear_repeat,uv,at.gx,at.gy);
    let data=textureSampleGrad(data_tex,linear_repeat,uv,at.gx,at.gy);
    let dye=to_linear(saturate(m.origin.rgb+texel.a*m.major.rgb+texel.b*m.minor.rgb));
    let xy=texel.rg*2.0-1.0;
    let slope=(at.across*xy.x+at.up*xy.y)*inverseSqrt(max(0.15,1.0-dot(xy,xy)));
    return Detail(dye,slope,data.r,data.g,data.b,data.a);
}

fn detail_normal(n: vec3<f32>, slope: vec3<f32>) -> vec3<f32> {
    return unit(n+slope-n*dot(n,slope));
}

// Fixed in the cutout chart so glints travel with a blade as it bends.
fn dew(at: DetailFrame, n: vec3<f32>, v: vec3<f32>, wet: f32) -> f32 {
    if (wet<=0.01) { return 0.0; }
    let radius=146.0*max(length(at.gx),length(at.gy));
    let cell=at.uv*146.0;
    let seed=noise(floor(cell));
    let q=fract(cell)-0.25-0.5*fract(vec2<f32>(seed*13.0,seed*71.0));
    let dot_size=smoothstep(0.0,0.036,0.036-dot(q,q));
    let drop=detail_normal(n,3.8*(at.across*q.x-at.up*q.y));
    let glint=gloss32(saturate(dot(drop,unit(frame.sun_dir.xyz+v))));
    return wet*glint*dot_size*smoothstep(0.5,0.84,seed)*(1.0-smoothstep(0.12,0.46,radius));
}
