const disk = array<vec2<f32>,12>(
    vec2<f32>(-0.548,-0.144),vec2<f32>(0.339,0.492),vec2<f32>(-0.160,0.955),
    vec2<f32>(0.339,-0.859),vec2<f32>(-0.757,0.565),vec2<f32>(0.879,0.016),
    vec2<f32>(-0.473,-0.776),vec2<f32>(0.032,-0.236),vec2<f32>(0.609,0.721),
    vec2<f32>(-0.214,0.328),vec2<f32>(-0.968,-0.224),vec2<f32>(0.710,-0.467));

fn compare_shadow(uv: vec2<f32>, layer: u32, z: f32) -> f32 {
    return textureSampleCompareLevel(shadow_depth,shadow_compare,uv,i32(layer),z);
}

fn sun_filter(uv: vec2<f32>, layer: u32, z: f32) -> f32 {
    let step = camera.texel.w;
    var lit = 0.0;
    if (!CINEMA) {
        for (var i=0; i<9; i++) {
            let p = vec2<f32>(f32(i%3-1),f32(i/3-1));
            let w = (2.0-abs(p.x))*(2.0-abs(p.y));
            lit += w*compare_shadow(uv+p*step,layer,z);
        }
        return lit/16.0;
    }
    let dim = vec2<f32>(textureDimensions(shadow_depth));
    var blockers = 0.0;
    var sum = 0.0;
    // Forward orthographic depth is affine in light metres in each layer.
    for (var i=0; i<8; i++) {
        let q = vec2<i32>(uv*dim+disk[i]*5.0);
        let sample_z = textureLoad(shadow_depth,q,i32(layer),0);
        if (sample_z<z) { blockers+=1.0; sum+=sample_z; }
    }
    if (blockers==0.0) { return compare_shadow(uv,layer,z); }
    let separation = (z-sum/blockers)*camera.light_span[layer];
    let radius = clamp(separation*camera.light_span.w/camera.texel[layer],1.0,8.0);
    let taps = select(12,8,layer==2u);
    for (var i=0; i<taps; i++) {
        lit += compare_shadow(uv+disk[i]*(radius*step),layer,z);
    }
    return lit/f32(taps);
}

fn cascade_light(p: vec3<f32>, n: vec3<f32>, layer: u32) -> f32 {
    let k = saturate(dot(n,frame.sun_dir.xyz));
    let slope = sqrt(1.0-k*k);
    let texel = camera.texel[layer];
    let offset = n*texel*(0.75+1.25*slope);
    let light = (camera.cascades[layer]*vec4<f32>(p+offset,1.0)).xyz;
    let uv = light.xy*vec2<f32>(0.5,-0.5)+0.5;
    if (any(abs(uv-0.5)>vec2<f32>(0.5-camera.texel.w*8.0)) || light.z<=0.0 || light.z>=1.0) {
        return 1.0;
    }
    let bias = (0.32+min(2.4,slope/max(0.26,k)))*texel/camera.light_span[layer];
    return sun_filter(uv,layer,light.z-bias);
}

fn visibility(pos: vec3<f32>, n: vec3<f32>) -> f32 {
    let z = view_depth(pos);
    let last = u32(camera.splits.w)-1u;
    if (z>=camera.splits[last]) { return 1.0; }
    let layer = u32(z>camera.splits.x)+u32(z>camera.splits.y);
    let end = camera.splits[layer];
    let lit = cascade_light(pos,n,layer);
    if (z<=end*0.9) { return lit; }
    let t = smoothstep(end*0.9,end,z);
    if (layer==last) { return mix(lit,1.0,t); }
    return mix(lit,cascade_light(pos,n,layer+1u),t);
}

fn shaft_shadow(p: vec3<f32>, z: f32) -> f32 {
    let i = u32(z>camera.splits.x)+u32(z>camera.splits.y);
    if (f32(i)>=camera.splits.w) { return 1.0; }
    let l = camera.cascades[i]*vec4<f32>(p,1.0);
    if (any(abs(l.xy)>=vec2<f32>(1.0)) || l.z<=0.0 || l.z>=1.0) { return 1.0; }
    return compare_shadow(l.xy*vec2<f32>(0.5,-0.5)+0.5,i,l.z-0.0001);
}
