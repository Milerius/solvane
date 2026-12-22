#ifndef HERO
float cutBoard(vec3 view,bool insideBoard){
    // Cut through raised scenery projecting across the board. Mode 7 carries
    // vertex-colored actors, which must keep their silhouettes in combat.
    float cover=1.;
    if(arena.w>0. && pos.y>arena.y-.63){
        if(inMask(pos.xz-arena.xz,4))discard;
        vec2 projected=pos.xz-arena.xz+view.xz*(arena.y-pos.y)/max(.1,view.y);
        bool parapet=u_fx_mode==17 && pos.y>arena.y+.55 &&
            (box(pos.xz-arena.xz)>6.4 || pos.y>arena.y+2.25);
        if(((u_fx_mode<17 && pos.y>arena.y+.04) || parapet) && inMask(projected,0)){
            cover=u_fx_mode<17 && insideBoard?1.-u_combat_fx.x:u_combat_fx.y;
            if(fract(52.982*fract(dot(gl_FragCoord.xy,vec2(.06711,.00584))))>=cover)discard;
        }
    }
    return cover;
}

vec3 emission(){
    float pulse=1.;
    if(u_fx_mode==2)pulse=1.45+.35*sin(u_time*1.8+pos.y*.66);
    // The island's warm window panes and street glass share one emissive
    // material. Keep forge, rune and crypt materials independently lit.
    bool glass=all(lessThan(abs(u_emissive-vec3(1.,.44,.07)),vec3(.002)));
    if(u_fx_mode==3 || (glass && u_fx_mode==0 && (pos.x<0. || pos.z>20.)))
        pulse=.09+climate.w*(2.06+.08*sin(u_time*3.2+pos.x));
    if(u_fx_mode==6)pulse=2.0+.28*sin(u_time*6.5+pos.y*5.);
    return u_emissive*pulse;
}

vec4 sceneryBase(){
    // Open a feathered window through scenery between camera and avatar.
    vec4 base=pigment*u_base_color;
    if(u_clearance<=0. && (u_fx_mode==7 || u_fx_mode>=16))return base;
    vec2 sight=sightLine(u_focus.xyz);
    if(u_clearance>0. && sight.x>.5)
        base.a=mix(1.,smoothstep(.58,5.,sight.y),u_clearance);
    else if(u_fx_mode==15){
        vec3 rel=pos-u_focus.xyz;
        float front=dot(rel.xz,u_sight.xz);
        float tread=min(3.36+.11,u_focus.y-.44+max(0.,-.48*rel.z));
        if(front>.04 && pos.y>max(tread,u_focus.y+.22)){
            float wall=.68*smoothstep(.10,.54,front)*smoothstep(1.75,2.35,rel.y);
            float dither=fract(52.982*fract(dot(gl_FragCoord.xy,vec2(.06711,.00584))));
            float keep=max(.35,min(1.-wall,smoothstep(.75,1.45,sight.y)));
            if(dither>=keep) discard;
        }
    }else if(u_fx_mode!=7 && u_fx_mode<16)cutaway(sight);
    return base;
}
#else
vec3 dyedAlbedo(out vec4 mask){
    mask=texture(u_dye_mask_tex,uv);
    vec3 tint=vec3(1.);
    for(int i=0;i<4;i++) tint+=mask[i]*(u_dyes[i]-1.);
    return texture(u_albedo_tex,uv).rgb*tint*u_tone;
}

vec3 mappedNormal(vec3 N){
    vec3 tRaw=v_tangent.xyz-N*dot(N,v_tangent.xyz);
    float tLen=dot(tRaw,tRaw);
    vec3 tFallback=normalize(cross(abs(N.y)>.95?vec3(1.,0.,0.):vec3(0.,1.,0.),N));
    vec3 T=tLen>1e-8?tRaw*inversesqrt(tLen):tFallback;
    vec3 B=cross(N,T)*v_tangent.w;
    vec3 relief=texture(u_normal_tex,uv).xyz;
    vec3 n=normalize(mat3(T,B,N)*vec3(relief.xy*2.-1.,relief.z));
    return gl_FrontFacing?n:-n;
}

float satinBand(vec3 halfDir, float hair, float light){
    float hTan=dot(normalize(v_tangent.xyz),halfDir);
    return hair*light*(1.-smoothstep(.10,.20,abs(hTan)));
}

#endif
vec3 celLight(vec3 sky, vec3 daylight, float x){
    float w=max(fwidth(x),.02);
    float stepLit=smoothstep(.36-w,.36+w,x);
    vec3 plum=mix(sky*.92,vec3(.29,.26,.41),.19);
    return mix(plum,sky*.49+daylight,stepLit*.54+.46*smoothstep(.06,.91,x));
}

vec3 inkAndGlow(vec3 lit, vec3 base, vec3 v, float metal,vec3 silhouette){
    // Use the unperturbed silhouette so normal-map relief never breaks the ink.
    float g=abs(dot(silhouette,v));
    float fw=max(fwidth(g),.002);
    float ink=1.-smoothstep(.14-fw,.22+fw,g);
    if(metal>.3) ink*=.7;
    if(any(greaterThan(u_emissive,vec3(0.)))) ink=0.;
    return mix(lit,vec3(.015,.014,.045),ink*.72)+u_emissive*(base+.35);
}

vec3 specular(vec3 lit,vec3 base,vec3 n,vec3 halfDir,float metal,float rough,float light,float ndl){
    float nh=max(dot(n,halfDir),0.);
    float a2=fourth(max(rough,.21));
    float d=nh*nh*(a2-1.)+1.;
    vec3 f0=mix(vec3(.036),base.rgb,metal);
    lit+=light*ndl*f0*min(6.,a2/(3.14159*d*d));
    return lit;
}

vec4 finishLight(vec3 lit,float alpha,vec3 n,float light,float dist,bool insideBoard){
    vec3 rgb=film(lit*.9);
    // Very fine sunlit grain breaks up the broad paving and turf facets.
    float grain=fract(52.982*fract(dot(gl_FragCoord.xy,vec2(.06711,.00584))));
    rgb+=(grain-.5)*.018;
    rgb=mix(rgb,vec3(.85,.95,1.),.045*max(0.,n.y)*(1.-light));
    if(!insideBoard){
        float beyond=max(0.,dist-u_cam_pos.w-1.8);
        float valley=1.-smoothstep(-6.,2.,pos.y);
        float mist=(1.-exp(-(.023+.068*hazeDensity)*beyond))*(.75+.25*valley);
        mist+=.36*smoothstep(2.,14.,-pos.y)*(1.-mist);
        rgb=mix(rgb,mistTint,mist);
    }
#ifndef HERO
    if(u_clearance<=0.)
#endif
        alpha=clamp(.6-pos.y*.1,0.,1.);
    return vec4(exteriorTint(rgb,insideBoard),alpha);
}

// Values shared between material sampling and the forward lighting pass.
struct Surface {
    vec4 base;
    vec3 geom;
    vec3 n;
    vec3 daylight;
    vec3 glint;
    float metal;
    float rough;
#ifdef HERO
    vec4 mask;
#else
    bool actor;
    bool exterior;
    float foliage;
    float wet;
    float cover;
#endif
};

void shade(Surface s,vec3 v,float dist,bool insideBoard,float pixel){
    float ndl=max(dot(s.n,sun),0.);
    float light=visibility(gl_FrontFacing?s.geom:-s.geom);
#ifndef HERO
    float glaze=s.exterior?rain*smoothstep(.57,.96,s.n.y)*(1.-.88*s.foliage):0.;
    s.base.rgb*=1.-glaze*.31;
    s.rough=mix(s.rough,.22,max(s.wet,glaze));
#endif
    vec3 sky=mix(vec3(.31,.185,.115),vec3(.29,.46,.71),s.n.y*.5+.5);
    sky=mix(sky,vec3(.13,.16,.32),biome.w)*skyLight;
#ifdef HERO
    vec3 lit=s.base.rgb*celLight(sky,s.daylight,ndl*light)*(1.-s.metal*.42);
#else
    if(s.exterior){
        float cavity=(1.-light)*(.34+.66*(1.-max(s.n.y,0.)));
        sky*=mix(vec3(1.),vec3(.56,.72,.92),cavity);
    }
    vec3 diffuse=s.actor?celLight(sky,s.daylight,ndl*light):sky+light*ndl*s.daylight;
    vec3 lit=s.base.rgb*diffuse*(1.-s.metal*.42);
#endif
    vec3 halfDir=normalize(v+sun);
    lit=specular(lit,s.base.rgb,s.n,halfDir,s.metal,s.rough,light,ndl)+s.daylight*light*s.glint;
    float rim=fourth(1.-clamp(dot(s.n,v),0.,1.));
    float back=smoothstep(-.4,.74,dot(-v,sun));
    lit+=s.daylight*light*rim*(.06+.27*back)*(.35+.65*ndl);
#ifdef HERO
    lit+=vec3(1.,.62,.16)*rim*light*(.05+.28*ndl);
    lit+=.22*satinBand(halfDir,s.mask.g,light)*s.daylight;
#else
    if(glaze>0.){
        vec3 R=reflect(-v,s.n);
        float a=max(0.,dot(R,sun));
        float a3=a*a*a,a12=fourth(a3);
        lit+=glaze*(skyLight*vec3(.35,.52,.79)*(.045+.39*rim)
            +s.daylight*light*fourth(a12)*a3*a3
            +vec3(.21,.31,.4)*dropRings(pixel));
    }
    if(!s.actor)lit+=skyLight*vec3(1.,.86,.57)*rim*(.03+.16*light)*(1.2-s.rough);
    lit+=s.foliage*rim*light*vec3(.22,.13,.025)*(.5+.5*ndl);
#endif
    lit+=lampLight(s.base.rgb,s.n,reflect(-v,s.n)*max(.0,1.-s.rough*.62));
#ifdef HERO
    lit+=s.base.rgb*vec3(.15,.095,.055)*(.4+.6*max(dot(s.n,v),0.))*(1.-s.metal*.65);
    lit=inkAndGlow(lit,s.base.rgb,v,s.metal,normalize(geoNorm))+u_flash*vec3(3.2,1.3,.52);
    if(u_plant_focus.w>0.)cutaway(sightLine(u_plant_focus.xyz));
#else
    if(s.actor){
        lit+=vec3(1.,.62,.16)*rim*light*(.05+.28*ndl);
        lit+=s.base.rgb*vec3(.15,.095,.055)*(.4+.6*max(dot(s.n,v),0.))*(1.-s.metal*.65);
        lit=inkAndGlow(lit,s.base.rgb,v,s.metal,s.geom);
    }else lit+=emission();
    if(u_fx_mode==18)lit+=vec3(.18,1.18,.92)*(u_focus.w+rim);
    lit*=mix(.30,1.,s.cover);
#endif
    color=finishLight(lit,s.base.a,s.n,light,dist,insideBoard);
#ifdef HERO
    // The isolated turntable uses coverage alpha instead of water depth.
    if(u_plant_focus.w<0.)color.a=1.;
#endif
}
