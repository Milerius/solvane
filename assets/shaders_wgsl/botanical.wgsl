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
    let n = normalize(input.normal);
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
        base *= decode_gamma(texel.rgb);
        diffuse = saturate((dot(n,sun)+0.35)/1.35);
        let back = saturate(dot(-sun,v));
        transmission = back*back*back*0.42;
    } else if (input.mode <= 2.0) {
        let moss = smoothstep(0.03,0.24,texel.g-texel.r+0.14*n.y);
        base *= mix(vec3<f32>(1.0),vec3<f32>(0.67,1.09,0.61),moss);
        let bark = texel.rgb*mix(texel.rgb,sqrt(texel.rgb),0.54)*2.2;
        base *= select(vec3<f32>(0.61+0.77*texel.g),bark,input.mode == 0.0);
        if (input.mode == 2.0 && bank(p.xz) > -0.55) { base *= 0.61+0.39*smoothstep(4.61,4.96,p.y); }
    }
    var lit = base*(ambient(a)*vec3<f32>(0.29,0.38,0.49)*(0.86+0.26*n.y)+warm*light*diffuse);
    lit += ambient(a)*transmission*(0.31+0.69*light)*vec3<f32>(1.0,0.61,0.24)*sqrt(base);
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
