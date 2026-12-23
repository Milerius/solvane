#ifndef HERO
vec3 emission(){
    if(FX==26)return vec3(0.);
    float pulse=1.;
    if(FX==2)pulse=1.45+.35*sin(u_time*1.8+pos.y*.66);
    // The island's warm window panes and street glass share one emissive
    // material. Keep forge, rune and crypt materials independently lit.
    bool glass=all(lessThan(abs(u_emissive-vec3(1.,.44,.07)),vec3(.002)));
    if(FX==3 || (glass && FX==0 && (pos.x<0. || pos.z>20.)))
        pulse=.09+climate.w*(2.06+.08*sin(u_time*3.2+pos.x));
    if(FX==6)pulse=2.+.28*sin(u_time*6.5+pos.y*5.);
    if(FX==6 && climate.w>1.5)return fireColor(pos.z)*pulse;
    return u_emissive*pulse;
}

vec4 sceneryBase(){
    // Open a feathered window through scenery between camera and avatar.
    vec4 base=pigment*u_base_color;
    if(u_clearance<=0. && (FX==7 || FX>=16))return base;
    vec2 sight=sightLine(u_focus.xyz);
    if(u_clearance>0. && sight.x>.5)
        base.a=mix(1.,rise(.58,5.,sight.y),u_clearance);
    else if(FX==15){
        vec3 rel=pos-u_focus.xyz;
        float front=dot(rel.xz,u_sight.xz),tread=min(3.36+.11,u_focus.y-.44+max(0.,-.48*rel.z));
        if(front>.04 && pos.y>max(tread,u_focus.y+.22)){
            float wall=.68*rise(.1,.54,front)*rise(1.75,2.35,rel.y),
                  dither=interleavedGradient(gl_FragCoord.xy);
            float keep=max(.35,min(1.-wall,rise(.75,1.45,sight.y)));
            if(dither>=keep) discard;
        }
    }else if(FX!=7 && FX<16 && arena.w==0. && climate.w<1.5)cutaway(sight);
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
    vec3 tFallback=normalize(cross(abs(N.y)>.95?vec3(1.,0.,0.):vec3(0.,1.,0.),N)),
         T=tLen>1e-8?tRaw*inversesqrt(tLen):tFallback;
    vec3 B=cross(N,T)*v_tangent.w,relief=texture(u_normal_tex,uv).xyz;
    vec3 n=normalize(mat3(T,B,N)*vec3(relief.xy*2.-1.,relief.z));
    return gl_FrontFacing?n:-n;
}

float satinBand(vec3 halfDir,float hair,float light){
    float hTan=dot(normalize(v_tangent.xyz),halfDir);
    return hair*light*fall(.1,.2,abs(hTan));
}

#endif
vec3 celLight(vec3 sky,vec3 key,float x){
    float w=max(fwidth(x),.02),stepLit=rise(.36-w,.36+w,x);
    vec3 plum=mix(sky*.92,vec3(.29,.26,.41),.19);
    return mix(plum,sky*.49+key,stepLit*.54+.46*rise(.06,.91,x));
}

vec3 inkAndGlow(vec3 lit,vec3 base,vec3 v,float metal,vec3 silhouette){
    // Use the unperturbed silhouette so normal-map relief never breaks the ink.
    float g=abs(dot(silhouette,v)),fw=max(fwidth(g),.002);
    float ink=fall(.14-fw,.22+fw,g);
    if(metal>.3) ink*=.7;
    if(any(greaterThan(u_emissive,vec3(0.)))) ink=0.;
    return mix(lit,vec3(.015,.014,.045),ink*.72)+u_emissive*(base+.35);
}

vec3 specular(vec3 lit,vec3 base,vec3 n,vec3 halfDir,float metal,float rough,float light,float ndl){
    float nh=max(dot(n,halfDir),0.),a2=fourth(max(rough,.21));
    float d=nh*nh*(a2-1.)+1.;
    vec3 f0=mix(vec3(.036),base.rgb,metal);
    lit+=light*ndl*f0*min(6.,a2/(3.14159*d*d));
    return lit;
}

vec4 finishLight(vec3 lit,float alpha,vec3 n,float light,float dist,bool onBoard){
    vec3 rgb=film(lit*.9);
    // Very fine sunlit grain breaks up the broad paving and turf facets.
    float grain=interleavedGradient(gl_FragCoord.xy);
    rgb+=(grain-.5)*.018;
    rgb=mix(rgb,vec3(.85,.95,1.),.045*max(0.,n.y)*(1.-light));
    if(!onBoard){
        float beyond=max(0.,dist-u_cam_pos.w-1.8),valley=fall(-6.,2.,pos.y);
        float mist=(1.-exp(-(.023+.068*hazeDensity)*beyond))*(.75+.25*valley);
        mist+=.36*rise(2.,14.,-pos.y)*(1.-mist);
        rgb=mix(rgb,mistTint,mist);
    }
#ifndef HERO
    if(u_clearance<=0.)
#endif
        alpha=clamp(.6-pos.y*.1,0.,1.);
    return vec4(exteriorTint(rgb,onBoard),alpha);
}

// Values shared between material sampling and the forward lighting pass.
struct Surface {
    vec4 base;
    vec3 geom;
    vec3 n;
    vec3 key;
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

void shade(Surface s,vec3 v,float dist,bool onBoard,float px){
    float ndl=max(dot(s.n,sun),0.),light=visibility(gl_FrontFacing?s.geom:-s.geom);
#ifndef HERO
    float glaze=s.exterior?rain*rise(.57,.96,s.n.y)*(1.-.88*s.foliage):0.;
    s.base.rgb*=1.-glaze*.31;
    s.rough=mix(s.rough,.22,max(s.wet,glaze));
#endif
    vec3 base=s.base.rgb;
    vec3 sky=mix(vec3(.31,.185,.115),vec3(.29,.46,.71),s.n.y*.5+.5);
    sky=mix(sky,vec3(.13,.16,.32),biome.w)*skyLight;
#ifdef HERO
    vec3 lit=base*celLight(sky,s.key,ndl*light)*(1.-s.metal*.42);
#else
    if(s.exterior){
        float cavity=(1.-light)*(.34+.66*(1.-max(s.n.y,0.)));
        sky*=mix(vec3(1.),vec3(.56,.72,.92),cavity);
    }
    vec3 diffuse=s.actor?celLight(sky,s.key,ndl*light):sky+light*ndl*s.key,
         lit=base*diffuse*(1.-s.metal*.42);
    if(FX==10){
        float sss=sat(dot(-sun,v)),thin=sat(.44-.56*dot(s.n,sun));
        lit+=sqrt(base)*s.key*(.21+.79*light)*thin*(.09+.46*sss*sss)*vec3(1.,.74,.34);
    }
#endif
    vec3 halfDir=normalize(v+sun);
    lit=specular(lit,base,s.n,halfDir,s.metal,s.rough,light,ndl)+s.key*light*s.glint;
    float rim=fourth(1.-sat(dot(s.n,v))),back=rise(-.4,.74,dot(-v,sun));
    lit+=s.key*light*rim*(.06+.27*back)*(.35+.65*ndl);
#ifdef HERO
    lit+=vec3(1.,.62,.16)*rim*light*(.05+.28*ndl);
    lit+=.22*satinBand(halfDir,s.mask.g,light)*s.key;
#else
    if(glaze>0.){
        vec3 R=reflect(-v,s.n);
        float a=max(0.,dot(R,sun)),a3=a*a*a,a12=fourth(a3);
        lit+=glaze*(skyLight*vec3(.35,.52,.79)*(.045+.39*rim)
            +s.key*light*fourth(a12)*a3*a3
            +vec3(.21,.31,.4)*dropRings(px));
    }
    if(!s.actor)lit+=skyLight*vec3(1.,.86,.57)*rim*(.03+.16*light)*(1.2-s.rough);
    lit+=s.foliage*rim*light*vec3(.22,.13,.025)*(.5+.5*ndl);
#endif
    lit+=lampLight(base,s.n,reflect(-v,s.n)*max(.0,1.-s.rough*.62));
#ifdef HERO
    lit+=base*vec3(.15,.095,.055)*(.4+.6*max(dot(s.n,v),0.))*(1.-s.metal*.65);
    lit=inkAndGlow(lit,base,v,s.metal,normalize(geoNorm))+u_flash*vec3(3.2,1.3,.52);
    if(u_plant_focus.w>0.)cutaway(sightLine(u_plant_focus.xyz));
#else
    if(s.actor){
        lit+=vec3(1.,.62,.16)*rim*light*(.05+.28*ndl);
        lit+=base*vec3(.15,.095,.055)*(.4+.6*max(dot(s.n,v),0.))*(1.-s.metal*.65);
        lit=inkAndGlow(lit,base,v,s.metal,s.geom);
    }else lit+=emission();
    lit=coastLight(lit,base,s.n,v,onBoard);
    lit*=mix(.3,1.,s.cover);
    if(FX==26)lit*=.28;
    if(FX==18)lit+=vec3(.18,1.18,.92)*(u_focus.w+rim);
#endif
    color=finishLight(lit,s.base.a,s.n,light,dist,onBoard);
#ifdef HERO
    // The isolated turntable uses coverage alpha instead of water depth.
    if(u_plant_focus.w<0.)color.a=1.;
#endif
}
