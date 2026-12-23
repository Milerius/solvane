// @part plants
struct PlantVertex {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) pigment: vec4<f32>,
    @location(3) uv: vec2<f32>,
}

struct PlantPixel {
    @invariant @builtin(position) clip: vec4<f32>,
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) pigment: vec3<f32>,
    @location(3) uv: vec2<f32>,
    @location(4) @interpolate(flat) mode: f32,
}

struct PlantDepth {
    @invariant @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) @interpolate(flat) mode: f32,
}

fn deform(p: vec3<f32>, weight: f32) -> vec3<f32> {
    if (weight <= 0.0) { return p; }
    let time = frame.u_time.z;
    let phase = dot(p.xz,vec2<f32>(0.73,0.41))+time*1.64;
    let gust = 0.65+0.35*wave(0.81*time+dot(p.xz,vec2<f32>(0.31,-0.28)));
    let sway = vec2<f32>(wave(phase)+0.28*wave(2.37*phase),0.62*wave(0.87*phase+1.570796));
    let delta = p.xz-player.xz;
    let r = length(delta);
    let spring = (1.0-smoothstep(0.08,1.4,r))*(0.12+0.034*min(5.0,player.w));
    let bend = spring*(1.0-smoothstep(0.83,1.75,abs(p.y-player.y)));
    let shift = sway*gust*0.104+bend*delta/max(0.08,r);
    return p + weight*vec3<f32>(shift.x,-bend*bend*1.63,shift.y);
}

// A continuous field in metres. No UV seam or camera-relative seeds.
fn rock_seed(a: vec2<f32>) -> f32 {
    let v = fract(a.xyx*vec3<f32>(0.1031,0.11369,0.13787));
    let b = v + dot(v,v.yzx+19.19);
    return fract((b.x+b.y)*b.z);
}

fn wash(q: vec2<f32>) -> f32 {
    let p = floor(q);
    let s = smoothstep(vec2<f32>(0),vec2<f32>(1),fract(q));
    let a = mix(rock_seed(p),rock_seed(p+vec2<f32>(1,0)),s.x);
    let b = mix(rock_seed(p+vec2<f32>(0,1)),rock_seed(p+1.0),s.x);
    return mix(a,b,s.y);
}

// Two oblique charts break up the masses with paired, pointed leaf strokes.
// Seed from the undeformed position so the pigment follows the wind.
fn stroke(q: vec2<f32>, pixel: f32) -> f32 {
    let seed = rock_seed(floor(q));
    let delta = fract(q)-0.39-0.22*fract(vec2<f32>(5.73,13.07)*seed);
    let angle = seed*3.141593;
    let axis = vec2<f32>(cosine(angle),wave(angle));
    let u = dot(delta,axis);
    let v = dot(delta,vec2<f32>(-axis.y,axis.x))+0.27*u*u;
    let edge = 7.24*u*u+5.23*abs(v);
    let aa = clamp(1.59*pixel,0.046,0.64);
    let shape = 1.0-smoothstep(0.94-aa,0.94+aa,edge);
    let vein = 1.0-smoothstep(0.0,0.032+pixel,abs(v));
    return shape*(0.81*fract(17.39*seed)-0.53+0.42*smoothstep(-aa,aa,6.0*v)+0.13*vein);
}

fn brushwork(p: vec3<f32>, pixel: f32) -> f32 {
    let q = vec2<f32>(p.x+0.76*p.z,p.z-0.72*p.x)+vec2<f32>(0.42,1.12)*p.y;
    let r = vec2<f32>(p.z-0.28*p.x,p.x+0.33*p.z)+vec2<f32>(-0.82,0.56)*p.y;
    let large = stroke(q*3.81,pixel*4.8)*(1.0-smoothstep(0.031,0.103,pixel));
    let small = stroke(r*6.97,pixel*7.6)*(1.0-smoothstep(0.014,0.064,pixel));
    return large+0.79*small;
}

// A foliage chart carries its own hue and a baked light-access gradient.
// Keep the broad ellipsoid normals through cutouts and the final leaf detail.
fn leaf_paint(n: vec3<f32>, ink: vec3<f32>, texel: vec3<f32>,
              uv: vec2<f32>, pixel: f32) -> vec3<f32> {
    let source = decode_gamma(texel);
    let p = vec3<f32>(uv.x*12.7,uv.y*7.9,0.0)+0.91*n;
    let q = p.xz+vec2<f32>(0.53,1.12)*p.y;
    let close = 1.0-smoothstep(0.021,0.11,pixel);
    let texture = 0.63*wash(q*2.7)+0.37*mix(0.5,wash(q*9.4),close);
    if (uv.y>0.5 || uv.x>0.75) {
        return source*ink*vec3<f32>(0.88,0.93,0.97)*(0.86+0.31*texture);
    }
    let flecks = brushwork(p,pixel);
    let light = 0.45*n.y+0.29*dot(n,frame.sun_dir.xyz);
    let access = smoothstep(0.05,0.92,ink.g);
    let open_sky = smoothstep(-0.42,1.53,light+0.52*access+0.61*(texture-0.5)+0.33*flecks);
    let petal = uv.x<0.25;
    let cool = select(vec3<f32>(0.014,0.113,0.095),vec3<f32>(0.335,0.082,0.151),petal);
    let gold = select(vec3<f32>(0.375,0.507,0.112),vec3<f32>(1.0,0.601,0.544),petal);
    let canopy = mix(cool,gold,open_sky*open_sky)*(0.68+0.62*texture);
    let tint = vec3<f32>(0.49,0.42,0.54)+0.61*ink;
    let veins = mix(0.58,1.22,saturate(0.79*source.g+0.38*texture));
    return mix(canopy,source,0.23)*tint*veins*clamp(0.93+0.74*flecks,0.44,1.56);
}

fn oak_grain(ink: vec3<f32>, detail: vec3<f32>, uv: vec2<f32>, pixel: f32) -> vec3<f32> {
    let fine = 1.0-smoothstep(0.006,0.029,pixel);
    let phase = 157.07963*uv.x+2.7*wave(4.7*uv.y+18.84956*uv.x)+2.4*detail.g;
    let grain = 1.0+fine*(0.137*wave(phase)+0.059*wave(phase*3.0+detail.r));
    let s = sqrt(detail);
    let base = ink*detail*s*(0.10344809+0.99473414*sqrt(s)-0.09818223*s)*2.2;
    let quarter = smoothstep(0.13,0.32,ink.r-ink.b);
    return mix(base,ink*vec3<f32>(0.53,0.245,0.088),0.17+0.43*quarter)*grain;
}

struct Quarry {
    body: vec3<f32>,
    tilt: vec3<f32>,
    cavity: f32,
}

fn cut_stone(p: vec3<f32>, n: vec3<f32>, ink: vec3<f32>, uv: vec2<f32>, pixel: f32) -> Quarry {
    // Use all three planes for mottled lichen. Lay the bedding along the
    // quarry cut in local metres so the clefts turn with each instance.
    let top = wash(2.6*p.xz);
    let local = 0.41*top+0.32*wash(p.xy*3.1)+0.27*wash(p.zy*3.7);
    let grain = 0.47*wash(p.xy*12.7)+0.53*wash(p.zy*11.1+p.x*4.73);
    let fine = 1.0-smoothstep(0.012,0.052,pixel);
    let dust = 0.5*wash(p.xz*36.7+p.y*17.1)+0.5*wash(p.xy*41.7-p.z*29.31);
    let granule = fine*(dust-0.5);
    let dip = -uv.y+0.097*local+0.029*grain+0.016*granule;
    let ledge = wave(30.3*dip+1.53*wave(9.7*dip));
    let split = wave(77.0*dip+grain*3.4)*fine;
    let seam = smoothstep(0.69,1.0,ledge+0.28*split)*(0.4+0.6*top);
    let joint = uv.x+0.41*dip+0.12*grain+0.073*granule;
    let lip = wash(vec2<f32>(joint*4.63,2.1*dip+local))-0.46;
    let crack = 1.0-smoothstep(0.0,0.037+pixel*2.1,abs(lip));
    let crevice = crack*smoothstep(0.26,0.64,top)*fine;
    let ao = (1.0-0.31*seam-0.37*crevice)*(0.65+0.35*smoothstep(-0.02,0.21,dip));
    let surface = ink*vec3<f32>(1.11,1.053,0.963)*(0.67+0.29*local+0.27*grain+0.46*granule);
    let growth = smoothstep(0.14,0.77,n.y)*smoothstep(0.34,0.74,local+0.3*grain+0.16*granule);
    let moss = mix(vec3<f32>(0.034,0.092,0.056),vec3<f32>(0.161,0.263,0.069),grain+0.32*granule);
    let blade = mix(surface,moss,growth*0.93);
    let relief = vec3<f32>(0.18*(grain-0.5)-0.22*crevice,0.11*ledge+0.09*split,0.21*granule);
    return Quarry(blade*ao,relief,ao);
}

fn leaf_light(n: vec3<f32>, v: vec3<f32>) -> f32 {
    let back = saturate(dot(-frame.sun_dir.xyz,v));
    let thin = saturate(0.47-0.53*dot(n,frame.sun_dir.xyz));
    return thin*(0.085+0.62*back*back*back);
}

// @part plant_vertices
@vertex
fn botanical_vs(input: PlantVertex, @builtin(instance_index) i: u32) -> PlantPixel {
    let id = instance_ids[i];
    let model = model_matrix(id);
    let p = deform((model*vec4<f32>(input.position,1.0)).xyz,input.pigment.a);
    let n = geometric(basis(model),input.normal);
    return PlantPixel(frame.view_proj*vec4<f32>(p,1.0),p,n,input.pigment.rgb,input.uv,surfaces[id].finish.z);
}

@vertex
fn botanical_shadow(input: PlantVertex, @builtin(instance_index) i: u32) -> PlantDepth {
    let id = instance_ids[i];
    let world = model_matrix(id)*vec4<f32>(input.position,1.0);
    let p = deform(world.xyz,input.pigment.a);
    return PlantDepth(frame.light_vp*vec4<f32>(p,1.0),input.uv,surfaces[id].finish.z);
}

// @part leaf_cutoff
fn cut_leaf(mode: f32, alpha: f32) -> bool {
    return mode == 1.0 && alpha < 0.45;
}

@fragment
fn botanical_depth(input: PlantDepth) {
    let texel = textureSample(botanical_atlas,linear_repeat,input.uv);
    if (cut_leaf(input.mode,texel.a)) { discard; }
}

// @part plant_classic
@fragment
fn botanical_fs(input: PlantPixel) -> @location(0) vec4<f32> {
    let p = input.pos;
    var n = normalize(input.normal);
    let pixel = length(fwidth(p));
    let v = normalize(frame.cam_pos.xyz-p);
    let light = visibility(p,n);
    let texel = textureSample(botanical_atlas,linear_repeat,input.uv);
    if (cut_leaf(input.mode,texel.a) || sight_line_cutaway(p,input.clip.xy,true)) { discard; }
    let a = atmosphere();
    let sun = frame.sun_dir.xyz;
    let warm = direct(vec3<f32>(1.42,1.01,0.57),a);
    var base = input.pigment;
    var diffuse = max(0.0,dot(n,sun));
    var transmission = 0.0;
    if (input.mode == 1.0) {
        base = leaf_paint(n,base,texel.rgb,input.uv,pixel);
        diffuse = saturate((dot(n,sun)+0.46)/1.46);
        transmission = leaf_light(n,v);
    } else if (input.mode == 0.0) {
        base = oak_grain(base,texel.rgb,input.uv,pixel);
    } else if (input.mode == 2.0) {
        let stone = cut_stone(p,n,base,input.uv,pixel);
        base = stone.body;
        n = normalize(n+stone.tilt-n*dot(n,stone.tilt));
        diffuse = saturate(dot(n,sun));
        if (bank(p.xz)>-0.55) { base *= 0.61+0.39*smoothstep(4.61,4.96,p.y); }
    } else if (input.mode == 3.0) {
        base *= 0.96+0.28*(wash(p.xz*26.0+p.y*17.0)-0.5)*(1.0-smoothstep(0.011,0.05,pixel));
    }
    var lit = base*(ambient(a)*vec3<f32>(0.29,0.38,0.49)*(0.86+0.26*n.y)+warm*light*diffuse);
    lit += warm*transmission*(0.31+0.69*light)*vec3<f32>(1.0,0.82,0.42)*sqrt(base);
    if (input.mode == 3.0) {
        let h = saturate(dot(n,normalize(sun+v)));
        lit += warm*light*gloss32(h)*fourth(fourth(h));
    }
    if (input.mode == 4.0) { lit += (0.12+frame.climate.w)*vec3<f32>(1.86,0.56,0.056); }
    let beyond = max(0.0,distance(frame.cam_pos.xyz,p)-1.0/frame.cam_ray_inv_dist.w-1.8);
    let haze = 1.0-exp(-(0.023+0.068*a.haze)*beyond);
    let rgb = mix(film_aces(lit),fog_color(vec3<f32>(0.82,0.9,0.88),a),haze);
    return vec4<f32>(exterior_tint(rgb,p),saturate(0.6-p.y*0.1));
}
