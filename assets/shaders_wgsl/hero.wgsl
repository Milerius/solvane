// @part actor_pose
struct HeroVertex {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) tangent: vec4<f32>,
    @location(3) uv: vec2<f32>,
    @location(4) joints: vec4<u32>,
    @location(5) weights: vec4<f32>,
}

struct CastVertex {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) pigment: vec4<f32>,
    @location(4) joints: vec4<u32>,
}

struct HeroPixel {
    @invariant @builtin(position) clip: vec4<f32>,
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) tangent: vec4<f32>,
    @location(3) uv: vec2<f32>,
    @location(4) @interpolate(flat) id: u32,
    @location(5) pigment: vec3<f32>,
}

struct Local {
    position: vec3<f32>,
    normal: vec3<f32>,
}

struct Posed {
    model: mat4x4<f32>,
    world: vec3<f32>,
    normal: vec3<f32>,
}

fn swivel(a: f32) -> mat2x2<f32> {
    let c = cosine(a);
    let s = wave(a);
    return mat2x2<f32>(c,-s,s,c);
}

fn hinge(v: Local, pivot: vec2<f32>, a: f32) -> Local {
    let turn = swivel(a);
    return Local(vec3<f32>(v.position.x,pivot+turn*(v.position.yz-pivot)),
                 vec3<f32>(v.normal.x,turn*v.normal.yz));
}

// One planted half-cycle travels 55 cm. Ease the returning foot over the ground.
fn footpath(phase: f32, x: f32) -> vec2<f32> {
    let cycle = fract(phase/6.2831853+select(0.0,0.5,x <= 0.0));
    let swing = max(0.0,2.0*cycle-1.0);
    let lift = wave(3.14159265*swing);
    return vec2<f32>(0.275+1.1*(smoothstep(0.0,1.0,swing)-cycle),0.105*lift*lift);
}

fn sway(phase: f32, walk: f32, t: f32) -> vec2<f32> {
    let idle = vec2<f32>(0.019*wave(1.37*t),0.015*wave(2.23*t));
    let x = wave(phase);
    return mix(idle,vec2<f32>(0.036*x,0.042*x*x),walk);
}

// Hinge the flagged jaw, then nod the head joint about its neck and breathe.
fn speak(v: Local, j: vec4<u32>, mode: f32, opening: f32) -> Local {
    let t = frame.u_time.z;
    let breath = 0.012*wave(2.2*t);
    var out = v;
    if (j.x == 5u) {
        var jaw = vec2<f32>(1.29164,-0.08104);
        if (mode == 19.0) { jaw = vec2<f32>(1.312,-0.045); }
        if (mode == 20.0) { jaw = vec2<f32>(1.23276,-0.08536); }
        if (mode == 21.0) { jaw = vec2<f32>(1.38892,-0.07912); }
        if (j.y == 1u) { out = hinge(out,jaw,0.20943951*opening); }
        out = hinge(out,jaw-vec2<f32>(0.13,-0.07),0.048*opening*wave(6.7*t)+breath);
    }
    out.position.y += breath*smoothstep(0.3,1.1,out.position.y);
    return out;
}

// Elder Bellkeeper walks on JOINTS_0.x part labels. gait is phase, weight, look.
fn elder(v: Local, joint: u32, gait: vec3<f32>) -> Local {
    let t = frame.u_time.z;
    let phase = gait.x;
    let walk = gait.y;
    var p = v.position;
    var n = v.normal;
    if (joint >= 16u && joint <= 20u) {
        let foot = footpath(phase,p.x)*walk*(1.0-smoothstep(0.21,0.45,p.y));
        return Local(p+vec3<f32>(0.0,foot.y,-foot.x),n);
    }
    let beat = walk*cosine(phase);
    var body = smoothstep(0.22,1.04,p.y);
    var arm = 0.0;
    if (joint == 1u || joint == 21u) {
        let hem = walk*(1.0-smoothstep(0.20,0.80,p.y));
        let side = 2.0*smoothstep(-0.16,0.16,p.x)-1.0;
        p += hem*vec3<f32>(0.034*wave(phase-0.36),0.045*max(0.0,-side*wave(phase)),
                           -0.135*side*cosine(phase-0.22));
    } else if (joint == 14u) {
        // The entire lantern and the right hand pivot together at the grip.
        let swing = 0.072*walk*wave(phase-0.25)+0.024*(1.0-walk)*wave(1.64*t);
        let lantern = hinge(v,vec2<f32>(1.07,-0.267),swing);
        p = lantern.position;
        n = lantern.normal;
        body = 1.0;
        arm = 0.082;
    } else if (joint >= 8u && joint <= 13u) {
        body = 1.0;
        arm = select(-0.145,0.082,joint >= 12u);
        if (joint == 8u || joint == 12u) { arm *= 1.0-smoothstep(0.94,1.20,p.y); }
    }
    if (joint == 13u || joint == 14u) { p.y += 0.019+0.018*walk; }
    var turn = body*(0.30*gait.z-0.119*beat+0.041*(1.0-walk)*wave(0.93*t));
    if (joint == 5u) { turn += 0.70*gait.z+0.075*beat; }
    let twist = swivel(turn);
    p.z += arm*beat;
    let xz = twist*p.xz;
    let facing = twist*n.xz;
    let bob = body*sway(phase,walk,t);
    return Local(vec3<f32>(xz.x+bob.x,p.y+bob.y,xz.y),vec3<f32>(facing.x,n.y,facing.y));
}

// Breath, ears, tail, legs, grazing neck and head turn of the three animal
// meshes. The same numbers in the same order as beast() in hero.vert.
fn beast(v: Local, id: f32, gait: vec4<f32>) -> Local {
    let walk = max(0.0,gait.y);
    let feed = max(0.0,-gait.y);
    let t = gait.z;
    var p = v.position;
    var n = v.normal;
    let breath = wave(2.1*t);
    let munch = feed*(0.86+0.14*wave(9.0*t));
    if (id == 0.0) {
        let chest = smoothstep(0.34,0.66,p.y)*(1.0-smoothstep(0.22,0.55,abs(p.z)));
        let leg = (1.0-smoothstep(0.18,0.52,p.y))*smoothstep(0.03,0.11,abs(p.x));
        let tail = smoothstep(0.36,0.72,-p.z);
        let ear = smoothstep(0.93,1.08,p.y)*smoothstep(0.1,0.24,p.z);
        let head = smoothstep(0.2,0.46,p.z+1.2*max(0.0,p.y-0.8))*smoothstep(0.34,0.56,p.y);
        p.x *= 1.0+chest*0.045*breath;
        p.y += chest*0.013*breath;
        let stride = gait.x+select(3.14159265,0.0,p.x*p.z > 0.0);
        p.z += leg*walk*0.15*cosine(stride);
        p.y += leg*walk*0.085*max(0.0,-wave(stride));
        p.x += tail*(0.075*wave(2.6*t)+0.09*walk*wave(gait.x)+0.06*feed*wave(6.0*t));
        p.y += tail*(0.03*wave(1.7*t)+0.07*walk);
        p.x += ear*0.03*wave(3.3*t)*smoothstep(0.55,0.95,wave(0.71*t));
        let bowed = hinge(Local(p,n),vec2<f32>(0.7,0.2),head*(0.05*breath-1.12*munch));
        let turn = swivel(head*0.8*gait.w);
        let xz = turn*bowed.position.xz;
        let facing = turn*bowed.normal.xz;
        return Local(vec3<f32>(xz.x,bowed.position.y,xz.y),vec3<f32>(facing.x,bowed.normal.y,facing.y));
    }
    // The sentinel and the wisp hover. Shards, tendrils and horns trail.
    let shard = smoothstep(0.36,0.5,abs(p.x));
    let hem = 1.0-smoothstep(0.3,0.72,p.y);
    let horn = smoothstep(1.16,1.5,p.y);
    let head = smoothstep(0.98,1.24,p.y);
    let side = select(1.0,-1.0,p.x < 0.0);
    let swell = 1.0+0.028*breath*(1.0-shard);
    p = vec3<f32>(p.x*swell,p.y,p.z*swell);
    p.y += shard*(0.045*wave(1.6*t+1.7*side)+0.05*walk*wave(gait.x+1.57*side));
    p.z += shard*0.09*walk*side*cosine(gait.x);
    p.x += hem*select(0.022,0.055,id == 2.0)*wave(2.3*t+5.0*p.y);
    p.z -= hem*0.17*walk;
    p.x += horn*0.024*wave(1.4*t);
    p.z += head*0.07*munch;
    p.y -= head*0.05*munch;
    let turn = swivel(head*0.85*gait.w);
    let xz = turn*p.xz;
    let facing = turn*n.xz;
    return Local(vec3<f32>(xz.x,p.y,xz.y),vec3<f32>(facing.x,n.y,facing.y));
}

fn plant(mode: f32) -> bool { return mode >= 8.0 && mode <= 15.0; }

fn place(model: mat4x4<f32>, v: Local) -> Posed {
    return Posed(model,(model*vec4<f32>(v.position,1.0)).xyz,v.normal);
}

// The textured guides have no part labels. Derive limbs from the bind pose.
// id 0 carries a pole, 1 a hanging lantern and 2 the Archivist's book.
fn guide(base: mat4x4<f32>, v: Local, id: f32, gait: vec3<f32>) -> Posed {
    let t = frame.u_time.z+base[3].x;
    let phase = gait.x;
    let walk = gait.y;
    let beat = walk*cosine(phase);
    var p = v.position;
    let side = 2.0*smoothstep(-0.080,0.080,p.x)-1.0;
    let shoulder = smoothstep(0.16,0.31,abs(p.x));
    var arm = shoulder*smoothstep(0.40,0.73,p.y)*(1.0-smoothstep(0.88,1.20,p.y));
    var chest = smoothstep(0.27,1.08,p.y);
    var head = smoothstep(1.04,1.32,p.y);
    var leg = (1.0-smoothstep(0.09,0.70,p.y))*abs(side);
    // The pole and hanging lantern follow their grips, never the leg.
    let pole = id == 0.0 && p.x < -0.29 && p.z > 0.14;
    if (pole || (id == 1.0 && p.x < -0.23 && p.z > 0.03 && p.y < 0.85)) {
        arm = 1.0;
        chest = 1.0;
        head = 0.0;
        leg = 0.0;
        if (pole) { p.y += 0.017; }
    }
    // Both hands support the Archivist's book as the shoulders turn.
    if (id == 2.0) { arm *= 1.0-smoothstep(0.10,0.19,p.z); }
    let turn = chest*(0.34*gait.z+0.125*beat+0.047*(1.0-walk)*wave(0.86*t));
    let twist = swivel(turn+head*(0.66*gait.z-0.08*beat));
    var model = base;
    model[0] = base[0]*twist[0].x+base[2]*twist[0].y;
    model[2] = base[0]*twist[1].x+base[2]*twist[1].y;
    let foot = footpath(phase,p.x)*leg*walk;
    let bob = chest*sway(phase,walk,t);
    p += vec3<f32>(bob.x,foot.y+arm*0.022*walk*abs(wave(phase))+bob.y,
                   foot.x/length(base[2].xyz)-0.135*arm*side*beat+chest*0.034*walk);
    return place(model,Local(p,v.normal));
}

// Shared by color and shadow. Weighted rigs use JOINTS_0 as palette indices,
// cast parts as labels. Textured rigid modes come from hero/rigids.rs: 4 to 6
// are walking guides, 8 to 15 the mainland plants in GLB order, -1 to -3 the
// animals. The first three plants are trees. The boulder (13) and the lily (14) never bend.
fn pose(id: u32, position: vec3<f32>, normal: vec3<f32>, j: vec4<u32>, w: vec4<f32>) -> Posed {
    let model = model_matrix(id);
    let rig = surfaces[id].rig;
    let mode = surfaces[id].finish.z;
    let v = Local(position,normal);
    if (rig.x >= 0.0) {
        let k = u32(rig.x) + min(j,vec4<u32>(31u));
        let skin = bones[k.x]*w.x + bones[k.y]*w.y + bones[k.z]*w.z + bones[k.w]*w.w;
        return place(model*skin,v);
    }
    if (mode < 0.0) {
        return place(model,beast(v,-1.0-mode,vec4<f32>(rig.yz,frame.u_time.z+model[3].x,rig.w)));
    }
    if (mode >= 4.0 && mode <= 6.0) { return guide(model,v,mode-4.0,rig.yzw); }
    if (mode == 16.0) { return place(model,elder(v,j.x,rig.yzw)); }
    if (mode >= 19.0) { return place(model,speak(v,j,mode,rig.y)); }
    var out = place(model,v);
    if (plant(mode) && mode != 13.0 && mode != 14.0) {
        out.world = wind(out.world,out.world.y-model[3].y,mode <= 10.0);
        if (mode==12.0 || mode==15.0) {
            out.world = bent(out.world,id,position.y*select(0.924,1.923,mode==12.0));
        }
    }
    return out;
}

fn hero_pixel(id: u32, v: Posed, tangent: vec4<f32>, uv: vec2<f32>, pigment: vec3<f32>) -> HeroPixel {
    let m = basis(v.model);
    let t = vec4<f32>(m*tangent.xyz,tangent.w*sign(determinant(m)));
    return HeroPixel(frame.view_proj*vec4<f32>(v.world,1.0),v.world,geometric(m,v.normal),t,uv,id,pigment);
}

// @part classic_actor_vertices
@vertex
fn hero_vs(input: HeroVertex, @builtin(instance_index) i: u32) -> HeroPixel {
    let id = instance_ids[i];
    let v = pose(id,input.position,input.normal,input.joints,input.weights);
    return hero_pixel(id,v,input.tangent,input.uv,vec3<f32>(1));
}

@vertex
fn hero_shadow(input: HeroVertex, @builtin(instance_index) i: u32) -> @invariant @builtin(position) vec4<f32> {
    let v = pose(instance_ids[i],input.position,input.normal,input.joints,input.weights);
    return frame.light_vp * vec4<f32>(v.world,1.0);
}

@vertex
fn cast_vs(input: CastVertex, @builtin(instance_index) i: u32) -> HeroPixel {
    let id = instance_ids[i];
    let v = pose(id,input.position,input.normal,input.joints,vec4<f32>(1,0,0,0));
    let axis = select(vec3<f32>(0,1,0),vec3<f32>(1,0,0),abs(v.normal.y) > 0.95);
    let t = vec4<f32>(normalize(cross(axis,v.normal)),1.0);
    return hero_pixel(id,v,t,vec2<f32>(0.5),input.pigment.rgb);
}

@vertex
fn cast_shadow(input: CastVertex, @builtin(instance_index) i: u32) -> @invariant @builtin(position) vec4<f32> {
    let v = pose(instance_ids[i],input.position,input.normal,input.joints,vec4<f32>(1,0,0,0));
    return frame.light_vp * vec4<f32>(v.world,1.0);
}

// @part actor_finish
fn dye(id: u32, mask: vec4<f32>) -> vec3<f32> {
    let zone = u32(surfaces[id].emission_zone.w);
    if (zone > 0u && zone <= 6u) { return surfaces[id].dyes[zone-1u].rgb; }
    var tint = vec3<f32>(1.0);
    for (var i = 0u; i < 4u; i++) {
        tint += mask[i]*(surfaces[id].dyes[i].rgb-1.0);
    }
    return tint;
}

fn cel_light(sky: vec3<f32>, key: vec3<f32>, x: f32) -> vec3<f32> {
    let width = max(fwidth(x),0.02);
    let band = smoothstep(0.36-width,0.36+width,x);
    let plum = mix(sky*0.92,vec3<f32>(0.29,0.26,0.41),0.19);
    return mix(plum,sky*0.49+key,band*0.54+0.46*smoothstep(0.06,0.91,x));
}

// @part actor_classic
@fragment
fn hero_fs(input: HeroPixel, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    let id = input.id;
    let finish = surfaces[id].finish;
    let glow = surfaces[id].emission_zone.xyz;
    let mask = textureSample(hero_dye_mask,linear_repeat,input.uv);
    let albedo = textureSample(hero_albedo,linear_repeat,input.uv).rgb;
    let relief = textureSample(hero_normal,linear_repeat,input.uv).rgb;
    let base = albedo*input.pigment*dye(id,mask)*surfaces[id].color.rgb;
    let geo = normalize(input.normal);
    let t_raw = input.tangent.xyz - geo*dot(geo,input.tangent.xyz);
    let t_len = dot(t_raw,t_raw);
    let t_fallback = normalize(cross(select(vec3<f32>(0,1,0),vec3<f32>(1,0,0),abs(geo.y) > 0.95),geo));
    let tangent = select(t_fallback,t_raw*inverseSqrt(t_len),t_len > 1e-8);
    let bitangent = cross(geo,tangent)*input.tangent.w;
    let mapped = mat3x3<f32>(tangent,bitangent,geo)*vec3<f32>(relief.xy*2.0-1.0,relief.z);
    let n = normalize(select(-mapped,mapped,front));
    let v = normalize(frame.cam_pos.xyz-input.pos);
    let a = atmosphere();
    let key = daylight(a);
    let light = visibility(input.pos,select(-geo,geo,front));
    let ndl = saturate(dot(n,frame.sun_dir.xyz));
    let facing = saturate(dot(n,v));
    let rim = fourth(1.0-facing);
    var lit = base*cel_light(hemisphere(n,a),key,ndl*light)*(1.0-finish.y*0.42);
    lit += highlights(base,n,v,finish.x,finish.y,key,light,rim);
    lit += vec3<f32>(1.0,0.62,0.16)*rim*light*(0.05+0.28*ndl);
    let satin = abs(dot(tangent,normalize(v+frame.sun_dir.xyz)));
    lit += 0.22*mask.g*light*(1.0-smoothstep(0.10,0.20,satin))*key;
    lit += lamp_light(input.pos,base,n,reflect(-v,n)*(1.0-finish.x*0.62));
    lit += base*vec3<f32>(0.15,0.095,0.055)*(0.4+0.6*facing)*(1.0-finish.y*0.65);

    // Ink follows the smooth silhouette even where a normal map breaks up highlights.
    let g = abs(dot(geo,v));
    let w = max(fwidth(g),0.002);
    let ink = (1.0-smoothstep(0.14-w,0.22+w,g))*select(1.0,0.7,finish.y > 0.3);
    lit = mix(lit,vec3<f32>(0.015,0.014,0.045),select(0.72*ink,0.0,any(glow > vec3<f32>(0))));
    lit += glow*(base+0.35)+finish.w*vec3<f32>(3.2,1.3,0.52);
    if (plant(finish.z) && sight_line_cutaway(input.pos,input.clip.xy,false)) { discard; }
    return finish_light(lit,input.pos,input.clip.xy,n,light,a);
}
