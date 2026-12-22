// H0 stays immutable until both reflection and refraction are finished.
fn screen_depth(uv: vec2<f32>) -> f32 {
    return textureLoad(eye_depth,edge_coord(uv,textureDimensions(eye_depth)),0);
}

fn surface_at(uv: vec2<f32>) -> vec4<f32> {
    return textureLoad(surface_data,edge_coord(uv,textureDimensions(surface_data)),0);
}

fn inside(q: vec3<f32>) -> bool {
    return q.z>0.0 && all(abs(q.xy-0.5)<vec2<f32>(0.5));
}

fn refine_hit(p: vec3<f32>, ray: vec3<f32>, first: f32, last: f32) -> vec4<f32> {
    var a=first;
    var b=last;
    for (var i=0;i<3;i++) {
        let t=(a+b)*0.5;
        let q=project(p+t*ray);
        if (q.z<metres(screen_depth(q.xy))) { a=t; } else { b=t; }
    }
    let h=project(p+b*ray);
    let delta=h.z-metres(screen_depth(h.xy));
    if (b<0.085 || delta<0.0 || delta>0.04+0.002*h.z) { return vec4<f32>(0); }
    let facing=dot(-ray,oct_decode(surface_at(h.xy).xy));
    if (facing<=0.0) { return vec4<f32>(0); }
    let edge=min(h.xy,1.0-h.xy);
    let confidence=smoothstep(0.0,0.06,min(edge.x,edge.y))*
        (1.0-smoothstep(7.5,12.0,b))*smoothstep(0.0,0.2,facing);
    return vec4<f32>(textureSampleLevel(scene,linear_clamp,h.xy,0.0).rgb,confidence);
}

@fragment
fn puddle_fs(input: Screen) -> @location(0) vec4<f32> {
    if (!CINEMA || all(camera.pool<=vec4<f32>(0.03))) { return vec4<f32>(0); }
    let uv=input.uv;
    let wet=surface_at(uv);
    if (wet.w<=0.12 || wet.z>=0.32) { return vec4<f32>(0); }
    let z=screen_depth(uv);
    if (z<=0.0) { return vec4<f32>(0); }
    let n=oct_decode(wet.xy);
    let p=world_at(uv,z)+0.02*n;
    let ray=reflect(unit(eye_ray(uv)),n);
    let limit=select(24,12,camera.lens.w>=1.0);
    var start=0.035;
    var level=0;
    var free=false;
    for (var i=0;i<limit;i++) {
        let stride=clamp(0.067+0.017*start,0.067,0.22)*f32(1<<u32(level));
        let end=min(start+stride,12.0);
        let q=project(p+end*ray);
        if (!inside(q)) { break; }
        let cell=edge_coord(q.xy,textureDimensions(pyramid,level));
        let nearest=textureLoad(pyramid,cell,level).x;
        if (q.z>=metres(nearest)) {
            if (level>0) { level-=1; continue; }
            if (q.z>=metres(screen_depth(q.xy))) {
                if (free) { return refine_hit(p,ray,start,end); }
                start=end;
                continue;
            }
        }
        free=true;
        start=end;
        if (start>=12.0) { break; }
        level=min(min(4,i32(textureNumLevels(pyramid))-1),level+1);
    }
    return vec4<f32>(0);
}

fn shaft_energy(a: Atmosphere,mu: f32) -> f32 {
    let clear=(1.0-frame.biome.w)*(1.0-smoothstep(0.41,0.91,a.rain));
    return smoothstep(-0.035,0.11,camera.solar.y)*clear*square(mu);
}

@fragment
fn shafts_fs(input: Screen) -> @location(0) vec4<f32> {
    let a=atmosphere();
    let v=eye_ray(input.uv);
    let mu=saturate(dot(unit(v),camera.solar.xyz));
    let energy=shaft_energy(a,mu);
    if (energy<0.005) { return vec4<f32>(0); }
    let count=select(4,8,CINEMA);
    let extent=min(56.0,metres(screen_depth(input.uv)));
    let step_size=extent/f32(count);
    let jitter=0.25+0.5*noise(floor(input.clip.xy));
    var total=0.0;
    for (var i=0;i<count;i++) {
        let z=step_size*(f32(i)+jitter);
        total+=shaft_shadow(frame.cam_pos.xyz+v*z,z)/(1.0+0.03*z);
    }
    let scatter=energy*total*step_size*(0.0022+0.0038*mu+0.002*a.haze);
    return vec4<f32>(daylight(a)*scatter,1.0);
}

struct Lighting {
    scatter: vec3<f32>,
    reflection: vec4<f32>,
}

fn gather(uv: vec2<f32>, depth: f32, wet: vec4<f32>, n: vec3<f32>) -> Lighting {
    let size=textureDimensions(tertiary);
    let xy=uv*vec2<f32>(size)-0.5;
    let base=vec2<i32>(floor(xy));
    let f=fract(xy);
    var shafts=vec3<f32>(0);
    var hits=vec4<f32>(0);
    var sum=vec2<f32>(0);
    for (var i=0;i<4;i++) {
        let offset=vec2<i32>(i&1,i>>1);
        let q=clamp(base+offset,vec2<i32>(0),vec2<i32>(size)-1);
        let coord=(vec2<f32>(q)+0.5)/vec2<f32>(size);
        let z=screen_depth(coord);
        if ((z==0.0)!=(depth==0.0)) { continue; }
        let tap=surface_at(coord);
        let w=mix(1.0-f,f,vec2<f32>(offset));
        var k=w.x*w.y;
        if (depth>0.0) { k*=bilateral(metres(depth),metres(z),n,oct_decode(tap.xy)); }
        shafts+=textureLoad(tertiary,q,0).rgb*k;
        sum.x+=k;
        if (CINEMA && wet.w>0.12 && tap.w>0.12 && tap.z<0.32) {
            let hit=textureLoad(secondary,q,0);
            hits+=vec4<f32>(hit.rgb*hit.w,hit.w)*k;
            sum.y+=k;
        }
    }
    let reflection=vec4<f32>(hits.rgb/max(0.00001,hits.w),hits.w/max(0.00001,sum.y));
    return Lighting(shafts/max(0.00001,sum.x),reflection);
}

fn probe(p: vec3<f32>, ray: vec3<f32>, roughness: f32) -> vec3<f32> {
    let at=vec2<f32>(0.5+0.5*dot(ray,camera.solar.xyz),sqrt(saturate(ray.y)));
    let blur=vec2<f32>(0.046,0.092)*roughness;
    var env=textureSampleLevel(sky_view,linear_clamp,at,0.0).rgb*0.5;
    env+=textureSampleLevel(sky_view,linear_clamp,at-blur,0.0).rgb*0.25;
    env+=textureSampleLevel(sky_view,linear_clamp,at+blur,0.0).rgb*0.25;
    if (frame.climate.w==0.0) { return env; }
    for (var i=0u;i<6u;i++) {
        let lamp=frame.lanterns[i].position_flicker;
        let delta=lamp.xyz-p;
        let r2=dot(delta,delta);
        if (r2>=144.0 || lamp.w<=0.0) { continue; }
        let lobe=gloss32(saturate(dot(ray,unit(delta))));
        env+=vec3<f32>(10.0,3.8,0.85)*lamp.w*mix(fourth(lobe),lobe,roughness)/(1.0+0.11*r2);
    }
    return env;
}

@fragment
fn resolve_fs(input: Screen) -> @location(0) vec4<f32> {
    let uv=input.uv;
    let base=textureLoad(scene,vec2<i32>(input.clip.xy),0);
    let wet=surface_at(uv);
    let v=unit(eye_ray(uv));
    let shafts=shaft_energy(atmosphere(),saturate(dot(v,camera.solar.xyz)))>=0.0048;
    if (!shafts && wet.w==0.0) { return base; }
    let depth=screen_depth(uv);
    let n=oct_decode(wet.xy);
    var light=Lighting(vec3<f32>(0),vec4<f32>(0));
    if (shafts || (CINEMA && wet.w>0.12 && wet.z<0.32)) { light=gather(uv,depth,wet,n); }
    var color=base.rgb;
    if (wet.w>0.0 && depth>0.0) {
        let hit=light.reflection;
        var image=hit.rgb;
        if (hit.w<0.999) {
            let fallback=probe(world_at(uv,depth),reflect(v,n),wet.z);
            image=mix(fallback,hit.rgb,hit.w);
        }
        let facing=1.0-saturate(dot(-v,n));
        let fresnel=0.0204+0.9796*fourth(facing)*facing;
        color=mix(color,image,wet.w*fresnel);
    }
    return vec4<f32>(color+light.scatter,base.w);
}
