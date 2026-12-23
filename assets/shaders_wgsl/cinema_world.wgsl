fn world_hole(input: WorldPixel) -> bool {
    let finish=surfaces[input.id].finish;
    return (finish.w<=0.0 && scenery_cutaway(input.pos,input.clip.xy,finish.z)) || arena_cut(input.pos,input.clip.xy,finish.z);
}

@fragment
fn ground_depth(input: WorldPixel) {
    let area = cross(dpdx(input.pos),dpdy(input.pos));
    if (world_hole(input)) { discard; }
    if (surfaces[input.id].finish.z==10.0) {
        let v = unit(frame.cam_pos.xyz-input.pos);
        if (leaf_gap(tree_space(input.pos),unit(input.normal),v,area)) { discard; }
    }
}

fn stone_normal(stone: Stone, geo: vec3<f32>, p: vec3<f32>, pixel: f32, rain: f32) -> vec3<f32> {
    let n=unit(geo+stone.slope-geo*dot(geo,stone.slope));
    if (stone.coverage<=0.0) { return n; }
    var water=vec3<f32>(0,1,0);
    let delta=p-frame.cam_pos.xyz;
    let d2=dot(delta,delta);
    if (rain>0.0 && d2<1225.0 && camera.wind.w>0.0) {
        let q=p.xz;
        let h=drop_rings(q,pixel,rain);
        let x=drop_rings(q+vec2<f32>(0.012,0.0),pixel,rain);
        let y=drop_rings(q+vec2<f32>(0.0,0.012),pixel,rain);
        water+=vec3<f32>(h-x,0,h-y)*0.13*(1.0-smoothstep(729.0,1225.0,d2));
    }
    return unit(mix(n,water,stone.coverage));
}

// Gilded bronze on Awakening_Dais. The cast boss and its three annuli are
// flat in the GLB. Fold the local plane into sixteen rays around the pin.
fn tooling(q: vec2<f32>, width: f32) -> f32 {
    let r=length(q);
    let a=abs(q);
    let b=vec2<f32>(max(a.x,a.y),min(a.x,a.y));
    let edge=min(b.y,(b.x-b.y)*0.707107);
    let mid=abs(dot(b,vec2<f32>(0.382683,-0.92388)));
    let petal=min(edge,mid*1.35);
    let tip=abs(petal-0.128*(0.745-r));
    let spoke=max(max(tip,0.31-r),r-0.745);
    let ring=min(abs(r-0.195),min(abs(r-0.28),min(abs(r-0.763),abs(r-0.807))));
    let seam=min(abs(r-1.70),min(abs(r-1.826),min(abs(r-5.984),abs(r-7.797))));
    let groove=min(spoke,min(ring,seam));
    return 1.0-smoothstep(0.002,0.013+width,groove);
}

fn bronze(stone: Stone,p: vec3<f32>,dx: vec3<f32>,dy: vec3<f32>) -> Stone {
    let q=p.xz-vec2<f32>(-64,42);
    let pixel=max(length(dx),length(dy));
    let detail=1.0-smoothstep(0.006,0.025,pixel);
    let h=tooling(q,pixel);
    let x=tooling(q+vec2<f32>(0.003,0.0),pixel);
    let y=tooling(q+vec2<f32>(0.0,0.003),pixel);
    let grain=textureSampleGrad(terrain_normal_ao,height_repeat,0.01+0.48*fract(q*0.84),dx.xz*0.403,dy.xz*0.403);
    let scratches=wave(630.0*length(q)+grain.r*11.0)*(1.0-smoothstep(0.002,0.008,pixel));
    let patina=0.8*detail*h;
    let tint=stone.pigment*(0.94+0.055*scratches+0.12*grain.b);
    let slope=detail*(1.9*vec2<f32>(x-h,y-h)+0.29*(grain.xy-0.5));
    let rough=clamp(stone.rough+0.22*patina+0.035*scratches,0.22,0.65);
    return Stone(mix(tint,vec3<f32>(0.052,0.046,0.026),patina),
        vec3<f32>(slope.x,0.0,slope.y),1.0-0.44*patina,rough,stone.metal,0.0);
}

fn shade_world(input: WorldPixel, front: bool) -> ScenePixel {
    let p=input.pos;
    let dx=dpdx(p);
    let dy=dpdy(p);
    let pixel=length(fwidth(p));
    let s=surfaces[input.id];
    let mode=s.finish.z;
    let geo=unit(select(-input.normal,input.normal,front || mode==10.0));
    let glow=s.emission_zone.xyz;
    let detailed=!on_board(p) || frame.combat_fx.z<1.5;
    let exterior=(mode==0.0 || mode==8.0 || mode==9.0 || mode==10.0) &&
        frame.biome.w<0.5 && all(glow==vec3<f32>(0.0)) && detailed;
    let a=atmosphere();
    let v=unit(frame.cam_pos.xyz-p);
    var key=daylight(a);
    if (mode==10.0 && leaf_gap(tree_space(p),geo,v,cross(dx,dy))) { discard; }
    let dye=input.pigment*s.color.rgb;
    var material=Stone(dye,vec3<f32>(0),1.0,s.finish.x,s.finish.y,0.0);
    let foliage=smoothstep(0.018,0.13,dye.g-max(dye.r,dye.b));
    if (detailed && (mode==23.0 || (mode==17.0 && s.finish.y<0.3))) {
        let relief=pavement(p,geo,dx,dy,dye,s.finish,front,pixel);
        material=blend_stone(material,relief,stone_weight(dye,mode));
    }
    let axes=face_axes(geo);
    let at=detail_plane(p,dx,dy,axes[0],axes[1]);
    let wet_film=select(0.0,camera.film.x,exterior);
    if (family.x>=4u && family.x<=8u && all(glow==vec3<f32>(0.0)) && !on_board(p)) {
        if (family.x<=6u) {
            material=elevation(material,p,dx,dy,geo,at);
        } else {
            material=woody(material,at,geo,frame.cam_pos.xyz-p);
        }
        let film=wet_film*(0.34+0.66*saturate(geo.y+0.22));
        material.pigment*=1.0-0.27*film;
        material.rough=mix(material.rough,0.17,film);
    }
    if (exterior) {
        let flecks=mix(vec3<f32>(0.77,0.83,0.92),vec3<f32>(1.09,1.06,1.01),canopy(p.xz));
        key*=mix(vec3<f32>(1),flecks,smoothstep(0.55,0.78,geo.y));
        if (mode==8.0 || mode==9.0) {
            material=pavement(p,geo,dx,dy,dye,s.finish,front,pixel);
            let uv=p.xz*0.052+vec2<f32>(0.006,-0.003)*frame.u_time.z;
            key*=1.0-0.14*textureSampleGrad(cloud_mist,height_repeat,uv,dx.xz*0.052,dy.xz*0.052).a;
        } else if (s.finish.y>0.5 && camera.wind.z>0.5 && abs(p.y-8.0)<0.005 && geo.y>0.98) {
            material=bronze(material,p,dx,dy);
        }
        if (mode==0.0 && s.finish.y<0.25) { material.pigment=chisel(p,material.pigment,pixel); }
        if (mode==10.0) { material.pigment=leaf_wash(p,geo,cross(dx,dy),material.pigment,pixel); }
        if (mode!=9.0) {
            let wet=wetness(p,geo.y);
            material.pigment*=mix(vec3<f32>(1),vec3<f32>(0.49,0.58,0.53),wet);
            material.rough=mix(material.rough,0.22,wet);
        }
    }
    let n=stone_normal(material,geo,p,max(length(dx),length(dy)),a.rain);
    let shade=grounding(input.clip.xy,p,geo,material.ao);
    let light=visibility(p,geo)*shade.y;
    let base=material.pigment;
    let rim=fourth(1.0-saturate(dot(n,v)));
    let ndl=saturate(dot(n,frame.sun_dir.xyz));
    let contact=select(0.0,(1.0-light)*(1.0-0.66*max(n.y,0.0)),exterior);
    let sky=hemisphere(n,a)*mix(vec3<f32>(1),vec3<f32>(0.56,0.72,0.92),contact);
    let leaves=mode==10.0;
    let bounce=select(0.0,crown_light(n,v,0.24,0.43),leaves);
    let key_energy=select(ndl,saturate((dot(n,frame.sun_dir.xyz)+0.32)/1.46),leaves);
    var lit=base*(sky*shade.x+light*key_energy*key)*(1.0-material.metal*0.42);
    lit+=sqrt(base)*key*(0.19+0.81*light)*bounce*vec3<f32>(1.0,0.78,0.42);
    lit+=highlights(base,n,v,material.rough,material.metal,key,light,rim)*select(1.0,0.22,leaves);
    if (leaves) { lit+=key*light*dew(at,n,v,wet_film); }
    if (material.metal>0.3) {
        let env=hemisphere(reflect(-v,n),a);
        lit+=env*mix(base,vec3<f32>(1),rim)*material.metal*(1.0-0.62*material.rough);
    }
    lit+=ambient(a)*vec3<f32>(1,0.86,0.57)*rim*(0.03+0.16*light)*(1.2-material.rough);
    lit+=foliage*rim*light*vec3<f32>(0.22,0.13,0.025)*(0.5+0.5*ndl);
    // Specular lamp images on pooled pixels belong exclusively to the resolve.
    let reflection=reflect(-v,n)*(1.0-material.rough*0.62)*(1.0-material.coverage);
    lit+=lamp_light(p,base,n,reflection);
    lit+=emission(p,mode,glow)*select(1.0,2.4,mode==2.0 || mode==3.0 || mode==6.0);
    lit=finish_architecture(lit,p,base,n,v,mode);
    if (mode==18.0) { lit+=vec3<f32>(0.18,1.18,0.92)*(1.12+0.35*wave(4.0*frame.u_time.x)+rim); }
    return scene_pixel(lit,p,n,material.rough,material.coverage);
}

@fragment
fn stone_fs(input: WorldPixel,@builtin(front_facing) front: bool) -> ScenePixel {
    return shade_world(input,front);
}

@fragment
fn crown_fs(input: WorldPixel,@builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    let shaded=shade_world(input,front);
    let alpha=crown_alpha(input.pos,surfaces[input.id].finish.w);
    return vec4<f32>(shaded.hdr.rgb*alpha,alpha);
}
