override CLOAK: bool = false;

@group(1) @binding(1) var pigment_xy: texture_2d<f32>;
@group(1) @binding(2) var ormh: texture_2d<f32>;
@group(1) @binding(11) var<uniform> cloth: Material;
@group(1) @binding(12) var leather_xy: texture_2d<f32>;
@group(1) @binding(13) var leather_ormh: texture_2d<f32>;
@group(1) @binding(14) var<uniform> leather: Material;
@group(1) @binding(15) var alloy_xy: texture_2d<f32>;
@group(1) @binding(16) var alloy_ormh: texture_2d<f32>;
@group(1) @binding(17) var<uniform> alloy: Material;

struct CouturePixel {
    // The color pass compares equal against a separate skinned depth pass.
    @invariant @builtin(position) clip: vec4<f32>,
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) tangent: vec4<f32>,
    @location(3) uv: vec2<f32>,
    @location(4) @interpolate(flat) id: u32,
    @location(5) pigment: vec3<f32>,
    @location(6) rest: vec3<f32>,
    @location(7) head: f32,
}

fn couture(p: HeroPixel, rest: vec3<f32>, head: f32) -> CouturePixel {
    return CouturePixel(p.clip,p.pos,p.normal,p.tangent,p.uv,p.id,p.pigment,rest,head);
}

@vertex
fn hero_vs(input: HeroVertex, @builtin(instance_index) i: u32) -> CouturePixel {
    let id=instance_ids[i];
    let v=pose(id,input.position,input.normal,input.joints,input.weights);
    let head=select(vec4<f32>(0),input.weights,input.joints==vec4<u32>(5));
    return couture(hero_pixel(id,v,input.tangent,input.uv,vec3<f32>(1)),input.position,dot(head,vec4<f32>(1)));
}

@vertex
fn hero_shadow(input: HeroVertex, @builtin(instance_index) i: u32) -> @invariant @builtin(position) vec4<f32> {
    let v=pose(instance_ids[i],input.position,input.normal,input.joints,input.weights);
    return frame.light_vp*vec4<f32>(v.world,1.0);
}

@vertex
fn cast_vs(input: CastVertex, @builtin(instance_index) i: u32) -> CouturePixel {
    let id=instance_ids[i];
    let v=pose(id,input.position,input.normal,input.joints,vec4<f32>(1,0,0,0));
    let axis=select(vec3<f32>(0,1,0),vec3<f32>(1,0,0),abs(v.normal.y)>0.95);
    let tangent=vec4<f32>(normalize(cross(axis,v.normal)),1.0);
    let head=select(0.0,1.0,input.joints.x==5u);
    return couture(hero_pixel(id,v,tangent,vec2<f32>(0.5),input.pigment.rgb),input.position,head);
}

@vertex
fn cast_shadow(input: CastVertex, @builtin(instance_index) i: u32) -> @invariant @builtin(position) vec4<f32> {
    let v=pose(instance_ids[i],input.position,input.normal,input.joints,vec4<f32>(1,0,0,0));
    return frame.light_vp*vec4<f32>(v.world,1.0);
}

@fragment
fn actor_depth(input: CouturePixel) {
    if (plant(surfaces[input.id].finish.z) && sight_line_cutaway(input.pos,input.clip.xy,false)) { discard; }
}

// The color charts contain small swatches and the cast has no chart at all.
// Project in metres before skinning. Rebuild the axes on the animated mesh.
fn tailoring(input: CouturePixel) -> DetailFrame {
    let dx=dpdx(input.rest);
    let dy=dpdy(input.rest);
    let axes=face_axes(cross(dx,dy));
    let at=detail_plane(input.rest,dx,dy,axes[0],axes[1]);
    return aligned(at.uv,at.gx,at.gy,dpdx(input.pos),dpdy(input.pos));
}

fn finish_kind(base: vec3<f32>, mask: vec4<f32>, s: Surface, height: f32, head: f32) -> u32 {
    if (any(s.emission_zone.xyz>vec3<f32>(0.0))) { return 0u; }
    if (s.finish.y>0.3 || mask.a>0.3) { return 3u; }
    if (family.x==10u) { return select(4u,2u,mask.b>0.18); }
    if (mask.b>0.18 || CLOAK) { return 1u; }
    if (mask.r>0.18) { return 4u; }
    if (mask.g>0.18) { return 0u; }
    let warm=base.r>1.45*base.g && base.r>base.b*1.14;
    // Part of the face chart is intentionally undyed. Joint 5 is the head
    // on every courier and on the cast, including the jaw and beard.
    if (head>0.38) { return select(0u,4u,warm); }
    // Vertex-painted guides have peach hands and faces, and plum boots.
    if (family.x==11u && height>0.56 && warm && base.r>0.41 && base.g<0.5) { return 4u; }
    if (warm || (height<0.25 && base.r<0.24)) { return 2u; }
    return select(0u,1u,s.finish.x>0.43);
}

fn textile(base: Stone, kind: u32, at: DetailFrame) -> Stone {
    let color=base.pigment;
    let zero=vec3<f32>(0);
    var out=base;
    if (kind==1u && cloth.params.w>0.0) {
        let d=sample_detail(cloth,pigment_xy,ormh,scaled_frame(at,cloth.params.x),zero,zero,false);
        let silk=color*clamp(0.35+1.79*luminance(d.dye),0.58,1.43);
        let gilt=vec3<f32>(1.0,0.59,0.16)*mix(0.69,1.24,d.height);
        let thread=smoothstep(0.17,0.93,d.aux);
        out=Stone(mix(silk,gilt,thread),d.slope*1.28,d.ao,d.rough,0.68*thread,0.0);
    } else if ((kind==2u || kind==4u) && leather.params.w>0.0) {
        let d=sample_detail(leather,leather_xy,leather_ormh,scaled_frame(at,leather.params.x),zero,zero,false);
        if (kind==4u) {
            // B holds pores independent of the lockstitch height and normals.
            out.pigment*=0.933+0.134*d.aux;
            out.rough=clamp(base.rough*0.68+0.235*d.aux,0.31,0.72);
        } else {
            let wax=smoothstep(0.29,0.68,d.dye.g);
            let grain=color*clamp(0.38+2.35*d.dye.r,0.37,1.48);
            out=Stone(mix(grain,d.dye,0.16+0.72*wax),1.2*d.slope,d.ao,d.rough,0.04,0.0);
        }
    } else if (kind==3u && alloy.params.w>0.0) {
        let d=sample_detail(alloy,alloy_xy,alloy_ormh,scaled_frame(at,alloy.params.x),zero,zero,false);
        let sheen=color*clamp(0.49+1.23*d.dye.r,0.48,1.42);
        // Enamel on the trim uses the same mask as unpainted bronze.
        // Preserve the dye in its hammer marks and expose less oxide.
        let paint=max(color.r-5.0*color.g,max(color.b-color.g,color.g-color.r));
        let enamel=smoothstep(0.018,0.15,paint);
        let bronze=vec3<f32>(0.04,0.24,0.17);
        let oxide=mix(vec3<f32>(0.11,0.19,0.21),bronze,smoothstep(0.06,0.27,color.r-color.b));
        let wear=(1.0-d.aux)*mix(0.68,0.10,enamel);
        let metal=max(mix(0.57,0.35,enamel),base.metal)*(1.0-wear);
        out=Stone(mix(sheen,oxide,wear),d.slope,d.ao,d.rough,metal,0.0);
    }
    return out;
}

fn nature(base: Stone, at: DetailFrame, eye: vec3<f32>, geo: vec3<f32>, mask: vec4<f32>) -> Stone {
    let color=base.pigment;
    let wood=family.x==12u && mask.r>0.5;
    if (wood && cloth.params.w>0.0) {
        let d=sample_detail(cloth,pigment_xy,ormh,scaled_frame(at,cloth.params.x),eye,geo,true);
        return Stone(mix(color,d.dye,0.81),d.slope,d.ao,d.rough,0.0,0.0);
    }
    if (!wood && leather.params.w>0.0) {
        let d=sample_detail(leather,leather_xy,leather_ormh,scaled_frame(at,leather.params.x),eye,geo,false);
        return Stone(color*(0.78+0.62*d.height),d.slope,d.ao,d.rough,0.0,0.0);
    }
    return base;
}

// Across the direction of the brush the highlight is long and soft.
fn brushed(n: vec3<f32>, h: vec3<f32>, across: vec3<f32>, rough: f32) -> f32 {
    let along=unit(across-n*dot(n,across));
    let x=dot(h,along);
    let y=dot(h,cross(n,along));
    let width=max(0.034,rough*rough);
    return 0.62*square(width/(width+0.47*x*x+7.5*y*y))*saturate(dot(h,n));
}

// The green dye lane is hair in the skinned Courier bodies. Rigid guides
// and scenery use a different pigment vocabulary and never receive this lobe.
fn hair_light(t: vec3<f32>, n: vec3<f32>, h: vec3<f32>, base: vec3<f32>) -> vec3<f32> {
    let strand=unit(t+n*0.105);
    let shift=dot(strand,h);
    let main=gloss32(saturate(1.0-shift*shift));
    let secondary_shift=dot(unit(t-n*0.22),h);
    let lobe=fourth(fourth(saturate(1.0-secondary_shift*secondary_shift)));
    return (0.32*main+0.13*lobe*sqrt(base))*saturate(dot(h,n)+0.12);
}

@fragment
fn couture_fs(input: CouturePixel,@builtin(front_facing) front: bool) -> ScenePixel {
    let id=input.id;
    let s=surfaces[id];
    let finish=s.finish;
    let mask=textureSample(hero_dye_mask,height_repeat,input.uv);
    let pigment=textureSample(hero_albedo,height_repeat,input.uv).rgb;
    let relief=textureSample(hero_normal,height_repeat,input.uv).rgb;
    let color=max(vec3<f32>(0),pigment*input.pigment*dye(id,mask)*s.color.rgb);
    let geo=unit(input.normal);
    let t_raw=input.tangent.xyz-geo*dot(geo,input.tangent.xyz);
    let t_len=dot(t_raw,t_raw);
    let t_fallback=unit(cross(select(vec3<f32>(0,1,0),vec3<f32>(1,0,0),abs(geo.y)>0.95),geo));
    let tangent=select(t_fallback,t_raw*inverseSqrt(t_len),t_len>1e-8);
    let bitangent=cross(geo,tangent)*input.tangent.w;
    let mapped=mat3x3<f32>(tangent,bitangent,geo)*vec3<f32>(relief.xy*2.0-1.0,relief.z);
    let eye=frame.cam_pos.xyz-input.pos;
    let v=unit(eye);
    let at=tailoring(input);
    let leaf=plant(finish.z) && finish.z!=13.0;
    let kind=finish_kind(color,mask,s,input.rest.y,input.head);
    var material=Stone(color,vec3<f32>(0),1.0,finish.x,finish.y,0.0);
    if (leaf) { material=nature(material,at,eye,geo,mask); }
    else if (!plant(finish.z)) { material=textile(material,kind,at); }
    let base=material.pigment;
    let metal=material.metal;
    let n=detail_normal(unit(select(-mapped,mapped,front)),material.slope);
    let a=atmosphere();
    let key=daylight(a);
    let shade=grounding(input.clip.xy,input.pos,select(-geo,geo,front),material.ao);
    let light=visibility(input.pos,select(-geo,geo,front))*shade.y;
    let ndl=saturate(dot(n,frame.sun_dir.xyz));
    let facing=saturate(dot(n,v));
    let rim=fourth(1.0-facing);
    let body=s.rig.x>=0.0;
    let hero=body && finish.y<0.3 && family.x!=10u;
    let rel=input.pos-model_matrix(id)[3].xyz;
    let ear=hero && rel.y>1.18 && rel.y<1.78 && length(rel.xz)>0.105 && mask.r>0.25;
    let cloak=CLOAK && finish.y<0.1 && all(s.emission_zone.xyz==vec3<f32>(0));
    let blade=leaf && !(family.x==12u && mask.r>0.5);
    let energy=select(select(0.0,0.09,cloak),select(0.22,0.39,blade),ear || blade);
    let trans=thin_light(n,v,select(0.62,0.29,ear || leaf),energy);
    let tint=select(vec3<f32>(1.0,0.73,0.39),vec3<f32>(1.0,0.24,0.09),ear);
    let bands=cel_light(hemisphere(n,a)*shade.x,key*(1.0-energy),ndl*light);
    var lit=base*bands*(1.0-metal*0.42)+sqrt(base)*trans*tint*key*light;
    if (body || CLOAK) {
        let bounce=ambient(a)*mix(vec3<f32>(0.95,0.68,0.57),vec3<f32>(0.62,0.81,1.0),n.y*0.5+0.5);
        lit+=bounce*shade.x*(0.14*sqrt(base)+0.018+0.048*rim)*(0.65+0.35*facing);
    }
    let half_vector=unit(v+frame.sun_dir.xyz);
    lit+=highlights(base,n,v,material.rough,metal,key,light,rim);
    if (metal>0.2) {
        let lobe=brushed(n,half_vector,at.across,material.rough);
        lit+=metal*mix(sqrt(base),vec3<f32>(1),rim)*(key*light*lobe+hemisphere(reflect(-v,n),a)*0.54);
    }
    if (blade) { lit+=key*light*dew(at,n,v,camera.film.x); }
    lit+=vec3<f32>(1.0,0.62,0.16)*rim*light*(0.05+0.28*ndl);
    if (hero) { lit+=key*light*mask.g*hair_light(tangent,n,half_vector,base); }
    lit+=lamp_light(input.pos,base,n,reflect(-v,n)*(1.0-material.rough*0.62));
    lit+=base*vec3<f32>(0.15,0.095,0.055)*(0.4+0.6*facing)*(1.0-metal*0.65);
    let g=abs(dot(geo,v));
    let w=max(fwidth(g),0.002);
    let ink=(1.0-smoothstep(0.14-w,0.22+w,g))*select(1.0,0.7,finish.y>0.3);
    let glow=s.emission_zone.xyz;
    lit=mix(lit,vec3<f32>(0.015,0.014,0.045),select(0.72*ink,0.0,any(glow>vec3<f32>(0))));
    lit+=glow*(base+0.35)*1.6+finish.w*vec3<f32>(8.3,4.7,1.9);
    return scene_pixel(lit,input.pos,n,material.rough,0.0);
}
