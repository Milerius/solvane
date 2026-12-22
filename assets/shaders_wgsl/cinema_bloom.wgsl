// LEVEL is the destination index, starting at half resolution.
override LEVEL: u32=0u;

fn extract_light(rgb: vec3<f32>) -> vec3<f32> {
    let source=rgb*camera.lens.x;
    let y=min(12.0,luminance(source));
    let q=clamp(y-1.4+0.25,0.0,0.50);
    return source*max(y-1.4,q*q/(4.0*0.25))/max(luminance(source),0.0001);
}

fn sample_light(uv: vec2<f32>, first: bool) -> vec3<f32> {
    let rgb=textureSampleLevel(scene,linear_clamp,uv,0.0).rgb;
    if (first) { return extract_light(rgb); }
    return rgb;
}

fn kawase(uv: vec2<f32>, down: bool) -> vec3<f32> {
    let scale=select(0.5,1.0,down)/vec2<f32>(textureDimensions(scene));
    let first=down && LEVEL==0u;
    let a=select(vec2<f32>(0.5,0),vec2<f32>(0,0.5),(LEVEL&1u)!=0u)*scale;
    let b=scale*vec2<f32>(1,-1);
    var sum=(sample_light(uv+a,first)+sample_light(uv-a,first))*2.0;
    sum+=sample_light(uv+b,first)+sample_light(uv-b,first);
    sum+=sample_light(uv+scale,first)+sample_light(uv-scale,first);
    return sum*0.125;
}

@fragment
fn bloom_down(input: Screen) -> @location(0) vec4<f32> {
    return vec4<f32>(kawase(input.uv,true),1.0);
}

@fragment
fn bloom_up(input: Screen) -> @location(0) vec4<f32> {
    let weights=array<f32,5>(0.42,0.26,0.17,0.10,0.05);
    let scale=select(1.0/0.85,1.0,CINEMA);
    let last=select(2u,4u,CINEMA);
    let coarse=select(1.0,scale*weights[last],LEVEL+1u==last);
    let fine=textureLoad(secondary,vec2<i32>(input.clip.xy),0).rgb;
    return vec4<f32>(fine*weights[LEVEL]*scale+kawase(input.uv,false)*coarse,1.0);
}
