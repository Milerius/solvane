struct SkyRay {
    @invariant @builtin(position) clip: vec4<f32>,
    @location(0) ray: vec3<f32>,
}

@vertex
fn sky_vs(@builtin(vertex_index) i: u32) -> SkyRay {
    let xy = vec2<f32>(f32((i<<1u)&2u), f32(i&2u))*2.0-1.0;
    // Intersection of the two screen planes of a right-handed perspective camera.
    // Leave the ray unnormalized until after affine interpolation.
    let rows = transpose(frame.view_proj);
    let ray = cross(rows[1].xyz - xy.y*rows[3].xyz, rows[0].xyz - xy.x*rows[3].xyz);
    return SkyRay(vec4<f32>(xy,1.0,1.0), ray);
}

@fragment
fn sky_fs(input: SkyRay) -> @location(0) vec4<f32> {
    let a = atmosphere();
    let v = normalize(input.ray);
    let horizon = mat4x3<f32>(vec3<f32>(0.94,0.97,0.80), vec3<f32>(0.75,0.94,1.0),
                              vec3<f32>(1.0,0.73,0.41), vec3<f32>(0.24,0.26,0.48));
    let zenith = mat4x3<f32>(vec3<f32>(0.23,0.72,0.81), vec3<f32>(0.08,0.47,0.97),
                             vec3<f32>(0.18,0.48,0.41), vec3<f32>(0.045,0.047,0.16));
    let dusk = mix(zenith*frame.biome, vec3<f32>(0.41,0.30,0.62), a.amber);
    var top = mix(dusk, vec3<f32>(0.027,0.039,0.135), a.night);
    top = mix(top, vec3<f32>(0.31,0.43,0.58)*(1.0-0.68*a.night), a.rain);
    let low = mix(vec3<f32>(0.20,0.64,0.68)*ambient(a),vec3<f32>(0.07,0.08,0.19),frame.biome.w);
    let gradient = mix(fog_color(horizon*frame.biome,a), top, smoothstep(-0.075,0.65+0.3*a.haze,v.y));
    var sky = mix(low,gradient,smoothstep(-0.9,-0.08,v.y));
    let clear = (1.0-frame.biome.w)*(1.0-0.87*a.rain)*(1.0-0.57*a.haze);
    let star_uv = v.xz / max(0.25,1.0+v.y) * 236.0;
    let r = length(fract(star_uv)-0.5);
    let star = step(0.965,noise(floor(star_uv))) * (1.0-smoothstep(0.0,0.16+max(0.01,fwidth(r)),r));
    sky += star*vec3<f32>(0.72,0.86,1.0)*smoothstep(0.01,0.38,v.y)*a.night*clear;
    let d = length(v-frame.sun_dir.xyz);
    let disc = mix(vec3<f32>(1.0,0.91,0.54),vec3<f32>(0.66,0.86,1.0),a.night);
    sky += disc*clear*(0.28*exp(-d*4.3)+0.43*exp(-d*22.0));
    return vec4<f32>(mix(sky,disc,clear*(1.0-smoothstep(0.038,0.044,d))),1.0);
}
