@group(1) @binding(32) var agx_table: texture_3d<f32>;

fn sample_color(uv: vec2<f32>) -> vec3<f32> {
    return textureSampleLevel(scene,linear_clamp,uv,0.0).rgb;
}

// Detect directional contrast in a bounded luma space. Constrain sharpened
// radiance to the neighborhood so ink contours do not acquire bright halos.
fn fxaa(uv: vec2<f32>) -> vec3<f32> {
    let px=camera.viewport.zw;
    let m=sample_color(uv);
    let x=vec2<f32>(px.x,0);
    let y=vec2<f32>(0,px.y);
    let n=sample_color(uv-y);
    let s=sample_color(uv+y);
    let w=sample_color(uv-x);
    let e=sample_color(uv+x);
    let top=max(max(n,s),max(w,e));
    let bottom=min(min(n,s),min(w,e));
    let peak=max(0.0,luminance(top));
    let contrast=peak-luminance(bottom);
    let gain=0.075+0.48*(1.0-camera.viewport.x/camera.output_size.x);
    let detail=clamp(m+(m-0.25*(n+s+w+e))*gain,min(m,bottom),max(m,top));
    if (contrast<max(0.025,0.105*peak)) { return detail; }
    let dir=vec2<f32>(luminance(n-s),luminance(e-w));
    let step_uv=dir*px*0.68/max(abs(dir.x)+abs(dir.y),0.0001);
    let a=(sample_color(uv-step_uv)+sample_color(uv+step_uv))*0.5;
    let b=(sample_color(uv-2.0*step_uv)+sample_color(uv+2.0*step_uv))*0.5;
    let edge=clamp(0.72*a+0.28*b,bottom,top);
    return mix(detail,edge,0.38*smoothstep(0.04,0.35,contrast));
}

fn lens_color(uv: vec2<f32>, color: vec3<f32>, z: f32) -> vec3<f32> {
    let radius=camera.lens.z*(z-camera.lens.y)/max(0.1,z);
    let close=textureSampleLevel(tertiary,linear_clamp,uv,0.0);
    let distant=textureSampleLevel(far_field,linear_clamp,uv,0.0);
    let far_mask=distant.w*smoothstep(0.62,1.58,radius);
    let near_mask=close.w*smoothstep(0.55,1.52,abs(radius));
    return mix(mix(color,distant.rgb,far_mask),close.rgb,near_mask);
}

fn glow(uv: vec2<f32>, z: f32) -> vec3<f32> {
    // The four source texels are non-negative. A dark bilinear footprint
    // needs neither depth rejection nor a second color gather.
    let spill=textureSampleLevel(secondary,linear_clamp,uv,0.0).rgb;
    if (all(spill<vec3<f32>(0.0001))) { return spill; }
    let size=textureDimensions(secondary);
    let q=uv*vec2<f32>(size)-0.5;
    let f=fract(q);
    let base=vec2<i32>(floor(q));
    var sum=vec3<f32>(0);
    var weight=0.0;
    for (var i=0;i<4;i++) {
        let o=vec2<i32>(i&1,i>>1);
        let pos=clamp(base+o,vec2<i32>(0),vec2<i32>(size)-1);
        let tap=textureLoad(eye_depth,min(2*pos+1,vec2<i32>(camera.viewport.xy)-1),0);
        let match_z=saturate(1.0-abs(metres(tap)-z)/max(0.06,0.015*z));
        let w=mix(1.0-f,f,vec2<f32>(o));
        let k=w.x*w.y*square(match_z);
        sum+=textureLoad(secondary,pos,0).rgb*k;
        weight+=k;
    }
    return mix(sum/max(0.00001,weight),spill,0.15);
}

@fragment
fn grade_fs(input: Screen) -> @location(0) vec4<f32> {
    let uv=input.uv;
    let z=metres(textureLoad(eye_depth,edge_coord(uv,textureDimensions(eye_depth)),0));
    var color=fxaa(uv);
    if (CINEMA && camera.lens.z>0.0) { color=lens_color(uv,color,z); }
    let exposed=color*camera.lens.x+glow(uv,z)*mix(0.055,0.085,atmosphere().night);
    let coord=(32.0*sqrt(sqrt(saturate(exposed/16.0)))+0.5)/33.0;
    // The LUT outputs linear display RGB. The canvas sRGB view transfers once.
    return vec4<f32>(textureSampleLevel(agx_table,linear_clamp,coord,0.0).rgb,1.0);
}
