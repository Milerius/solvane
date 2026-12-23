#version 300 es
layout(location=0) in vec3 vertex;
layout(location=1) in vec3 outward;
layout(location=2) in vec4 color;
layout(location=3) in vec2 texcoord;
layout(location=4) in mat4 instance;
layout(location=8) in vec4 actor;
#define BOTANICAL
#include "climate.glsl"
uniform mat4 vp;
uniform vec4 camera[2];
out vec4 sight;
uniform float time;
out vec3 pos,normal,sunCoord,tint;
out vec2 uv;
void main(){
    atmosphere();
    pos=(instance*vec4(vertex,1.)).xyz;
    // The inverse transpose keeps bent normals radial under non-uniform scales.
    normal=normalize(outward*inverse(mat3(instance)));
    uv=texcoord;
    tint=color.rgb;
    if(color.a>0.){
        float phase=dot(pos.xz,vec2(.73,.41))+time*1.64;
        float gust=.65+.35*sin(.81*time+dot(pos.xz,vec2(.31,-.28)));
        vec2 sway=vec2(sin(phase)+.28*sin(2.37*phase),.62*cos(.87*phase));
        vec2 delta=pos.xz-actor.xz;
        vec2 motion=sway*gust*.104;
        if(dot(delta,delta)<1.96){
            float r=length(delta);
            float bend=(1.-smoothstep(.08,1.4,r))*(.12+.034*min(5.,actor.w));
            bend*=1.-smoothstep(.83,1.75,abs(pos.y-actor.y));
            motion+=bend*delta/max(.08,r);
            pos.y-=color.a*bend*bend*1.63;
        }
        pos.xz+=color.a*motion;
    }
    // Depth and the vector perpendicular to the view axis are affine in pos.
    vec3 axis=(camera[0].xyz-camera[1].xyz)*camera[1].w;
    vec3 rel=pos-camera[1].xyz;
    float along=dot(rel,axis);
    sight=vec4(rel-along*axis,along);
    sunCoord=(u_light*vec4(pos,1.)).xyz*.5+.5;
    gl_Position=vp*vec4(pos,1.);
}
