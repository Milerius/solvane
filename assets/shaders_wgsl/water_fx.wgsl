// @part water_vertex
override WATER_BIAS: f32 = 0.0002;

struct WaterPixel {
    @invariant @builtin(position) clip: vec4<f32>,
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) @interpolate(flat) mode: f32,
}

@vertex
fn water_vs(@location(0) pos: vec3<f32>, @location(1) normal: vec3<f32>,
            @builtin(instance_index) i: u32) -> WaterPixel {
    let id = instance_ids[i];
    let model = model_matrix(id);
    var p = model * vec4<f32>(pos,1.0);
    let mode = surfaces[id].finish.z;
    if (mode >= 13.0) { p.y = select(-18.0,-36.0,mode == 13.0); }
    var clip = frame.view_proj*p;
    // Keep the open sea and both cloud banks behind coplanar scenery.
    if (mode == 4.0 || mode >= 13.0) { clip.z += WATER_BIAS*clip.w; }
    return WaterPixel(clip,p.xyz,geometric(basis(model),normal),mode);
}

// @part waves
struct Swell {
    dx: vec3<f32>,
    dz: vec3<f32>,
}

fn band(flow: vec2<f32>, heading: mat2x2<f32>, direction: vec2<f32>, period: f32, slope: f32) -> Swell {
    let k = 6.2831853/period;
    let along = dot(flow,direction);
    let fade = 1.0-smoothstep(0.18*period,0.50*period,fwidth(along));
    let phase = k*along-sqrt(9.81*k)*frame.u_time.x;
    let d = heading*direction;
    let h = -d*wave(phase);
    let dp = vec3<f32>(h.x,wave(phase+1.570796),h.y)*(slope*fade);
    return Swell(dp*d.x,dp*d.y);
}

fn water_normal(p: vec2<f32>, river: bool) -> vec3<f32> {
    var d = vec2<f32>(-0.8,0.6);
    var flow = vec2<f32>(dot(p,d),dot(p,vec2<f32>(-d.y,d.x)));
    if (river) {
        let q = p+vec2<f32>(35.0,4.0);
        let mill = p+vec2<f32>(56.16,3.0);
        let turn = smoothstep(-7.0,-1.0,q.x);
        let race = (1.0-smoothstep(1.9,3.0,abs(mill.x)))*smoothstep(0.0,3.0,mill.y);
        let center = 0.85*wave(0.41*(p.x+51.0))+0.44*wave(0.87*(p.x+51.0));
        let west = vec2<f32>(-q.x,-q.y-center);
        let south = vec2<f32>(q.y,-q.x+0.92*wave(0.44*p.y));
        flow = mix(mix(west,south,turn),vec2<f32>(21.16-mill.y,mill.x-1.0),race);
        d = normalize(vec2<f32>(-1.0+turn+race,turn-race));
    }
    let heading = mat2x2<f32>(d,vec2<f32>(-d.y,d.x));
    let size = select(1.0,0.61,river);
    let a = band(flow,heading,vec2<f32>(1,0),3.8*size,0.081);
    let b = band(flow,heading,vec2<f32>(0.88,0.475),1.54*size,0.093);
    let c = band(flow,heading,vec2<f32>(0.77,-0.638),0.68*size,0.074);
    let e = band(flow,heading,vec2<f32>(0.53,0.848),0.29*size,0.048);
    let dx = vec3<f32>(1,0,0)+a.dx+b.dx+c.dx+e.dx;
    let dz = vec3<f32>(0,0,1)+a.dz+b.dz+c.dz+e.dz;
    return normalize(cross(dz,dx));
}

fn thickness(height: f32, sample_alpha: f32) -> f32 {
    return height+10.0*sample_alpha-6.0;
}

// A dry tap anywhere in the bilinear footprint would pull a bank across the waterline.
fn refracted_bed(uv: vec2<f32>, height: f32, original: vec4<f32>) -> vec4<f32> {
    let size = vec2<i32>(textureDimensions(bed));
    let p = uv*vec2<f32>(size)-0.5;
    let ij = vec2<i32>(floor(p));
    if (any(ij < vec2<i32>(0)) || any(ij+1 >= size)) { return original; }
    let a = textureLoad(bed,ij,0);
    let b = textureLoad(bed,ij+vec2<i32>(1,0),0);
    let c = textureLoad(bed,ij+vec2<i32>(0,1),0);
    let d = textureLoad(bed,ij+1,0);
    let minimum = min(min(a.a,b.a),min(c.a,d.a));
    if (thickness(height,minimum) <= 0.02) { return original; }
    let f = fract(p);
    return mix(mix(a,b,f.x),mix(c,d,f.x),f.y);
}

// @part classic_radiance
// Undo the transfer curve and ACES shoulder before integrating optical depth.
fn radiance(rgb: vec3<f32>) -> vec3<f32> {
    let y = min(vec3<f32>(0.992),decode_gamma(rgb));
    let a = 2.51-2.43*y;
    let b = 0.03-0.59*y;
    return (sqrt(b*b+0.56*a*y)-b)/(2.0*a);
}

fn water_finish(rgb: vec3<f32>) -> vec3<f32> { return film_aces(rgb); }

// @part water_optics
fn through_water(p: vec3<f32>, ray: vec3<f32>, raw: vec4<f32>, depth: f32,
                 sky: vec3<f32>, light: f32) -> vec3<f32> {
    let vertical = max(0.32,-ray.y);
    let hit = frame.view_proj * vec4<f32>(p+ray*(min(depth,0.95)/vertical),1.0);
    let uv = 0.5 + vec2<f32>(0.5,-0.5)*hit.xy/max(0.001,hit.w);
    let bent = refracted_bed(uv,p.y,raw);
    let bend = smoothstep(0.02,0.13,depth);
    let metres = max(0.0,mix(depth,thickness(p.y,bent.a),bend));
    let path = metres/vertical;
    let bottom = radiance(mix(raw.rgb,bent.rgb,bend));
    let absorption = vec3<f32>(3.55,1.56,1.74)*mix(0.30,1.0,smoothstep(0.18,0.62,metres));
    let transmission = exp(-absorption*path);
    let body = mix(vec3<f32>(0.022,0.21,0.20),vec3<f32>(0.010,0.070,0.135),smoothstep(1.25,1.55,metres));
    return mix(body*sky*(0.67+0.33*light),bottom,transmission);
}

fn reflected_sky(p: vec3<f32>, r: vec3<f32>, key: vec3<f32>, sky: vec3<f32>) -> vec3<f32> {
    let cloud = textureSampleLevel(cloud_mist,linear_repeat,r.xz*0.58+frame.u_time.x*0.003,2.0).a;
    let hue = mix(vec3<f32>(1.23,0.86,0.46),vec3<f32>(0.12,0.33,0.61),smoothstep(0.0,0.83,r.y));
    let h4 = fourth(saturate(dot(r,frame.sun_dir.xyz)));
    let color = (hue+0.42*cloud)*sky + key*h4*h4*h4;
    let probe = frame.view_proj*vec4<f32>(p+r*2.35,1.0);
    if (probe.w <= 0.0) { return color; }
    let delta = probe.xy*vec2<f32>(0.5,-0.5)/probe.w;
    let edge = max(abs(delta.x),abs(delta.y));
    if (edge >= 0.5) { return color; }
    let shore = textureSampleLevel(bed,linear_repeat,delta+0.5,0.0);
    let weight = smoothstep(0.04,0.31,-thickness(p.y,shore.a))*(1.0-smoothstep(0.42,0.5,edge));
    return mix(color,radiance(shore.rgb),weight);
}

fn glitter(h: f32) -> f32 {
    let h4 = fourth(h);
    let h32 = square(fourth(h4));
    let h128 = fourth(h32);
    let h160 = h128*h32;
    let h896 = h128*square(h128)*fourth(h128);
    return 1.4*h160+6.0*h896*h4;
}

fn foam(p: vec3<f32>, slope: vec2<f32>, depth: f32, pixel: f32, river: bool) -> f32 {
    var edge = depth;
    var pool = 0.0;
    if (river) {
        edge = min(depth,max(0.0,bank(p.xz)+0.12));
        pool = 1.0-smoothstep(0.18,1.78,distance(p.xz,vec2<f32>(-56.16,-3.0)));
    }
    let contact = 1.0-smoothstep(0.025,0.19,edge);
    if (contact+pool <= 0.0) { return 0.0; }
    let q = p.xz+0.29*slope;
    let uv = q*0.56+vec2<f32>(0.075,0.04)*frame.u_time.x;
    let lace = textureSampleLevel(cloud_mist,linear_repeat,uv,log2(max(1.0,pixel*300.0))).a;
    let curl = wave(9.0*q.x+wave(13.0*q.y+frame.u_time.x)+2.0*frame.u_time.x);
    let thread = 1.0-smoothstep(0.008,0.045+pixel,abs(edge-0.064-0.027*curl));
    return saturate((0.38*thread+0.51*contact+pool)*smoothstep(0.17,0.79,lace+0.18*curl+0.16));
}

fn cascade(p: vec3<f32>, across: f32, pixel: f32, light: f32, a: Atmosphere) -> vec4<f32> {
    let drop = max(0.0,4.61-p.y);
    let flight = (sqrt(1.0+19.62*drop)-1.0)/9.81;
    let y = flight-frame.u_time.x;
    let braid = across+0.038*wave(8.0*across+5.0*flight)+0.022*wave(7.0*y+4.0*across);
    let ribbon = wave(14.0*braid)+0.52*wave(27.0*braid+1.6*flight+1.570796);
    let uv = vec2<f32>(0.68*across,1.42*y);
    let air = textureSampleLevel(cloud_mist,linear_repeat,uv,log2(max(1.0,pixel*400.0))).a;
    let froth = smoothstep(-0.95,1.41,ribbon+0.8*air+0.23*wave(44.0*y+across));
    let white = mix(vec3<f32>(0.029,0.17,0.18),vec3<f32>(1.56,1.75,1.77),froth);
    let rgb = water_finish(white*(0.65*ambient(a)+0.35*light*daylight(a)));
    return vec4<f32>(exterior_tint(rgb,p),0.61+0.39*froth);
}

// Mode 13 is the far bank under Dawnbreak, mode 14 the near one.
fn cloud_layer(p: vec3<f32>, dx: vec2<f32>, dy: vec2<f32>, far: bool, a: Atmosphere) -> vec4<f32> {
    let scale = select(32.0,53.0,far);
    let uv = p.xz/scale + select(vec2<f32>(0.0053,0.0013),vec2<f32>(0.0021,-0.0009),far)*frame.u_time.x;
    let bank = textureSampleGrad(cloud_mist,linear_repeat,uv,dx/scale,dy/scale);
    let shade = select(vec3<f32>(1.0,0.98,0.85),vec3<f32>(0.69,0.86,0.99),far);
    let range = distance(frame.cam_pos.xyz,p);
    let rgb = mix(bank.rgb,shade,select(0.12,0.31,far))*ambient(a);
    let alpha = bank.a*(1.0-smoothstep(61.0,93.0,range))*select(0.74,0.89,far);
    return vec4<f32>(mix(rgb,mist_tint(a),0.36*smoothstep(21.0,74.0,range)),alpha);
}

fn water_color(input: WaterPixel) -> vec4<f32> {
    let p = input.pos;
    let view = frame.cam_pos.xyz-p;
    let v = normalize(view);
    let up = normalize(select(-input.normal,input.normal,dot(input.normal,v) >= 0.0));
    let dx = dpdx(p);
    let dy = dpdy(p);
    let pixel = length(abs(dx)+abs(dy));
    let river = input.mode == 11.0;
    let n = water_normal(p.xz,river);
    let light = visibility(p,up);
    let a = atmosphere();
    if (input.mode >= 13.0) { return cloud_layer(p,dx.xz,dy.xz,input.mode == 13.0,a); }
    if (abs(up.y) < 0.65 || input.mode == 12.0) {
        return cascade(p,select(p.x,p.z,p.x < -60.0),pixel,light,a);
    }
    let raw = textureLoad(bed,vec2<i32>(input.clip.xy),0);
    let depth = max(0.0,thickness(p.y,raw.a));
    let key = daylight(a);
    let sky = ambient(a);
    let through = through_water(p,refract(-v,n,0.7502),raw,depth,sky,light);
    let grazing = 1.0-saturate(dot(n,v));
    let fresnel = 0.02+0.98*fourth(grazing)*grazing;
    let mirror = reflect(-v,n);
    let r = normalize(vec3<f32>(mirror.x,abs(mirror.y)+0.002,mirror.z));
    let h = saturate(dot(n,normalize(frame.sun_dir.xyz+v)));
    var rgb = mix(through,reflected_sky(p,r,key,sky),fresnel)+key*(light*glitter(h));
    rgb += lamp_light(p,vec3<f32>(0.07,0.13,0.11),n,r);
    rgb = mix(rgb,sky*vec3<f32>(1.42,1.59,1.55)*(0.65+0.35*light),foam(p,n.xz,depth,pixel,river));
    if (a.rain > 0.0) { rgb += vec3<f32>(0.29,0.44,0.53)*drop_rings(p.xz,pixel,a.rain); }
    let haze = smoothstep(19.0,69.0,length(view)*(1.0+a.haze));
    return vec4<f32>(exterior_tint(mix(water_finish(rgb),mist_tint(a),haze),p),1.0);
}

// @part rain_fx
struct FxPixel {
    @invariant @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) @interpolate(flat) tint_kind: vec4<f32>,
    @location(2) @interpolate(flat) glow: f32,
}

@vertex
fn fx_vs(@builtin(vertex_index) vertex: u32, @builtin(instance_index) i: u32) -> FxPixel {
    let state = particles[i];
    let p = state.position_age.xyz;
    let age = state.position_age.w;
    let kind = state.tint_kind.w;
    let uv = vec2<f32>(f32(vertex & 1u),f32(vertex >> 1u))*2.0-1.0;
    let camera = transpose(frame.view_proj);
    let right = normalize(camera[0].xyz);
    let up = normalize(camera[1].xyz);
    let phase = f32(i)*2.39+frame.u_time.x;
    let edge = 1.0-smoothstep(8.7,12.0,distance(p.xz,focus().xz));
    let fade = smoothstep(0.0,0.12,age)*(1.0-smoothstep(0.77,1.0,age));
    var offset = (right*uv.x+up*uv.y)*0.136;
    var glow = edge*fade;
    if (kind == 0.0) {
        offset = right*uv.x*0.012+vec3<f32>(-0.197,1.0,0.096)*uv.y*0.26;
        glow *= atmosphere().rain;
    } else if (kind == 1.0) {
        let q = uv*vec2<f32>(0.55+0.43*wave(phase*2.8),1.0);
        let c = wave(phase+1.570796);
        let s = wave(phase);
        let turn = mat2x2<f32>(c,s,-s,c)*q;
        offset = (right*turn.x+up*turn.y)*0.092;
        glow *= select(0.0,frame.climate.z,frame.climate.y == 1.0);
    } else if (kind == 2.0) {
        glow = edge*frame.climate.w*(0.6+0.38*wave(phase*2.1));
    } else {
        offset *= 0.8+1.4*age;
        glow = 1.0-age;
    }
    let center = frame.view_proj*vec4<f32>(p,1.0);
    if (kind < 3.0) { glow *= smoothstep(1.6,3.0,center.w); }
    if (state.velocity_life.w <= 0.0 || glow <= 0.0) {
        return FxPixel(vec4<f32>(2,2,2,1),uv,state.tint_kind,0.0);
    }
    return FxPixel(frame.view_proj*vec4<f32>(p+offset,1.0),uv,state.tint_kind,glow);
}

fn fx_color(input: FxPixel) -> vec4<f32> {
    let uv = input.uv;
    let r = length(uv);
    let kind = input.tint_kind.w;
    var rgb = input.tint_kind.rgb;
    var alpha = input.glow;
    if (kind == 0.0) {
        rgb *= vec3<f32>(0.71,0.86,1.0);
        alpha *= (1.0-uv.x*uv.x)*(1.0-uv.y*uv.y)*0.54;
    } else if (kind == 1.0) {
        let q = vec2<f32>(uv.x*(1.19+0.45*uv.y),uv.y+0.19*exp(-abs(uv.x)*9.0));
        rgb *= mix(vec3<f32>(0.99,0.31,0.52),vec3<f32>(1.0,0.94,0.83),0.54+0.43*uv.y);
        alpha *= 1.0-smoothstep(0.72,1.0,length(q));
    } else if (kind == 2.0) {
        rgb *= mix(vec3<f32>(1.0,1.0,0.66),vec3<f32>(1.0,0.55,0.085),smoothstep(0.04,0.44,r));
        alpha *= exp(-4.6*r*r)*0.73+exp(-67.0*r*r)*0.68;
    } else {
        let core = 1.0-smoothstep(0.0,0.83,abs(uv.x)+abs(uv.y));
        let ring = exp(-19.0*abs(r-0.78));
        rgb = mix(rgb,vec3<f32>(1.0,0.97,0.71),core);
        alpha *= core+0.42*exp(-5.0*r*r)+0.65*ring;
    }
    return vec4<f32>(rgb,saturate(alpha));
}

// @part classic_water
@fragment
fn water_fs(input: WaterPixel) -> @location(0) vec4<f32> { return water_color(input); }

@fragment
fn fx_fs(input: FxPixel) -> @location(0) vec4<f32> { return fx_color(input); }
