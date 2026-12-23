// The bed is immutable H0. Its alpha still encodes world height and its
// color already represents radiance, including below the West Brook.
fn radiance(rgb: vec3<f32>) -> vec3<f32> { return rgb; }
fn water_finish(rgb: vec3<f32>) -> vec3<f32> { return rgb; }

fn premultiply(color: vec4<f32>) -> vec4<f32> {
    return vec4<f32>(color.rgb*color.a,color.a);
}

@fragment
fn optical_fs(input: WaterPixel) -> @location(0) vec4<f32> {
    return premultiply(water_color(input));
}

@fragment
fn weather_fs(input: FxPixel) -> @location(0) vec4<f32> {
    let raw=fx_color(input);
    let intensity=select(1.0,3.8,input.tint_kind.w>=2.0);
    return premultiply(vec4<f32>(raw.rgb*intensity,raw.a));
}

@vertex
fn pollen_vs(@builtin(vertex_index) vertex: u32,@builtin(instance_index) i: u32) -> FxPixel {
    let state=particles[i];
    let p=state.position_age;
    let firefly=state.tint_kind.w;
    let uv=vec2<f32>(f32(vertex&1u),f32(vertex>>1u))*2.0-1.0;
    let scale=mix(0.019,0.042,firefly);
    let offset=(camera.right.xyz*uv.x+camera.up.xyz*uv.y)*scale;
    let clip=frame.view_proj*vec4<f32>(p.xyz+offset,1.0);
    let fade=smoothstep(0.0,0.16,p.w)*(1.0-smoothstep(0.67,1.0,p.w));
    let glow=fade*mix(0.21,0.60+0.23*wave(p.w*19.0),firefly)*smoothstep(1.3,3.5,clip.w);
    return FxPixel(clip,uv,state.tint_kind,glow);
}

@fragment
fn pollen_fs(input: FxPixel) -> @location(0) vec4<f32> {
    let a=exp(-5.4*dot(input.uv,input.uv))*input.glow*(1.0-atmosphere().rain);
    return vec4<f32>(input.tint_kind.xyz*a,a);
}

@fragment
fn spell_hdr(input: SpellPixel, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    return premultiply(spell_color(input,front));
}
