struct LensPixel {
    @location(0) close: vec4<f32>,
    @location(1) distant: vec4<f32>,
}

// Two hexagonal rings with different phases, fixed in output pixel space.
const aperture=array<vec2<f32>,12>(
    vec2<f32>(0.452,0.0),vec2<f32>(0.226,0.391),vec2<f32>(-0.226,0.391),
    vec2<f32>(-0.452,0.0),vec2<f32>(-0.226,-0.391),vec2<f32>(0.226,-0.391),
    vec2<f32>(0.814,0.470),vec2<f32>(0,0.940),vec2<f32>(-0.814,0.470),
    vec2<f32>(-0.814,-0.470),vec2<f32>(0,-0.940),vec2<f32>(0.814,-0.470));

fn coc(uv: vec2<f32>) -> f32 {
    let z=metres(textureLoad(eye_depth,edge_coord(uv,textureDimensions(eye_depth)),0));
    return clamp(camera.lens.z*(z-camera.lens.y)/max(z,0.1),-6.0,8.0);
}

fn bounded(uv: vec2<f32>) -> vec3<f32> {
    let color=textureSampleLevel(scene,linear_clamp,uv,0.0).rgb;
    return color*min(1.0,10.0/max(0.001,luminance(color)));
}

@fragment
fn bokeh_fs(input: Screen) -> LensPixel {
    let uv=input.uv;
    let radius=coc(uv);
    let pixel=camera.output_size.zw;
    var dilation=max(0.0,-radius);
    for (var i=0;i<4;i++) {
        let o=vec2<f32>(f32(i&1),f32(i>>1))*2.0-1.0;
        dilation=max(dilation,-coc(uv+pixel*o*2.0)-1.0);
    }
    let extent=max(radius,dilation);
    if (extent<0.7) { return LensPixel(vec4<f32>(0),vec4<f32>(0)); }
    var near_sum=vec4<f32>(0);
    var far_sum=vec4<f32>(0);
    for (var i=0;i<12;i++) {
        let offset=aperture[i]*extent;
        let q=uv+offset*pixel;
        let sample_radius=coc(q);
        let value=vec4<f32>(bounded(q),1.0);
        let edge=length(offset);
        let coverage=smoothstep(edge-0.8,edge+0.8,abs(sample_radius));
        if (sample_radius<0.0) { near_sum+=coverage*value; }
        if (sample_radius>0.0 && radius>0.0) { far_sum+=coverage*value; }
    }
    let close=near_sum.rgb/max(0.001,near_sum.w);
    let distant=far_sum.rgb/max(0.001,far_sum.w);
    let near_mask=saturate(near_sum.w/5.0)*smoothstep(0.7,2.4,dilation);
    let far_mask=saturate(far_sum.w/4.0)*smoothstep(0.7,2.4,radius);
    return LensPixel(vec4<f32>(close,near_mask),vec4<f32>(distant,far_mask));
}
