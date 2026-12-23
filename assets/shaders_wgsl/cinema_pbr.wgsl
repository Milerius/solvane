@group(1) @binding(1) var pigment_xy: texture_2d<f32>;
@group(1) @binding(2) var ormh: texture_2d<f32>;
@group(1) @binding(11) var<uniform> ground: Material;
@group(1) @binding(12) var cliff_xy: texture_2d<f32>;
@group(1) @binding(13) var cliff_ormh: texture_2d<f32>;
@group(1) @binding(14) var<uniform> cliff: Material;
@group(1) @binding(15) var meadow_xy: texture_2d<f32>;
@group(1) @binding(16) var meadow_ormh: texture_2d<f32>;
@group(1) @binding(17) var<uniform> meadow: Material;

@group(1) @binding(34) var<uniform> timber: Material;

fn dressed_wall(base: Stone, m: Material, xy: texture_2d<f32>, data: texture_2d<f32>,
                at: DetailFrame, eye: vec3<f32>, geo: vec3<f32>) -> Stone {
    if (m.params.w==0.0) { return base; }
    let cut=sample_detail(m,xy,data,scaled_frame(at,m.params.x),eye,geo,true);
    let joint=smoothstep(0.13,0.41,cut.height);
    let wall=mix(base.pigment,cut.dye,0.68)*(0.55+0.45*joint);
    return Stone(wall,cut.slope,cut.ao,cut.rough,0.0,0.0);
}

fn cedar(base: Stone, m: Material, xy: texture_2d<f32>, data: texture_2d<f32>,
         at: DetailFrame, eye: vec3<f32>, geo: vec3<f32>) -> Stone {
    if (m.params.w==0.0) { return base; }
    let plank=sample_detail(m,xy,data,scaled_frame(at,m.params.x),eye,geo,true);
    let grain=clamp(0.38+2.35*luminance(plank.dye),0.38,1.48);
    let paint=smoothstep(0.01,0.15,max(base.pigment.g,base.pigment.b)-base.pigment.r);
    let stained=mix(base.pigment*grain,plank.dye,mix(0.24,0.018,paint));
    return Stone(stained,plank.slope,plank.ao,plank.rough,plank.aux,0.0);
}

fn pitched(base: Stone, p: vec3<f32>, dx: vec3<f32>, dy: vec3<f32>, n: vec3<f32>, eye: vec3<f32>) -> Stone {
    if (meadow.params.w==0.0) { return base; }
    // Project in the slope plane. Positive rows always run from ridge to eave.
    // Interpolated normals turn through the round terracotta ridge. Anchor
    // the chart to its triangle so rows do not swim across the cap.
    let face=unit(cross(dx,dy)*100000.0);
    let plane=select(-face,face,dot(face,n)>0.0);
    let axis=unit(cross(vec3<f32>(0,1,0),plane));
    let at=detail_plane(p,dx,dy,axis,unit(cross(plane,axis)));
    let d=sample_detail(meadow,meadow_xy,meadow_ormh,scaled_frame(at,meadow.params.x),eye,n,true);
    let groove=smoothstep(0.12,0.49,d.height);
    let terra=mix(base.pigment,d.dye,0.65);
    let slate=base.pigment*(0.37+1.23*d.dye.r);
    let clay=select(terra,slate,base.pigment.b>base.pigment.r);
    return Stone(clay*(0.46+0.54*groove),d.slope,d.ao,d.rough,0.0,0.0);
}

fn elevation(base: Stone, p: vec3<f32>, dx: vec3<f32>, dy: vec3<f32>, n: vec3<f32>, at: DetailFrame) -> Stone {
    let c=base.pigment;
    let eye=frame.cam_pos.xyz-p;
    let roof_tint=c.r>2.25*c.g || c.b>c.r*1.17;
    let slope=n.y>0.29 && n.y<0.999;
    if (family.x==4u && slope && p.y>1.55 && (roof_tint || (n.y>0.51 && c.r<0.24))) {
        return pitched(base,p,dx,dy,n,eye);
    }
    if (family.x==6u) {
        return cedar(base,ground,pigment_xy,ormh,at,eye,n);
    }
    if (family.x==4u && (c.r<0.36 || (c.g<0.23 && c.r>1.72*c.g))) {
        return cedar(base,timber,terrain_albedo,terrain_normal_ao,at,eye,n);
    }
    // Limewashed upper stories retain their authored warm color. Foundation
    // courses, quoins, arches, pale trim and stand-alone pillars are ashlar.
    if (family.x==4u && abs(n.y)<0.28 && c.r>0.54 && c.g<0.84*c.r && p.y>1.1) {
        if (cliff.params.w==0.0) { return base; }
        let d=sample_detail(cliff,cliff_xy,cliff_ormh,scaled_frame(at,cliff.params.x),eye,n,true);
        let stucco=mix(c,d.dye,0.62)*mix(0.68,1.0,smoothstep(0.14,0.45,d.height));
        return Stone(stucco,d.slope*1.24,d.ao,d.rough,0.0,0.0);
    }
    return dressed_wall(base,ground,pigment_xy,ormh,at,eye,n);
}

fn woody(base: Stone, at: DetailFrame, n: vec3<f32>, eye: vec3<f32>) -> Stone {
    if (ground.params.w==0.0) { return base; }
    let leaf=family.x==8u;
    // The hollow logs in Whispering Grove share a primitive with pale
    // stepping stones and tufts of moss. Only the warm timber has bark.
    if (!leaf && base.pigment.r<1.17*base.pigment.g) { return base; }
    let d=sample_detail(ground,pigment_xy,ormh,scaled_frame(at,ground.params.x),eye,n,!leaf);
    let value=mix(base.pigment,d.dye*min(1.0,base.pigment.r*3.6),0.52)*(0.67+0.52*d.height);
    let color=select(value,base.pigment*(0.84+0.37*d.height),leaf);
    return Stone(color,d.slope*select(1.0,0.43,leaf),d.ao,d.rough,0.0,0.0);
}

fn sample_stone(m: Material, pigment_tex: texture_2d<f32>, data_tex: texture_2d<f32>,
                p: vec3<f32>, dx: vec3<f32>, dy: vec3<f32>, u: vec3<f32>, v: vec3<f32>,
                geo: vec3<f32>, color: vec3<f32>, front: bool, ground_face: bool) -> Stone {
    if (family.x==2u && !ground_face) {
        let stone=Stone(color,vec3<f32>(0),1.0,0.72,0.0,0.0);
        return dressed_wall(stone,m,pigment_tex,data_tex,detail_plane(p,dx,dy,u,v),frame.cam_pos.xyz-p,geo);
    }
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

fn sample_pavement(p: vec3<f32>, n: vec3<f32>, dx: vec3<f32>, dy: vec3<f32>, color: vec3<f32>,
                   finish: vec4<f32>, front: bool, land: Land) -> Stone {
    let wood = finish.z==9.0;
    let grass = !wood && land.cobble<0.04;
    let top = grass && meadow.params.w>0.0;
    let x = vec3<f32>(1,0,0);
    let y = vec3<f32>(0,1,0);
    let z = vec3<f32>(0,0,1);
    let w = land.weights;
    let horizontal = w.y/max(dot(w,vec3<f32>(1)),0.0001);
    var result = Stone(color,vec3<f32>(0),1.0,finish.x,finish.y,0.0);
    // Streamed maps become ready independently. Never borrow the top chart
    // for a vertical face while its full cliff mip chain is still in flight.
    if (cliff.params.w==0.0 && land.cliff>0.0) {
        let bank=triplanar(p,n,dx,dy,color,wood,land);
        return Stone(bank.color,bank.slope,bank.ao,finish.x,finish.y,0.0);
    }
    if (horizontal>0.02 || cliff.params.w==0.0) {
        if (top) {
            result=sample_stone(meadow,meadow_xy,meadow_ormh,p,dx,dy,x,-z,n,color,front,true);
        } else if (ground.params.w>0.0 && !grass) {
            result=sample_stone(ground,pigment_xy,ormh,p,dx,dy,x,-z,n,color,front,true);
        } else {
            let old = triplanar(p,n,dx,dy,color,wood,land);
            result.ao=old.ao;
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

fn pavement(p: vec3<f32>, n: vec3<f32>, dx: vec3<f32>, dy: vec3<f32>, dye: vec3<f32>,
            finish: vec4<f32>, front: bool, pixel: f32) -> Stone {
    let terrain=finish.z==8.0;
    let land=terrain_cover(n,dx,dy,dye,terrain);
    let surface=sample_pavement(p,n,dx,dy,dye,finish,front,land);
    if (!terrain) { return surface; }
    let stone=Relief(surface.pigment,surface.slope,surface.ao);
    let ground_finish=landscape(p,pixel,dye,land,stone);
    let rough=mix(surface.rough,0.56,0.32*land.cobble*land.wear*(1.0-surface.coverage));
    return Stone(ground_finish.color,ground_finish.slope,ground_finish.ao,rough,surface.metal,surface.coverage);
}
