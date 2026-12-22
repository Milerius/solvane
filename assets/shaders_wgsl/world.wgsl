// @part world_geometry
struct WorldVertex {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) pigment: vec4<f32>,
}

struct WorldPixel {
    @invariant @builtin(position) clip: vec4<f32>,
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) pigment: vec3<f32>,
    @location(3) @interpolate(flat) id: u32,
}

// Mode 10 is foliage. Low leaves share the hero's ground, crowns their own root.
fn placed(id: u32, position: vec3<f32>) -> vec3<f32> {
    let model = model_matrix(id);
    let p = (model * vec4<f32>(position,1.0)).xyz;
    if (surfaces[id].finish.z != 10.0) { return p; }
    let crown = p.y-player.y > 1.45;
    return wind(p,p.y-select(player.y,model[3].y-1.6,crown),crown);
}

@vertex
fn world_vs(input: WorldVertex, @builtin(instance_index) i: u32) -> WorldPixel {
    let id = instance_ids[i];
    let p = placed(id,input.position);
    let n = geometric(basis(model_matrix(id)),input.normal);
    return WorldPixel(frame.view_proj*vec4<f32>(p,1.0), p, n, input.pigment.rgb, id);
}

@vertex
fn world_shadow(@location(0) pos: vec3<f32>, @builtin(instance_index) i: u32) -> @builtin(position) vec4<f32> {
    return frame.light_vp * vec4<f32>(placed(instance_ids[i],pos),1.0);
}

fn canopy(pos: vec2<f32>) -> f32 {
    let t = frame.u_time.z*0.25;
    let p = pos + vec2<f32>(0.52,-0.31)*t;
    let breeze = vec2<f32>(wave(1.37*p.y+t),wave(1.81*p.x-0.74*t));
    let seed = mat2x2<f32>(1.7,-0.93,1.1,1.56)*p+breeze;
    let crown = vec2<f32>(wave(seed.x),wave(seed.y));
    let gaps = p*vec2<f32>(5.43,4.87)+1.9*breeze+crown+1.570796;
    return smoothstep(-0.55,0.51,crown.x*crown.y+0.54*wave(gaps.x)*wave(gaps.y));
}

struct Relief {
    color: vec3<f32>,
    slope: vec3<f32>,
}

// Derive gradients before atlas wrapping. Tangent +Y points up the PNG.
fn plane(p: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, u: vec3<f32>, v: vec3<f32>,
         origin: vec2<f32>, rate: f32, base: vec3<f32>, strength: f32) -> Relief {
    let uv = origin+0.01+0.48*fract(p*rate);
    let gx = dx*(0.48*rate);
    let gy = dy*(0.48*rate);
    let dye = textureSampleGrad(terrain_albedo,linear_repeat,uv,gx,gy);
    let detail = textureSampleGrad(terrain_normal_ao,linear_repeat,uv,gx,gy);
    let amount = dye.a*detail.a;
    let rgb = mix(base,to_linear(dye.rgb),strength*amount)*mix(1.0,detail.b,0.74*amount);
    let tilt = detail.rg*2.0-1.0;
    return Relief(rgb, (u*tilt.x + v*tilt.y)*(0.68*amount));
}

fn triplanar(p: vec3<f32>, n: vec3<f32>, dx: vec3<f32>, dy: vec3<f32>,
             base: vec3<f32>, wood: bool) -> Relief {
    let meadow = !wood && base.g > max(base.r,base.b)+0.018;
    let tile = select(vec2<f32>(0.5,0.0),vec2<f32>(0.0),meadow);
    let origin = select(tile,vec2<f32>(0.5),wood);
    let rate = select(select(0.34,0.46,meadow),0.32,wood);
    let strength = select(select(0.28*smoothstep(0.04,0.31,base.r),0.52,meadow),0.42,wood);
    let x = vec3<f32>(1,0,0);
    let y = vec3<f32>(0,1,0);
    let z = vec3<f32>(0,0,1);
    let cliff = vec2<f32>(0.0,0.5);
    let flip = vec2<f32>(1.0,-1.0);
    let w = n*n*n*n;
    let weights = w / (w.x+w.y+w.z);
    var result = Relief(vec3<f32>(0),vec3<f32>(0));
    if (weights.x > 0.0001) {
        let r = plane(p.zy*flip,dx.zy*flip,dy.zy*flip,z,y,cliff,0.21,base,0.46);
        result.color += r.color*weights.x;
        result.slope += r.slope*weights.x;
    }
    if (weights.y > 0.0001) {
        let r = plane(p.xz,dx.xz,dy.xz,x,-z,origin,rate,base,strength);
        result.color += r.color*weights.y;
        result.slope += r.slope*weights.y;
    }
    if (weights.z > 0.0001) {
        let r = plane(p.xy*flip,dx.xy*flip,dy.xy*flip,x,y,cliff,0.21,base,0.46);
        result.color += r.color*weights.z;
        result.slope += r.slope*weights.z;
    }
    return result;
}

// Opacity of scenery that covers the board. One everywhere else. Props on the
// tiles leave with the surroundings, foreground scenery takes the player's choice.
// The resonant pillars (modes 18 and 19) are never cut.
fn arena_cover(p: vec3<f32>, mode: f32) -> f32 {
    let a = frame.arena;
    if (a.w == 0.0 || p.y <= a.y-0.63) { return 1.0; }
    let delta = p.xz-a.xz;
    if (in_arena_mask(delta,4u)) { return 0.0; }
    let view = frame.cam_pos.xyz-p;
    let projected = delta + view.xz*(a.y-p.y)/max(0.1,view.y);
    let parapet = mode == 17.0 && p.y > a.y+0.55 && (max(abs(delta.x),abs(delta.y)) > 6.4 || p.y > a.y+2.25);
    if (!((mode < 17.0 && p.y > a.y+0.04) || parapet) || !in_arena_mask(projected,0u)) { return 1.0; }
    return select(frame.combat_fx.y,1.0-frame.combat_fx.x,mode < 17.0 && in_arena_mask(delta,0u));
}

fn arena_cut(p: vec3<f32>, mode: f32, pixel: vec2<f32>) -> bool {
    return noise(pixel) >= arena_cover(p,mode);
}

// Dark glass, so a ghost stays readable against the lit board.
fn arena_glass(p: vec3<f32>, mode: f32) -> f32 {
    return mix(0.30,1.0,arena_cover(p,mode));
}

fn wetness(p: vec3<f32>, up: f32) -> f32 {
    if (p.x < -28.0 && p.z < 26.0 && abs(p.y-4.61) < 0.54) {
        return (1.0-smoothstep(0.07,0.53,abs(p.y-4.61)))*(1.0-smoothstep(0.16,1.1,abs(bank(p.xz))));
    }
    return (1.0-smoothstep(0.035,0.24,abs(p.y+0.36)))*(1.0-smoothstep(0.69,0.98,up));
}

fn emission(p: vec3<f32>, mode: f32, glow: vec3<f32>) -> vec3<f32> {
    let t = frame.u_time.x;
    let glass = all(abs(glow-vec3<f32>(1.0,0.44,0.07)) < vec3<f32>(0.002));
    if (mode == 3.0 || (glass && mode == 0.0 && (p.x < 0.0 || p.z > 20.0))) {
        return glow*(0.09+frame.climate.w*(2.06+0.08*wave(t*3.2+p.x)));
    }
    if (mode == 2.0) { return glow*(1.45+0.35*wave(t*1.8+p.y*0.66)); }
    if (mode == 6.0) { return glow*(2.0+0.28*wave(t*6.5+p.y*5.0)); }
    return glow;
}

// Shared by the classic colour pass and Cinema's opaque depth prepass.
fn scenery_cutaway(p: vec3<f32>, pixel: vec2<f32>, mode: f32) -> bool {
    if (mode != 15.0) { return sight_line_cutaway(p,pixel,false); }
    let ray = frame.cam_ray_inv_dist;
    let subject = focus();
    let rel = p-subject;
    let depth = dot(rel,ray.xyz);
    // Keep 11 cm above the rising floor for nosings, up to the landing.
    let front = dot(rel.xz,ray.xz);
    let tread = min(3.36+0.11,subject.y-0.44+max(0.0,-0.48*rel.z));
    // Keep low furniture (desks, chairs, tables) solid; only ghost tall occluders.
    if (front <= 0.04 || p.y <= max(tread,subject.y+0.22)) { return false; }
    // Softly ghost tall foreground walls/columns without erasing furniture.
    let wall = 0.68*smoothstep(0.10,0.54,front)*smoothstep(1.75,2.35,rel.y);
    let r = length(rel-ray.xyz*depth)/max(0.25,1.0-depth*ray.w);
    let keep = max(0.35,min(1.0-wall,smoothstep(0.75,1.45,r)));
    return noise(pixel) >= keep;
}

// @part world_classic
@fragment
fn world_fs(input: WorldPixel, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    let p = input.pos;
    let dx = dpdx(p);
    let dy = dpdy(p);
    let geo = normalize(select(-input.normal,input.normal,front));
    let light = visibility(p,geo);
    let finish = surfaces[input.id].finish;
    let mode = finish.z;
    let clearance = finish.w;
    if ((clearance <= 0.0 && scenery_cutaway(p,input.clip.xy,mode)) || arena_cut(p,mode,input.clip.xy)) { discard; }
    let glow = surfaces[input.id].emission_zone.xyz;
    let exterior = (mode == 0.0 || mode == 8.0 || mode == 9.0 || mode == 10.0)
                && frame.biome.w < 0.5 && all(glow == vec3<f32>(0.0));
    let v = normalize(frame.cam_pos.xyz-p);
    let a = atmosphere();
    var key = daylight(a);
    var n = geo;
    var base = input.pigment*surfaces[input.id].color.rgb;
    var foliage = 0.0;
    var wet = 0.0;
    if (exterior && !on_board(p)) {
        let grass = smoothstep(0.018,0.13,base.g-max(base.r,base.b));
        foliage = max(grass,frame.biome.z*smoothstep(0.07,0.31,0.52*base.r-base.b));
        let dapple = mix(vec3<f32>(0.77,0.83,0.92),vec3<f32>(1.09,1.06,1.01),canopy(p.xz));
        key *= mix(vec3<f32>(1.0),dapple,smoothstep(0.55,0.78,n.y));
        if (mode == 8.0 || mode == 9.0) {
            let r = triplanar(p,n,dx,dy,base,mode == 9.0);
            base = r.color;
            n = normalize(n+r.slope-n*dot(n,r.slope));
            let uv = p.xz*0.052 + vec2<f32>(0.006,-0.003)*frame.u_time.z;
            key *= 1.0-0.14*textureSampleGrad(cloud_mist,linear_repeat,uv,dx.xz*0.052,dy.xz*0.052).a;
        }
        if (mode != 9.0) {
            wet = wetness(p,n.y);
            let tint = select(vec3<f32>(0.54,0.61,0.58),vec3<f32>(0.47,0.54,0.49),p.y > 4.0);
            base *= mix(vec3<f32>(1.0),tint,wet);
        }
    }
    let glaze = select(0.0,a.rain*smoothstep(0.57,0.96,n.y)*(1.0-0.88*foliage),exterior);
    base *= 1.0-0.31*glaze;
    let rough = mix(finish.x,0.22,max(wet,glaze));
    let ndl = saturate(dot(n,frame.sun_dir.xyz));
    let rim = fourth(1.0-saturate(dot(n,v)));
    let cavity = select(0.0,(1.0-light)*(1.0-0.66*max(n.y,0.0)),exterior);
    let sky = hemisphere(n,a)*mix(vec3<f32>(1.0),vec3<f32>(0.56,0.72,0.92),cavity);
    var lit = base*(sky+light*ndl*key)*(1.0-finish.y*0.42);
    lit += highlights(base,n,v,rough,finish.y,key,light,rim);
    let reflected = reflect(-v,n);
    if (glaze > 0.0) {
        let h = saturate(dot(reflected,frame.sun_dir.xyz));
        let h16 = fourth(fourth(h));
        let drops = drop_rings(p.xz,max(length(dx),length(dy)),a.rain);
        lit += glaze*(ambient(a)*vec3<f32>(0.35,0.52,0.79)*(0.045+0.39*rim)
            + key*light*(h16*h16*h16*fourth(h)*h*h) + vec3<f32>(0.21,0.31,0.4)*drops);
    }
    lit += ambient(a)*vec3<f32>(1.0,0.86,0.57)*rim*(0.03+0.16*light)*(1.2-rough);
    lit += foliage*rim*light*vec3<f32>(0.22,0.13,0.025)*(0.5+0.5*ndl);
    lit += lamp_light(p,base,n,reflected*(1.0-rough*0.62)) + emission(p,mode,glow);
    if (mode == 18.0) { lit += vec3<f32>(0.18,1.18,0.92)*(1.12+0.35*wave(4.0*frame.u_time.x)+rim); }
    let color = finish_light(lit*arena_glass(p,mode),p,input.clip.xy,n,light,a);
    // Opaque alpha encodes height for the bed. A faded crown needs its coverage.
    return vec4<f32>(color.rgb,select(color.a,crown_alpha(p,clearance),clearance > 0.0));
}
