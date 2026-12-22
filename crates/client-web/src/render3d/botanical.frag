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
void main(){
    vec3 n=normalize(normal),view=camera[0].xyz-pos;
    float dist=length(view);
    vec3 base=tint;
    vec2 gx=dFdx(uv),gy=dFdy(uv);
    vec3 dx=dFdx(pos),dy=dFdy(pos);
    vec4 xy,d;
    mat2x3 axes;
    bool micro=material<2 && textureSize(pbr,0).z==18;
    vec3 geo=n;
    if(micro){
        axes=detailBasis(gx,gy,dx,dy);
        vec2 ray=detailOffset(6+material,axes,view,n);
        micro=detailPair(6+material,uv,gx,gy,ray,xy,d);
        if(micro)n=tilt(n,xy.rg,axes);
    }
    float facing=dot(n,sun),diffuse=max(0.,facing),transmission=0.;
    if(material==1){
        vec4 albedo=texture(leaves,uv);
        if(albedo.a<.45)discard;
        base*=linear22(albedo.rgb);
        diffuse=clamp((facing+.35)/1.35,0.,1.);
        float back=clamp(dot(-sun,view)/dist,0.,1.);
        transmission=back*back*back*.42;
        if(micro){
            vec3 vein=sqrt(base)*(base.r>base.g?vec3(1.,.78,.55):vec3(.89,1.,.38));
            base=mix(base*(.41+.84*d.a),vein,.46*smoothstep(.73,.88,d.a));
            transmission+=(.21+.48*d.b)*max(0.,-facing)*(.4+.6*back);
        }
    }else if(material<=2){
        vec3 detail=texture(bark,uv).rgb;
        float moss=smoothstep(.03,.24,detail.g-detail.r+.14*n.y);
        base*=mix(vec3(1.),vec3(.67,1.09,.61),moss);
        if(material==0){
            vec3 s=sqrt(detail);
            base*=detail*s*(.10344809+.99473414*sqrt(s)-.09818223*s)*2.2;
            if(micro)base=mix(base,detailDye(6,xy),.79)*(.62+.67*d.a);
        }else base*=.61+.77*detail.g;
        if(material==2 && pos.y<4.96 && bank(pos.xz)>-.55)base*=.61+.39*smoothstep(4.61,4.96,pos.y);
    }
    if(sight.w>.65){
        float radius=length(sight.xyz);
        if(radius<1.4 && fract(dot(gl_FragCoord.xy,vec2(.61,.37)))>smoothstep(.61,1.4,radius))discard;
    }
    if(micro)base*=(.73+.27*d.r)*(1.-rain*(material==0?.32:.12));
    float light=visibility(geo);
    vec3 lit=base*(skyLight*vec3(.29,.38,.49)*(.86+.26*n.y)+dayLight*light*diffuse);
    if(material==1)lit+=skyLight*transmission*(.31+.69*light)*vec3(1.,.61,.24)*sqrt(base);
    if(micro){
        float h=fourth(max(0.,dot(n,normalize(sun+view/dist))));
        float wet=rain*(1.-d.g);
        lit+=dayLight*light*fourth(h*h)*(.035+wet*wet*1.3);
        if(material==1)lit+=dayLight*light*2.6*dew(uv,gx,gy,axes,n,view/dist);
    }
    if(material==3){
        float h=fourth(max(0.,dot(n,normalize(sun+view/dist))));
        lit+=dayLight*light*fourth(h*h*h);
    }
    if(material==4)lit+=(.12+climate.w)*vec3(1.86,.56,.056);
    vec3 rgb=film(lit);
    float haze=1.-exp(-(.023+.068*hazeDensity)*max(0.,dist-camera[0].w-1.8));
    // Plants never stand on the board. Dim them like the ground around it.
    rgb=mix(rgb,mistTint,haze)*mix(vec3(1.),vec3(.50,.50,.52),u_combat_fx.x);
    color=vec4(rgb,clamp(.6-pos.y*.1,0.,1.));
}
