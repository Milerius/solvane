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

@group(1) @binding(1) var pigment_xy: texture_2d<f32>;
@group(1) @binding(2) var ormh: texture_2d<f32>;
@group(1) @binding(11) var<uniform> botanical: Material;

fn tree_surface(mode: f32, base: vec3<f32>, at: DetailFrame, geo: vec3<f32>, eye: vec3<f32>) -> Detail {
    var out=Detail(base,vec3<f32>(0),1.0,0.64,0.51,0.5);
    if (botanical.params.w==0.0 || mode>1.0) { return out; }
    // Trunks are cylindrical and V already follows the varying circumference
    // of a branch. The leaf sheet shares its 4 by 2 chart with the cutout.
    let leaf=mode==1.0;
    let d=sample_detail(botanical,pigment_xy,ormh,at,eye,geo,!leaf);
    if (leaf) {
        let rib=smoothstep(0.73,0.88,d.height);
        let enamel=base*clamp(0.35+0.84*d.height+0.17*luminance(d.dye),0.58,1.16);
        let veins=sqrt(base)*mix(vec3<f32>(0.89,1.0,0.38),vec3<f32>(1.0,0.78,0.55),step(base.g,base.r));
        out=Detail(mix(enamel,veins,0.46*rib),d.slope*1.57,d.ao,d.rough,d.aux,d.height);
    } else {
        let bark=mix(base,d.dye,select(0.79,0.36,family.x==6u));
        out=Detail(bark*(0.62+0.67*d.height),d.slope,d.ao,d.rough,0.0,d.height);
    }
    return out;
}

@fragment
fn leaves_fs(input: PlantPixel,@builtin(front_facing) front: bool) -> ScenePixel {
    let p=input.pos;
    let geo=unit(select(-input.normal,input.normal,front));
    let eye=frame.cam_pos.xyz-p;
    let v=unit(eye);
    let texel=textureSample(botanical_atlas,height_repeat,input.uv);
    let at=aligned(input.uv,dpdx(input.uv),dpdy(input.uv),dpdx(p),dpdy(p));
    let leaf=input.mode==1.0;
    var pigment=input.pigment;
    if (leaf) {
        pigment*=decode_gamma(texel.rgb);
    } else if (input.mode<=2.0) {
        let moss=smoothstep(0.03,0.24,texel.g-texel.r+0.14*geo.y);
        pigment*=mix(vec3<f32>(1),vec3<f32>(0.67,1.09,0.61),moss);
        let bark=texel.rgb*mix(texel.rgb,sqrt(texel.rgb),0.54)*2.2;
        pigment*=select(vec3<f32>(0.61+0.77*texel.g),bark,input.mode==0.0);
        if (input.mode==2.0 && bank(p.xz)>-0.55) { pigment*=0.61+0.39*smoothstep(4.61,4.96,p.y); }
    }
    let d=tree_surface(input.mode,pigment,at,geo,eye);
    let wet=select(0.0,camera.film.x,input.mode<2.0 && frame.biome.w<0.5 && !on_board(p));
    let rough=mix(d.rough,select(0.35,0.15,leaf),wet);
    let base=d.dye*(1.0-wet*select(0.32,0.12,leaf));
    let n=detail_normal(geo,d.slope);
    let shade=grounding(input.clip.xy,p,geo,d.ao);
    let light=visibility(p,geo)*shade.y;
    let a=atmosphere();
    let sun=frame.sun_dir.xyz;
    let warm=direct(vec3<f32>(1.42,1.01,0.57),a);
    var diffuse=saturate(dot(n,sun));
    var trans=0.0;
    if (leaf) {
        let petal=base.r>base.g*1.14;
        let reserve=mix(0.29,select(0.58,0.68,petal),d.aux);
        diffuse=saturate((dot(n,sun)+0.4)/1.4)*(1.0-0.48*reserve);
        trans=thin_light(n,v,0.45-0.36*d.aux,reserve);
    }
    let indirect=ambient(a)*vec3<f32>(0.29,0.38,0.49)*(0.86+0.26*n.y)*shade.x;
    var lit=base*(indirect+warm*light*diffuse);
    let canopy=mix(0.18,1.0,light);
    lit+=warm*trans*canopy*vec3<f32>(1.0,0.82,0.4)*sqrt(base);
    if (input.mode<2.0) {
        lit+=highlights(base,n,v,rough,0.0,warm,light,fourth(1.0-saturate(dot(n,v))));
        if (leaf) { lit+=warm*light*dew(at,n,v,wet)*2.6; }
    }
    if (input.mode==3.0) {
        let h=saturate(dot(n,unit(sun+v)));
        lit+=warm*light*gloss32(h)*fourth(fourth(h));
    }
    if (input.mode==4.0) { lit+=(0.06+frame.climate.w)*vec3<f32>(5.7,2.4,0.24); }
    return scene_pixel(lit,p,n,rough,0.0);
}
