override CLOAK: bool = false;

@fragment
fn actor_depth(input: HeroPixel) {
    if (plant(surfaces[input.id].finish.z) && sight_line_cutaway(input.pos,input.clip.xy,false)) { discard; }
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
fn couture_fs(input: HeroPixel,@builtin(front_facing) front: bool) -> ScenePixel {
    let id=input.id;
    let s=surfaces[id];
    let finish=s.finish;
    let mask=textureSample(hero_dye_mask,linear_repeat,input.uv);
    let pigment=textureSample(hero_albedo,linear_repeat,input.uv).rgb;
    let relief=textureSample(hero_normal,linear_repeat,input.uv).rgb;
    let base=max(vec3<f32>(0),pigment*input.pigment*dye(id,mask)*s.color.rgb);
    let geo=unit(input.normal);
    let t_raw=input.tangent.xyz-geo*dot(geo,input.tangent.xyz);
    let t_len=dot(t_raw,t_raw);
    let t_fallback=unit(cross(select(vec3<f32>(0,1,0),vec3<f32>(1,0,0),abs(geo.y)>0.95),geo));
    let tangent=select(t_fallback,t_raw*inverseSqrt(t_len),t_len>1e-8);
    let bitangent=cross(geo,tangent)*input.tangent.w;
    let mapped=mat3x3<f32>(tangent,bitangent,geo)*vec3<f32>(relief.xy*2.0-1.0,relief.z);
    let n=unit(select(-mapped,mapped,front));
    let v=unit(frame.cam_pos.xyz-input.pos);
    let a=atmosphere();
    let key=daylight(a);
    let shade=grounding(input.clip.xy,input.pos,select(-geo,geo,front),1.0);
    let light=visibility(input.pos,select(-geo,geo,front))*shade.y;
    let ndl=saturate(dot(n,frame.sun_dir.xyz));
    let facing=saturate(dot(n,v));
    let rim=fourth(1.0-facing);
    let body=s.rig.x>=0.0;
    let hero=body && finish.y<0.3;
    let root=model_matrix(id)[3].xyz;
    let rel=input.pos-root;
    // R is skin, G is hair. A cloak is a rigid socket mesh in either equipment pack.
    let ear=hero && rel.y>1.18 && rel.y<1.78 && length(rel.xz)>0.105 && mask.r>0.25;
    let cloak=CLOAK && finish.y<0.1 && all(s.emission_zone.xyz==vec3<f32>(0));
    let leaf=plant(finish.z) && finish.z!=13.0;
    let energy=select(select(0.0,0.09,cloak),0.22,ear || leaf);
    let trans=thin_light(n,v,select(0.62,0.35,ear || leaf),energy);
    let tint=select(vec3<f32>(1.0,0.73,0.39),vec3<f32>(1.0,0.24,0.09),ear);
    let bands=cel_light(hemisphere(n,a)*shade.x,key*(1.0-energy),ndl*light);
    var lit=base*bands*(1.0-finish.y*0.42)+sqrt(base)*trans*tint*key*light;
    if (body || CLOAK) {
        // Broad sky bounce keeps dark dyed cloth legible inside the lower cel band.
        let bounce=ambient(a)*mix(vec3<f32>(0.95,0.68,0.57),vec3<f32>(0.62,0.81,1.0),n.y*0.5+0.5);
        lit+=bounce*shade.x*(0.14*sqrt(base)+0.018+0.048*rim)*(0.65+0.35*facing);
    }
    let half_vector=unit(v+frame.sun_dir.xyz);
    lit+=highlights(base,n,v,finish.x,finish.y,key,light,rim);
    lit+=vec3<f32>(1.0,0.62,0.16)*rim*light*(0.05+0.28*ndl);
    if (hero) { lit+=key*light*mask.g*hair_light(tangent,n,half_vector,base); }
    lit+=lamp_light(input.pos,base,n,reflect(-v,n)*(1.0-finish.x*0.62));
    lit+=base*vec3<f32>(0.15,0.095,0.055)*(0.4+0.6*facing)*(1.0-finish.y*0.65);
    let g=abs(dot(geo,v));
    let w=max(fwidth(g),0.002);
    let ink=(1.0-smoothstep(0.14-w,0.22+w,g))*select(1.0,0.7,finish.y>0.3);
    let glow=s.emission_zone.xyz;
    lit=mix(lit,vec3<f32>(0.015,0.014,0.045),select(0.72*ink,0.0,any(glow>vec3<f32>(0))));
    lit+=glow*(base+0.35)*1.6+finish.w*vec3<f32>(8.3,4.7,1.9);
    return scene_pixel(lit,input.pos,n,finish.x,0.0);
}
