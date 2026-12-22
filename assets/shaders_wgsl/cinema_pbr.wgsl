struct Material {
    origin: vec4<f32>,
    major: vec4<f32>,
    minor: vec4<f32>,
    params: vec4<f32>, // tiles/m, relief in m, maximum waterline, 1-based id
}

@group(1) @binding(1) var pigment_xy: texture_2d<f32>;
@group(1) @binding(2) var ormh: texture_2d<f32>;
@group(1) @binding(11) var<uniform> ground: Material;
@group(1) @binding(12) var cliff_xy: texture_2d<f32>;
@group(1) @binding(13) var cliff_ormh: texture_2d<f32>;
@group(1) @binding(14) var<uniform> cliff: Material;
@group(1) @binding(15) var meadow_xy: texture_2d<f32>;
@group(1) @binding(16) var meadow_ormh: texture_2d<f32>;
@group(1) @binding(17) var<uniform> meadow: Material;

struct Stone {
    pigment: vec3<f32>,
    slope: vec3<f32>,
    ao: f32,
    rough: f32,
    metal: f32,
    coverage: f32,
}

fn parallax(height: texture_2d<f32>, uv: vec2<f32>, gx: vec2<f32>, gy: vec2<f32>,
            view: vec3<f32>, scale: f32, d2: f32, waterline: f32) -> vec2<f32> {
    let footprint=max(dot(gx,gx),dot(gy,gy));
    if (!CINEMA || d2>=484.0 || scale==0.0 || view.z<=0.16 || footprint>0.0009) { return uv; }
    var path = -view.xy*(scale/max(0.22,view.z));
    path *= min(1.0,0.035/max(length(path),0.00001));
    path *= (1.0-smoothstep(16.0,22.0,sqrt(d2)))*smoothstep(0.16,0.30,view.z);
    if (dot(path,path)<0.25*footprint) { return uv; }
    // The interface is a plane through the relief. Stop at it before tracing
    // submerged mortar. Keep the two final material reads anisotropic.
    let start=textureSampleGrad(height,height_repeat,uv,gx,gy).a;
    if (start<waterline-0.023) { return uv; }
    var previous = 1.0-max(waterline,start);
    for (var i=1; i<=8; i++) {
        let t = f32(i)*0.125;
        let h = textureSampleGrad(height,height_repeat,uv+t*path,gx,gy).a;
        let delta = 1.0-t-max(waterline,h);
        if (delta<=0.0) {
            let at = t+0.125*delta/max(previous-delta,0.00001);
            return uv+path*at;
        }
        previous=delta;
    }
    return uv+path;
}

fn sample_stone(m: Material, pigment_tex: texture_2d<f32>, data_tex: texture_2d<f32>,
                p: vec3<f32>, dx: vec3<f32>, dy: vec3<f32>, u: vec3<f32>, v: vec3<f32>,
                geo: vec3<f32>, color: vec3<f32>, front: bool, ground_face: bool) -> Stone {
    let id = u32(m.params.w)-1u;
    let film = camera.film[id];
    let pool = camera.pool[id];
    let flat = smoothstep(0.91,0.995,geo.y);
    let view = frame.cam_pos.xyz-p;
    let d2 = dot(view,view);
    let eye = unit(view);
    let view_ts = vec3<f32>(dot(eye,u),-dot(eye,v),dot(eye,geo));
    // Image rows go down. Tangent +Y goes up. Use unwrapped gradients on all faces.
    let rate = m.params.x;
    let gx = vec2<f32>(dot(dx,u),-dot(dx,v))*rate;
    let gy = vec2<f32>(dot(dy,u),-dot(dy,v))*rate;
    let origin = vec2<f32>(dot(p,u),-dot(p,v))*rate;
    let cover = smoothstep(0.018,0.13,color.g-max(color.r,color.b));
    let allowed = ground_face && front && cover<0.24;
    let waterline = m.params.z*pool;
    let scale = select(0.0,m.params.y*rate,front && id!=3u);
    let surface = select(0.0,waterline*flat,allowed);
    let uv = parallax(data_tex,origin,gx,gy,view_ts,scale,d2,surface);
    let pigment = textureSampleGrad(pigment_tex,linear_repeat,uv,gx,gy);
    let data = textureSampleGrad(data_tex,linear_repeat,uv,gx,gy);
    let albedo = to_linear(saturate(m.origin.rgb+pigment.a*m.major.rgb+pigment.b*m.minor.rgb));
    let xy = pigment.rg*2.0-1.0;
    let normal = unit(vec3<f32>(xy,sqrt(max(0.0,1.0-dot(xy,xy)))));
    let tilt = (u*normal.x+v*normal.y)/max(0.38,normal.z);
    var coverage = flat*smoothstep(0.03,0.12,pool)*(1.0-smoothstep(waterline-0.023,waterline+0.038,data.a));
    if (!allowed || data.b>0.1 || (id==2u && data.a<0.01)) { coverage=0.0; }
    let dark = select(select(0.57,0.65,id==2u),0.49,id==3u);
    let wet = film*(1.0-data.b);
    let rgb = mix(color,albedo,0.73)*mix(1.0,dark,wet);
    let rough = mix(data.g*(1.0-0.35*wet),0.06,coverage);
    return Stone(rgb,tilt,data.r,rough,data.b,coverage);
}

fn blend_stone(a: Stone, b: Stone, t: f32) -> Stone {
    return Stone(mix(a.pigment,b.pigment,t),mix(a.slope,b.slope,t),mix(a.ao,b.ao,t),
                 mix(a.rough,b.rough,t),mix(a.metal,b.metal,t),mix(a.coverage,b.coverage,t));
}

fn pavement(p: vec3<f32>, n: vec3<f32>, dx: vec3<f32>, dy: vec3<f32>, color: vec3<f32>,
            finish: vec4<f32>, front: bool) -> Stone {
    let wood = finish.z==9.0;
    let grass = !wood && color.g>max(color.r,color.b)+0.018;
    let top = grass && meadow.params.w>0.0;
    let x = vec3<f32>(1,0,0);
    let y = vec3<f32>(0,1,0);
    let z = vec3<f32>(0,0,1);
    let w = n*n*n*n;
    let horizontal = w.y/max(dot(w,vec3<f32>(1)),0.0001);
    var result = Stone(color,vec3<f32>(0),1.0,finish.x,finish.y,0.0);
    if (horizontal>0.02 || cliff.params.w==0.0) {
        if (top) {
            result=sample_stone(meadow,meadow_xy,meadow_ormh,p,dx,dy,x,-z,n,color,front,true);
        } else if (ground.params.w>0.0 && !grass) {
            result=sample_stone(ground,pigment_xy,ormh,p,dx,dy,x,-z,n,color,front,true);
        } else {
            let old = triplanar(p,n,dx,dy,color,wood);
            result.pigment=old.color;
            result.slope=old.slope;
        }
    }
    if (horizontal>=0.98 || cliff.params.w==0.0) { return result; }
    let t = w.z/max(0.0001,w.x+w.z);
    var side = result;
    if (t<0.98) {
        side=sample_stone(cliff,cliff_xy,cliff_ormh,p,dx,dy,z,y,n,color,front,false);
    }
    if (t>0.02) {
        let other=sample_stone(cliff,cliff_xy,cliff_ormh,p,dx,dy,x,y,n,color,front,false);
        side=blend_stone(side,other,select(t,1.0,t>=0.98));
    }
    return blend_stone(side,result,smoothstep(0.02,0.98,horizontal));
}
