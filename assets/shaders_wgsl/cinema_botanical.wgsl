fn plant_position(input: PlantVertex,id: u32) -> vec3<f32> {
    let model=model_matrix(id);
    let p=(model*vec4<f32>(input.position,1.0)).xyz;
    let swaying=deform(p,input.pigment.a);
    return bent(swaying,id,input.pigment.a);
}

@vertex
fn leaves_vs(input: PlantVertex,@builtin(instance_index) i: u32) -> PlantPixel {
    let id=instance_ids[i];
    let p=plant_position(input,id);
    let n=geometric(basis(model_matrix(id)),input.normal);
    return PlantPixel(frame.view_proj*vec4<f32>(p,1.0),p,n,input.pigment.rgb,input.uv,surfaces[id].finish.z);
}

@vertex
fn leaves_shadow(input: PlantVertex,@builtin(instance_index) i: u32) -> PlantDepth {
    let id=instance_ids[i];
    let p=plant_position(input,id);
    return PlantDepth(frame.light_vp*vec4<f32>(p,1.0),input.uv,surfaces[id].finish.z);
}

@fragment
fn leaves_depth(input: PlantPixel) {
    let alpha=textureSample(botanical_atlas,linear_repeat,input.uv).a;
    if (cut_leaf(input.mode,alpha) || sight_line_cutaway(input.pos,input.clip.xy,true)) { discard; }
}

@fragment
fn leaves_fs(input: PlantPixel,@builtin(front_facing) front: bool) -> ScenePixel {
    let p=input.pos;
    let n=unit(select(-input.normal,input.normal,front));
    let v=unit(frame.cam_pos.xyz-p);
    let texel=textureSample(botanical_atlas,linear_repeat,input.uv);
    let shade=grounding(input.clip.xy,p,n,1.0);
    let light=visibility(p,n)*shade.y;
    let a=atmosphere();
    let sun=frame.sun_dir.xyz;
    let warm=direct(vec3<f32>(1.42,1.01,0.57),a);
    var base=input.pigment;
    var diffuse=saturate(dot(n,sun));
    var trans=0.0;
    if (input.mode==1.0) {
        base*=decode_gamma(texel.rgb);
        let petal=base.r>base.g*1.14;
        let reserve=select(0.22,0.30,petal);
        diffuse=saturate((dot(n,sun)+0.35)/1.35)*(1.0-reserve);
        trans=thin_light(n,v,select(0.35,0.18,petal),reserve);
    } else if (input.mode<=2.0) {
        let moss=smoothstep(0.03,0.24,texel.g-texel.r+0.14*n.y);
        base*=mix(vec3<f32>(1),vec3<f32>(0.67,1.09,0.61),moss);
        let bark=texel.rgb*mix(texel.rgb,sqrt(texel.rgb),0.54)*2.2;
        base*=select(vec3<f32>(0.61+0.77*texel.g),bark,input.mode==0.0);
        if (input.mode==2.0 && bank(p.xz)>-0.55) { base*=0.61+0.39*smoothstep(4.61,4.96,p.y); }
    }
    let indirect=ambient(a)*vec3<f32>(0.29,0.38,0.49)*(0.86+0.26*n.y)*shade.x;
    var lit=base*(indirect+warm*light*diffuse);
    lit+=warm*trans*light*vec3<f32>(1.0,0.72,0.32)*sqrt(base);
    if (input.mode==3.0) {
        let h=saturate(dot(n,unit(sun+v)));
        lit+=warm*light*gloss32(h)*fourth(fourth(h));
    }
    if (input.mode==4.0) { lit+=(0.06+frame.climate.w)*vec3<f32>(5.7,2.4,0.24); }
    return scene_pixel(lit,p,n,0.64,0.0);
}
