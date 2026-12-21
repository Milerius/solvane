#version 300 es
precision highp float;
precision highp sampler2DShadow;
in vec3 pos,normal,sunCoord,tint;
in vec2 uv;
uniform vec3 eye,focus;
uniform highp int material;
uniform highp sampler2D leaves,bark;
uniform sampler2DShadow u_shadow;
uniform mat4 u_light;
out vec4 color;
const vec3 sun=normalize(vec3(-.46,.93,.58));
#include "visibility.glsl"
#include "shore.glsl"
void main(){
    vec3 n=normalize(normal),v=normalize(eye-pos);
    vec3 base=tint;
    float diffuse=max(0.,dot(n,sun)),transmission=0.;
    if(material==1){
        vec4 albedo=texture(leaves,uv);
        if(albedo.a<.45)discard;
        base*=pow(albedo.rgb,vec3(2.2));
        diffuse=clamp((dot(n,sun)+.35)/1.35,0.,1.);
        transmission=pow(clamp(dot(-sun,v),0.,1.),3.)*.42;
    }else if(material<=2){
        vec3 detail=texture(bark,uv).rgb;
        float moss=smoothstep(.03,.24,detail.g-detail.r+.14*n.y);
        base*=mix(vec3(1.),vec3(.67,1.09,.61),moss);
        base*=material==0?pow(detail,vec3(1.7))*2.2:vec3(.61+.77*detail.g);
        if(material==2 && pos.y<4.96 && bank(pos.xz)>-.55)base*=.61+.39*smoothstep(4.61,4.96,pos.y);
    }
    vec3 axis=normalize(eye-focus);
    float along=dot(pos-focus,axis);
    float radius=length(pos-focus-along*axis);
    if(along>.65 && radius<1.4 && fract(dot(gl_FragCoord.xy,vec2(.61,.37)))>smoothstep(.61,1.4,radius))discard;
    float light=visibility(n);
    vec3 warm=vec3(1.42,1.01,.57);
    vec3 lit=base*(vec3(.29,.38,.49)*(.86+.26*n.y)+warm*light*diffuse);
    lit+=transmission*(.31+.69*light)*vec3(1.,.61,.24)*sqrt(base);
    if(material==3)lit+=warm*light*pow(max(0.,dot(n,normalize(sun+v))),48.);
    if(material==4)lit+=vec3(1.86,.56,.056);
    vec3 rgb=pow(clamp(lit*(2.51*lit+.03)/(lit*(2.43*lit+.59)+.14),0.,1.),vec3(.4545));
    float haze=1.-exp(-.023*max(0.,length(eye-pos)-length(eye-focus)-1.8));
    color=vec4(mix(rgb,vec3(.82,.9,.88),haze),clamp(.6-pos.y*.1,0.,1.));
}
