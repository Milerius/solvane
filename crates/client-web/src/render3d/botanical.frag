#version 300 es
precision highp float;
precision highp sampler2DShadow;
in vec3 pos,normal,sunCoord,tint;
in vec2 uv;
uniform vec4 camera[2],u_combat_fx;
in vec4 sight;
uniform highp int material;
uniform highp sampler2D leaves,bark;
uniform sampler2DShadow u_shadow;
uniform mat4 u_light;
out vec4 color;
#include "visibility.glsl"
#include "detail.glsl"
#include "shore.glsl"
// Two oblique charts break up the masses with paired, pointed leaf strokes.
// Seed from the undeformed position so the pigment follows the wind.
float brushwork(vec3 p,float px){
    vec2 q=vec2(p.x+.76*p.z,p.z-.72*p.x)+vec2(.42,1.12)*p.y,
         r=vec2(p.z-.28*p.x,p.x+.33*p.z)+vec2(-.82,.56)*p.y;
    float large=stroke(q*3.81,px*4.8)*fall(.031,.103,px),
          small=stroke(r*6.97,px*7.6)*fall(.014,.064,px);
    return large+.79*small;
}

// A foliage chart carries its own hue and a baked light-access gradient.
// Keep the broad ellipsoid normals through cutouts and the final leaf detail.
vec3 leafPaint(vec3 n,vec3 ink,vec3 leaf,float px){
    vec3 source=linear22(leaf),p=vec3(uv.x*12.7,uv.y*7.9,0.)+.91*n;
    vec2 q=p.xz+vec2(.53,1.12)*p.y;
    float close=fall(.021,.11,px),brush=.63*wash(q*2.7)+.37*mix(.5,wash(q*9.4),close);
    if(uv.y>.5 || uv.x>.75){
        return source*ink*vec3(.88,.93,.97)*(.86+.31*brush);
    }
    float dots=brushwork(p,px),light=.45*n.y+.29*dot(n,sun);
    float access=rise(.05,.92,ink.g),sky=rise(-.42,1.53,light+.52*access+.61*(brush-.5)+.33*dots);
    bool petal=uv.x<.25;
    vec3 cool=petal?vec3(.335,.082,.151):vec3(.014,.113,.095),
         gold=petal?vec3(1.,.601,.544):vec3(.375,.507,.112);
    vec3 canopy=mix(cool,gold,sky*sky)*(.68+.62*brush),tint=vec3(.49,.42,.54)+.61*ink;
    float veins=mix(.58,1.22,sat(.79*source.g+.38*brush));
    return mix(canopy,source,.23)*tint*veins*clamp(.93+.74*dots,.44,1.56);
}

vec3 oakGrain(vec3 ink,vec3 detail,float px){
    float fine=fall(.006,.029,px),phase=157.07963*uv.x+2.7*sin(4.7*uv.y+18.84956*uv.x)+2.4*detail.g;
    float grain=1.+fine*(.137*sin(phase)+.059*sin(phase*3.+detail.r));
    vec3 base=ink;
    vec3 s=sqrt(detail);
    base*=detail*s*(.10344809+.99473414*sqrt(s)-.09818223*s)*2.2;
    float oak=rise(.13,.32,ink.r-ink.b);
    return mix(base,ink*vec3(.53,.245,.088),.17+.43*oak)*grain;
}

vec3 cutStone(vec3 p,inout vec3 n,vec3 ink,float px){
    // Use all three planes for mottled lichen. Lay the bedding along the
    // quarry cut in local metres so the clefts turn with each instance.
    float top=wash(2.6*p.xz),local=.41*top+.32*wash(p.xy*3.1)+.27*wash(p.zy*3.7);
    float grain=.47*wash(p.xy*12.7)+.53*wash(p.zy*11.1+p.x*4.73),fine=fall(.012,.052,px);
    float dust=.5*wash(p.xz*36.7+p.y*17.1)+.5*wash(p.xy*41.7-p.z*29.31),grit=fine*(dust-.5);
    float dip=-uv.y+.097*local+.029*grain+.016*grit,ledge=sin(30.3*dip+1.53*sin(9.7*dip));
    float split=sin(77.*dip+grain*3.4)*fine,seam=rise(.69,1.,ledge+.28*split)*(.4+.6*top);
    float joint=uv.x+.41*dip+.12*grain+.073*grit,lip=wash(vec2(joint*4.63,2.1*dip+local))-.46;
    float crack=fall(0.,.037+px*2.1,abs(lip)),cut=crack*rise(.26,.64,top)*fine;
    float ao=(1.-.31*seam-.37*cut)*(.65+.35*rise(-.02,.21,dip));
    vec3 surface=ink*vec3(1.11,1.053,.963)*(.67+.29*local+.27*grain+.46*grit);
    float growth=rise(.14,.77,n.y)*rise(.34,.74,local+.3*grain+.16*grit);
    vec3 moss=mix(vec3(.034,.092,.056),vec3(.161,.263,.069),grain+.32*grit),
         blade=mix(surface,moss,growth*.93);
    vec3 relief=vec3(.18*(grain-.5)-.22*cut,.11*ledge+.09*split,.21*grit);
    n=normalize(n+relief-n*dot(n,relief));
    return blade*ao;
}

void main(){
    vec3 n=normalize(normal),view=camera[0].xyz-pos;
    float dist=length(view);
    vec3 base=tint;
    float px=length(fwidth(pos));
    vec2 gx=dFdx(uv),gy=dFdy(uv);
    vec3 dx=dFdx(pos),dy=dFdy(pos);
    vec4 xy,d;
    mat2x3 axes;
    bool micro=material<2 && textureSize(pbr,0).z==18;
    vec3 geo=n;
    if(micro){
        axes=basisUV(gx,gy,dx,dy);
        vec2 ray=parallax(6+material,axes,view,n);
        micro=maps(6+material,uv,gx,gy,ray,xy,d);
        if(micro)n=normalize(mix(geo,tilt(n,xy.rg,axes),material==1?.47:.49));
    }
    float facing=dot(n,sun),diffuse=max(0.,facing),sss=0.;
    if(material==1){
        vec4 albedo=texture(leaves,uv);
        if(albedo.a<.45)discard;
        base=leafPaint(geo,tint,albedo.rgb,px);
        diffuse=sat((facing+.46)/1.46);
        float back=sat(dot(-sun,view)/dist);
        sss=sat(.47-.53*facing)*(.085+.62*back*back*back);
        if(micro){
            vec3 vein=sqrt(base)*(base.r>base.g?vec3(1.,.78,.55):vec3(.89,1.,.38));
            base=mix(base*(.41+.84*d.a),vein,.21*rise(.73,.88,d.a));
            sss+=(.1+.23*d.b)*max(0.,-facing)*(.4+.6*back);
        }
    }else if(material==0){
        base=oakGrain(tint,texture(bark,uv).rgb,px);
        if(micro)base=mix(base,dyeRGB(6,xy)*min(1.,base.r*3.6),.24)*(.85+.26*d.a);
    }else if(material==2){
        base=cutStone(pos,n,tint,px);
        diffuse=max(0.,dot(n,sun));
        if(pos.y<4.96 && bank(pos.xz)>-.55)base*=.61+.39*rise(4.61,4.96,pos.y);
    }else if(material==3){
        base*=.96+.28*(wash(pos.xz*26.+pos.y*17.)-.5)*fall(.011,.05,px);
    }
    if(sight.w>.65){
        float radius=length(sight.xyz);
        if(radius<1.4 && fract(dot(gl_FragCoord.xy,vec2(.61,.37)))>rise(.61,1.4,radius))discard;
    }
    if(micro)base*=(.73+.27*d.r)*(1.-rain*(material==0?.32:.12));
    float light=visibility(geo);
    vec3 lit=base*(skyLight*vec3(.29,.38,.49)*(.86+.26*n.y)+dayLight*light*diffuse);
    if(material==1)lit+=dayLight*sss*(.31+.69*light)*vec3(1.,.82,.42)*sqrt(base);
    if(micro || material==3){
        float h=fourth(max(0.,dot(n,normalize(sun+view/dist))));
        if(micro){
            float wet=rain*(1.-d.g);
            lit+=dayLight*light*fourth(h*h)*(.035+wet*wet*1.3);
            if(material==1)lit+=dayLight*light*2.6*dew(uv,gx,gy,axes,n,view/dist);
        }else lit+=dayLight*light*fourth(h*h*h);
    }
    if(material==4)lit+=(.12+climate.w)*vec3(1.86,.56,.056);
    vec3 rgb=film(lit);
    float haze=1.-exp(-(.023+.068*hazeDensity)*max(0.,dist-camera[0].w-1.8));
    // Plants never stand on the board. Dim them like the ground around it.
    rgb=mix(rgb,mistTint,haze)*mix(vec3(1.),vec3(.5,.5,.52),u_combat_fx.x);
    color=vec4(rgb,sat(.6-pos.y*.1));
}
