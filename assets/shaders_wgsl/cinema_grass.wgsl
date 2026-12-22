struct Contact {
    root_radius: vec4<f32>,
    velocity_impulse_age: vec4<f32>,
}

@group(2) @binding(9) var<storage,read> contacts: array<Contact>;
@group(2) @binding(10) var<storage,read_write> stems: array<vec4<f32>>;
@group(2) @binding(11) var<storage,read_write> dust: array<Particle>;
@group(2) @binding(12) var<storage,read_write> roots: array<u32>;

// X is a compact list of near scene slots. Y is the blade length at each
// absolute slot. The two tables share one upload, with zero Y for rigid props.
@group(2) @binding(13) var<storage,read> clumps: array<vec2<u32>>;

fn footprint(p: vec3<f32>) -> vec2<f32> {
    var force=vec2<f32>(0.0);
    for (var i=0u;i<min(32u,arrayLength(&contacts));i++) {
        let contact=contacts[i];
        let d=p-contact.root_radius.xyz;
        let radius=contact.root_radius.w;
        let r2=dot(d.xz,d.xz);
        if (r2>=radius*radius || abs(d.y)>0.65) { continue; }
        let velocity=contact.velocity_impulse_age;
        let r=sqrt(r2);
        let impulse=square(1.0-r/radius)*velocity.z*saturate(1.0-velocity.w*4.0);
        force+=(d.xz/max(0.02,r)+0.12*velocity.xy)*impulse;
    }
    return force;
}

// One state per submitted clump. Invalidate recycled instance slots as the
// visible list changes. All blades in a clump still retain their authored tips.
@compute @workgroup_size(64)
fn bend_grass(@builtin(global_invocation_id) id: vec3<u32>) {
    if (id.x>=u32(camera.clock.w)) { return; }
    let i=clumps[id.x].x;
    if (i>=arrayLength(&stems) || i>=arrayLength(&transforms)/4u) { return; }
    let m=model_matrix(i);
    let p=m[3].xyz;
    let key=bitcast<u32>(p.x)^(bitcast<u32>(p.z)*2654435761u);
    var state=select(vec4<f32>(0),stems[i],roots[i]==key);
    roots[i]=key;
    let to_eye=frame.cam_pos.xyz-p;
    if (dot(to_eye,to_eye)>1024.0 || frame.u_time.y<=0.0) {
        stems[i]=vec4<f32>(0);
        return;
    }
    let length_scale=max(0.1,length(m[1].xyz)*bitcast<f32>(clumps[i].y));
    let gust=wave(dot(p.xz,vec2<f32>(0.67,0.34))+frame.u_time.z*2.15);
    let goal=footprint(p)+camera.wind.xy*(0.024+gust*0.046);
    let elapsed=min(frame.u_time.y,1.0/15.0);
    let steps=clamp(ceil(elapsed*60.0),1.0,4.0);
    let dt=elapsed/steps;
    for (var j=0;j<i32(steps);j++) {
        let velocity=state.zw+((goal-state.xy)*164.0-state.zw*18.0)*dt;
        let pos=state.xy+velocity*dt;
        let limit=0.45*length_scale;
        state=vec4<f32>(pos*min(1.0,limit/max(1e-5,length(pos))),velocity);
    }
    stems[i]=state;
}

fn scatter(i: u32) -> f32 {
    let h=i*747796405u+2891336453u;
    let bits=((h>>((h>>28u)+4u))^h)*277803737u;
    return f32((bits>>22u)^bits)*(1.0/4294967296.0);
}

@compute @workgroup_size(64)
fn step_pollen(@builtin(global_invocation_id) id: vec3<u32>) {
    if (id.x>=arrayLength(&dust) || frame.u_time.y<=0.0) { return; }
    let phase=scatter(id.x*4u)*6.283185;
    let seed=scatter(id.x*4u+1u);
    let center=focus();
    let t=frame.u_time.x;
    let dt=frame.u_time.y;
    let wind=camera.wind.xy*(0.15+0.44*seed);
    let firefly=scatter(id.x*4u+2u)<0.085 && atmosphere().night>0.45;
    let v=vec3<f32>(wind.x+wave(t+phase)*0.16,wave(phase+t*1.7)*0.14,wind.y+0.16*wave(phase-t*0.9));
    var p=dust[id.x].position_age;
    if (dust[id.x].velocity_life.w==0.0 || distance(p.xyz,center)>17.0 || p.w>=1.0) {
        let r=mix(1.4,10.8,sqrt(scatter(id.x*4u+3u)));
        let q=vec3<f32>(wave(phase)*r,seed*2.7-0.65,cosine(phase)*r);
        p=vec4<f32>(center+q,select(0.0,seed,p.w==0.0));
    }
    let age=p.w+dt*(0.07+seed*0.12);
    let color=select(vec3<f32>(1.3,1.07,0.69)*ambient(atmosphere()),vec3<f32>(3.7,2.7,0.45),firefly);
    dust[id.x]=Particle(vec4<f32>(p.xyz+v*dt,age),vec4<f32>(v,1.0),vec4<f32>(color,f32(firefly)));
}
