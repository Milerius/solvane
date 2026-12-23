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

// The timber sheet contains seven horizontal boards, complete with scarf
// joints and nails. Fit each oak facet inside the first uninterrupted board,
// rotating the normal frame with the grain. Differentiate before wrapping.
fn post_chart(at: DetailFrame) -> DetailFrame {
    let uv=vec2<f32>(0.193-0.284*at.uv.y,(0.15+0.70*fract(8.0*at.uv.x+0.5))/7.0);
    let scale=vec2<f32>(-0.284,0.8);
    return DetailFrame(uv,scale*at.gx.yx,scale*at.gy.yx,at.up,-at.across);
}

fn tree_surface(mode: f32, base: vec3<f32>, at: DetailFrame, geo: vec3<f32>, eye: vec3<f32>) -> Detail {
    var out=Detail(base,vec3<f32>(0),1.0,0.64,0.51,0.5);
    if (botanical.params.w==0.0 || mode>1.0) { return out; }
    // Trunks are cylindrical and V already follows the varying circumference
    // of a branch. The leaf sheet shares its 4 by 2 chart with the cutout.
    let leaf=mode==1.0;
    var chart=at;
    if (family.x==6u) { chart=post_chart(at); }
    let d=sample_detail(botanical,pigment_xy,ormh,chart,eye,geo,!leaf);
    if (leaf) {
        let rib=smoothstep(0.73,0.88,d.height);
        let enamel=base*clamp(0.35+0.84*d.height+0.17*luminance(d.dye),0.58,1.16);
        let veins=sqrt(base)*mix(vec3<f32>(0.89,1.0,0.38),vec3<f32>(1.0,0.78,0.55),step(base.g,base.r));
        out=Detail(mix(enamel,veins,0.21*rib),d.slope*0.47,d.ao,d.rough,d.aux,d.height);
    } else {
        let bark=mix(base,d.dye*min(1.0,base.r*3.6),0.24);
        out=Detail(bark*(0.85+0.26*d.height),d.slope*0.49,mix(1.0,d.ao,0.58),d.rough,0.0,d.height);
    }
    return out;
}

@fragment
fn leaves_fs(input: PlantPixel,@builtin(front_facing) front: bool) -> ScenePixel {
    let p=input.pos;
    let geo=unit(select(-input.normal,input.normal,front || input.mode==1.0));
    let pixel=length(fwidth(p));
    let eye=frame.cam_pos.xyz-p;
    let v=unit(eye);
    // The material bind group moves the atlas sampler from 0 to 33.
    // Using the streamed map sampler here changes the mip at glancing
    // angles and leaves depth-only pixels along the edge of a spray.
    let texel=textureSample(botanical_atlas,height_repeat,input.uv);
    let at=aligned(input.uv,dpdx(input.uv),dpdy(input.uv),dpdx(p),dpdy(p));
    // Reverse-Z greater-equal admits a transparent fragment closer than the
    // stored opaque depth. The material pass must repeat the depth cutout.
    if (cut_leaf(input.mode,texel.a) || sight_line_cutaway(p,input.clip.xy,true)) { discard; }
    let leaf=input.mode==1.0;
    var pigment=input.pigment;
    var chip=vec3<f32>(0.0);
    var cavity=1.0;
    if (leaf) {
        pigment=leaf_paint(geo,pigment,texel.rgb,input.uv,pixel);
    } else if (input.mode==0.0) {
        pigment=oak_grain(pigment,texel.rgb,input.uv,pixel);
    } else if (input.mode==2.0) {
        let cut=cut_stone(p,geo,pigment,input.uv,pixel);
        pigment=cut.body;
        cavity=cut.cavity;
        chip=cut.tilt;
        if (bank(p.xz)>-0.55) { pigment*=0.61+0.39*smoothstep(4.61,4.96,p.y); }
    } else if (input.mode==3.0) {
        pigment*=0.96+0.28*(wash(p.xz*26.0+p.y*17.0)-0.5)*(1.0-smoothstep(0.011,0.05,pixel));
    }
    let d=tree_surface(input.mode,pigment,at,geo,eye);
    let wet=select(0.0,camera.film.x,input.mode<=2.0 && frame.biome.w<0.5 && !on_board(p));
    let rough=mix(d.rough,select(0.35,0.15,leaf),wet);
    let base=d.dye*(1.0-wet*select(0.32,0.12,leaf));
    let n=detail_normal(geo,d.slope+chip);
    let shade=grounding(input.clip.xy,p,geo,d.ao*cavity);
    let light=visibility(p,geo)*shade.y;
    let a=atmosphere();
    let sun=frame.sun_dir.xyz;
    let warm=direct(vec3<f32>(1.42,1.01,0.57),a);
    var diffuse=saturate(dot(n,sun));
    var trans=0.0;
    if (leaf) {
        let petal=base.r>base.g*1.14;
        let reserve=mix(0.29,select(0.58,0.68,petal),d.aux);
        diffuse=saturate((dot(n,sun)+0.46)/1.46)*(1.0-0.21*reserve);
        trans=crown_light(n,v,0.45-0.36*d.aux,reserve);
    }
    let indirect=ambient(a)*vec3<f32>(0.29,0.38,0.49)*(0.86+0.26*n.y)*shade.x;
    var lit=base*(indirect+warm*light*diffuse);
    let canopy=mix(0.18,1.0,light);
    lit+=warm*trans*canopy*vec3<f32>(1.0,0.82,0.4)*sqrt(base);
    if (input.mode<2.0) {
        lit+=highlights(base,n,v,rough,0.0,warm,light,fourth(1.0-saturate(dot(n,v))))*select(1.0,0.17,leaf);
        if (leaf) { lit+=warm*light*dew(at,n,v,wet)*2.6; }
    }
    if (input.mode==3.0) {
        let h=saturate(dot(n,unit(sun+v)));
        lit+=warm*light*gloss32(h)*fourth(fourth(h));
    }
    if (input.mode==4.0) { lit+=(0.06+frame.climate.w)*vec3<f32>(5.7,2.4,0.24); }
    return scene_pixel(lit,p,n,rough,0.0);
}
