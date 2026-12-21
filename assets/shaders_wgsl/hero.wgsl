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
    @builtin(position) clip: vec4<f32>,
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) tangent: vec4<f32>,
    @location(3) uv: vec2<f32>,
    @location(4) @interpolate(flat) id: u32,
    @location(5) pigment: vec3<f32>,
}

// Rigid cast vertices use JOINTS_0.y as a flag. Weighted rigs always use it as an index.
fn pose(id: u32, j: vec4<u32>, w: vec4<f32>) -> mat4x4<f32> {
    let model = model_matrix(id);
    let rig = surfaces[id].rig;
    if (rig.x >= 0.0) {
        let k = u32(rig.x) + min(j,vec4<u32>(23u));
        let skin = bones[k.x]*w.x + bones[k.y]*w.y + bones[k.z]*w.z + bones[k.w]*w.w;
        return model * skin;
    }
    if (j.x != 5u || j.y != 1u || rig.y <= 0.0) { return model; }
    // Local clockwise rotation up to 12 degrees about the authored YZ hinge.
    let a = 0.20943951*saturate(rig.y);
    let s = a*(1.0-a*a/6.0);
    let c = 1.0-a*a*(0.5-a*a/24.0);
    let hinge = rig.zw;
    let offset = hinge-mat2x2<f32>(c,-s,s,c)*hinge;
    let jaw = mat4x4<f32>(vec4<f32>(1,0,0,0),vec4<f32>(0.0,c,-s,0.0),
                          vec4<f32>(0.0,s,c,0.0),vec4<f32>(0.0,offset,1.0));
    return model * jaw;
}

fn hero_pixel(id: u32, m: mat4x4<f32>, pos: vec3<f32>, normal: vec3<f32>,
              tangent: vec4<f32>, uv: vec2<f32>, pigment: vec3<f32>) -> HeroPixel {
    let p = m * vec4<f32>(pos,1.0);
    let n = geometric(basis(m),normal);
    let handed = tangent.w*sign(determinant(basis(m)));
    let t = vec4<f32>(basis(m)*tangent.xyz,handed);
    return HeroPixel(frame.view_proj*p,p.xyz,n,t,uv,id,pigment);
}

@vertex
fn hero_vs(input: HeroVertex, @builtin(instance_index) i: u32) -> HeroPixel {
    let id = instance_ids[i];
    let m = pose(id,input.joints,input.weights);
    return hero_pixel(id,m,input.position,input.normal,input.tangent,input.uv,vec3<f32>(1));
}

@vertex
fn hero_shadow(input: HeroVertex, @builtin(instance_index) i: u32) -> @builtin(position) vec4<f32> {
    let m = pose(instance_ids[i],input.joints,input.weights);
    return frame.light_vp * (m*vec4<f32>(input.position,1.0));
}

@vertex
fn cast_vs(input: CastVertex, @builtin(instance_index) i: u32) -> HeroPixel {
    let id = instance_ids[i];
    let m = pose(id,input.joints,vec4<f32>(1,0,0,0));
    let axis = select(vec3<f32>(0,1,0),vec3<f32>(1,0,0),abs(input.normal.y) > 0.95);
    let t = vec4<f32>(normalize(cross(axis,input.normal)),1.0);
    return hero_pixel(id,m,input.position,input.normal,t,vec2<f32>(0.5),input.pigment.rgb);
}

@vertex
fn cast_shadow(input: CastVertex, @builtin(instance_index) i: u32) -> @builtin(position) vec4<f32> {
    let m = pose(instance_ids[i],input.joints,vec4<f32>(1,0,0,0));
    return frame.light_vp * (m*vec4<f32>(input.position,1.0));
}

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
    let tangent = normalize(input.tangent.xyz - geo*dot(geo,input.tangent.xyz));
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
    return finish_light(lit,input.pos,input.clip.xy,n,light,a);
}
