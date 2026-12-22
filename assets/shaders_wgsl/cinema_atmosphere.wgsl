// Metres, sea-level extinction in inverse metres, Rec.709 wavelengths.
const earth=6360000.0;
const top=6460000.0;
const beta_r=vec3<f32>(5.802,13.558,33.100)*1.0e-6;
const beta_m=3.996e-6;
const extinction_m=4.440e-6;

fn sky_distance(radius: f32, mu: f32) -> f32 {
    let b=radius*mu;
    return sqrt(max(0.0,b*b+(top-radius)*(top+radius)))-b;
}

fn height_at(radius: f32, mu: f32, t: f32) -> f32 {
    return max(0.0,sqrt(radius*radius+t*(t+2.0*radius*mu))-earth);
}

fn density(h: f32) -> vec2<f32> {
    return exp(-h*vec2<f32>(1.0/8000.0,1.0/1200.0));
}

fn extinction(amount: vec2<f32>) -> vec3<f32> {
    return beta_r*amount.x+extinction_m*amount.y*(1.0+atmosphere().haze*4.2);
}

fn sunlight(h: f32, mu: f32) -> vec3<f32> {
    let uv=vec2<f32>(0.5+0.5*sign(mu)*sqrt(abs(mu)),sqrt(max(0.0,h*0.00001)));
    return textureSampleLevel(transmittance,linear_clamp,uv,0.0).rgb;
}

@fragment
fn transmit_fs(input: Screen) -> @location(0) vec4<f32> {
    let radius=earth+100000.0*square(input.uv.y);
    let u=input.uv.x*2.0-1.0;
    let mu=u*abs(u);
    if (mu<0.0 && radius*radius*(1.0-mu*mu)<earth*earth) { return vec4<f32>(0.0); }
    let ds=sky_distance(radius,mu)/32.0;
    var od=vec2<f32>(0.0);
    for (var i=0;i<32;i++) { od+=density(height_at(radius,mu,ds*(f32(i)+0.5))); }
    return vec4<f32>(exp(-extinction(od*ds)),1.0);
}

@fragment
fn scatter_fs(input: Screen) -> @location(0) vec4<f32> {
    let h=100000.0*square(input.uv.y);
    let solar_mu=input.uv.x*2.0-1.0;
    var light=vec3<f32>(0);
    var bounce=vec3<f32>(0);
    for (var i=0;i<12;i++) {
        let mu=(f32(i)+0.5)/6.0-1.0;
        let path=sky_distance(earth+h,mu)*0.12;
        let height=height_at(earth+h,mu,path);
        let sun=sunlight(height,solar_mu);
        let scatter=(1.0-sunlight(h,mu))*select(0.22,0.86,mu>0.0);
        bounce+=scatter;
        light+=scatter*sun;
    }
    let multi=light/max(vec3<f32>(2.0),12.0-bounce);
    return vec4<f32>(multi*0.07957747,1.0);
}

fn sky_scatter(y: f32, mu: f32) -> vec3<f32> {
    let g=0.8;
    let den=max(0.001,1.0+g*g-2.0*g*mu);
    let mie=(1.0-g*g)*0.07957747*inverseSqrt(den*den*den);
    let rayleigh=0.0596831*(1.0+mu*mu);
    let radius=earth+128.0;
    let ds=sky_distance(radius,y)/20.0;
    var color=vec3<f32>(0);
    var weight=vec3<f32>(1);
    for (var i=0;i<20;i++) {
        let t=(f32(i)+0.5)*ds;
        let h=height_at(radius,y,t);
        let local_mu=(camera.solar.y*radius+mu*t)/(earth+h);
        let amount=density(h);
        let beta=extinction(amount);
        let transmit=exp(-beta*ds);
        let sun=sunlight(h,local_mu);
        let uv=vec2<f32>(0.5+0.5*local_mu,sqrt(h*0.00001));
        let fill=textureSampleLevel(multiple,linear_clamp,uv,0.0).rgb;
        let scatter=beta_r*amount.x*(rayleigh*sun+fill)
            +beta_m*amount.y*(mie*sun+fill)*(1.0+atmosphere().haze*2.5);
        color+=weight*(1.0-transmit)*scatter/max(beta,vec3<f32>(1e-10));
        weight*=transmit;
    }
    return color*14.5;
}

@fragment
fn sky_table_fs(input: Screen) -> @location(0) vec4<f32> {
    let a=atmosphere();
    let y=square(input.uv.y);
    let mu=input.uv.x*2.0-1.0;
    let horizon=1.0-smoothstep(0.0,0.34,y);
    let twilight=smoothstep(-0.31,0.05,camera.solar.y);
    let dusk=mix(vec3<f32>(0.036,0.061,0.15),vec3<f32>(1.04,0.255,0.15),a.amber);
    let night=mix(vec3<f32>(0.003,0.009,0.044),vec3<f32>(0.047,0.078,0.18),horizon);
    let day=sky_scatter(y,mu)+horizon*dusk*(0.16+0.42*a.amber);
    let color=mix(night,day,twilight);
    let gray=vec3<f32>(0.68,0.79,0.91)*(0.11+luminance(color)*0.7);
    return vec4<f32>(mix(color,gray,0.7*a.haze+0.29*a.rain),1.0);
}

@fragment
fn sky_hdr(input: Screen) -> @location(0) vec4<f32> {
    let v=unit(eye_ray(input.uv));
    let a=atmosphere();
    let key=frame.sun_dir.xyz;
    let uv=vec2<f32>(0.5+0.5*dot(v,camera.solar.xyz),sqrt(saturate(v.y)));
    let scatter=textureSampleLevel(sky_view,linear_clamp,uv,0.0).rgb;
    let underside=vec3<f32>(0.029,0.217,0.256)*ambient(a);
    var color=mix(underside,scatter,smoothstep(-0.67,0.0,v.y));
    let stars=v.xz/max(0.2,1.0+v.y)*215.0;
    let dist=length(fract(stars)-0.5);
    let width=max(0.01,fwidth(dist));
    let star=step(0.972,noise(floor(stars)))*(1.0-smoothstep(0.005,0.091+width,dist));
    let d=distance(key,v);
    let disc=1.0-smoothstep(0.023,0.023+max(0.00035,fwidth(d)),d);
    let shift=unit(key+vec3<f32>(0.011,0.006,0.0));
    let crescent=disc*smoothstep(0.020,0.021+fwidth(d),distance(shift,v));
    let night=1.0-smoothstep(-0.31,-0.045,camera.solar.y);
    let clear=(1.0-frame.biome.w)*(1.0-0.93*a.rain)*(1.0-0.68*a.haze);
    color+=star*vec3<f32>(0.65,0.77,0.91)*night*clear*smoothstep(0.0,0.27,v.y);
    color+=clear*night*vec3<f32>(0.49,0.74,1.04)*(0.19*exp(-d*7.0)+crescent*1.6);
    let solar_disc=1.0-smoothstep(0.012,0.014,distance(v,camera.solar.xyz));
    color+=solar_disc*vec3<f32>(9.0,6.8,3.8)*clear*smoothstep(-0.04,0.03,v.y);
    let deck=textureSampleLevel(secondary,linear_clamp,input.uv,0.0);
    color=deck.rgb+(1.0-deck.a)*color;
    color=mix(color,vec3<f32>(0.038,0.04,0.118),frame.biome.w);
    return vec4<f32>(color,1.0);
}
