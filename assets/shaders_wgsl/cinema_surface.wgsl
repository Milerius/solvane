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
