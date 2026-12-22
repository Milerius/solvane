fn vapour(p: vec3<f32>, upper: bool, lod: f32) -> f32 {
    let drift=select(vec2<f32>(0.337,-0.176),vec2<f32>(-0.064,0.113),upper);
    let span=select(47.0,92.0,upper);
    let uv=(p.xz+frame.u_time.z*drift+vec2<f32>(0.14,0.09)*p.y)/span;
    let field=textureSampleLevel(cloud_mist,linear_repeat,uv,lod);
    let detail=textureSampleLevel(cloud_mist,linear_repeat,uv.yx*2.43+0.005*p.y,lod+0.5).a;
    return saturate(field.a*0.78+detail*0.44-0.09);
}

fn density_at(p: vec3<f32>, bounds: vec2<f32>, far: bool) -> f32 {
    let h=(-p.y-bounds.x)/(bounds.y-bounds.x);
    let shape=smoothstep(0.0,0.27,h)*(1.0-smoothstep(0.64,1.0,h));
    return smoothstep(0.25,0.78,vapour(p,far,0.9)+0.24*shape)*shape;
}

// RGB is premultiplied in-scattering, A is remaining transmittance.
fn layer(ray: vec3<f32>, limit: f32, bounds: vec2<f32>, far: bool, jitter: f32,
         incoming: vec4<f32>, sky: vec3<f32>, key: vec3<f32>) -> vec4<f32> {
    let start=max(0.0,(-bounds.x-frame.cam_pos.y)/ray.y);
    let stop=min(limit,(-bounds.y-frame.cam_pos.y)/ray.y);
    if (start>=stop || incoming.a<0.02) { return incoming; }
    let steps=select(12,6,far);
    let ds=(stop-start)/f32(steps);
    let light=frame.sun_dir.xyz;
    let lining=fourth(saturate(dot(ray,light)));
    var cloud=incoming;
    if (!CINEMA || camera.lens.w>=2.0) {
        let p=frame.cam_pos.xyz+ray*(0.35*start+0.65*stop);
        let a=vapour(p,far,1.0)*0.86;
        return vec4<f32>(cloud.rgb+cloud.a*a*(sky+key*0.44),cloud.a*(1.0-a));
    }
    for (var i=0;i<steps;i++) {
        let t=start+ds*(f32(i)+jitter);
        let p=frame.cam_pos.xyz+ray*t;
        let rho=density_at(p,bounds,far);
        if (rho<=0.008) { continue; }
        let d=select(3.1,7.3,far);
        let optical=density_at(p+light*d,bounds,far)+density_at(p+light*(d*2.5),bounds,far)
                   +density_at(p+light*(d*5.2),bounds,far);
        let sun=exp(-0.85*optical);
        let color=sky+key*(0.13+sun*(0.59+lining*0.7));
        let fade=smoothstep(85.0,350.0,t);
        let weight=1.0-exp(-ds*rho*select(0.17,0.068,far));
        cloud=vec4<f32>(cloud.rgb+cloud.a*weight*mix(color,sky*1.29,fade),cloud.a*(1.0-weight));
        if (cloud.a<0.02) { break; }
    }
    return cloud;
}

@fragment
fn clouds_fs(input: Screen) -> @location(0) vec4<f32> {
    let d=textureLoad(pyramid,vec2<i32>(input.clip.xy),0).x;
    if (d>0.0 && metres(d)<24.0) { return vec4<f32>(0); }
    let direction=eye_ray(input.uv);
    let ray=unit(direction);
    let limit=select(680.0,metres(d)*length(direction),d>0.0);
    let a=atmosphere();
    if (ray.y>=0.0) {
        if (d>0.0) { return vec4<f32>(0); }
        let q=ray.xz/max(0.08,ray.y)+frame.u_time.z*vec2<f32>(0.003,0.001);
        let veil=textureSampleLevel(cloud_mist,linear_repeat,q*0.27,1.0).a;
        let alpha=veil*(0.067+0.43*a.haze)*smoothstep(0.0,0.08,ray.y);
        return vec4<f32>(ambient(a)*alpha,alpha);
    }
    if (camera.wind.z<0.5 || ray.y> -0.035 || limit<30.0) { return vec4<f32>(0); }
    let env=textureSampleLevel(sky_view,linear_clamp,vec2<f32>(0.48,0.20),0.0).rgb;
    let sky=env*0.31+ambient(a)*vec3<f32>(0.27,0.40,0.55);
    let key=direct(vec3<f32>(1.06,0.98,0.87),a);
    let jitter=0.25+noise(input.clip.xy)*0.5;
    let near=layer(ray,limit,vec2<f32>(30,58),false,jitter,vec4<f32>(0,0,0,1),sky,key);
    let cloud=layer(ray,limit,vec2<f32>(85,170),true,jitter,near,sky,key);
    return vec4<f32>(cloud.rgb,1.0-cloud.a)*smoothstep(0.035,0.21,-ray.y);
}
