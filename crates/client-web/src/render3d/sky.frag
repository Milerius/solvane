#version 300 es
precision highp float;
#ifdef SKY_VERTEX
#include "climate.glsl"
uniform mat4 skyView;
out vec3 ray;
flat out vec3 disc;
flat out float clear,starGain;
#else
in vec3 ray;
flat in vec3 sun,skyLight,dayLight,mistTint,disc;
flat in float hazeDensity,clear,starGain;
out vec4 color;

float stars(vec3 v){
    // Project on the celestial dome, independent of the viewport.
    vec2 p=v.xz/max(.25,1.+v.y)*236.;
    vec2 id=floor(p);
    float seed=fract(sin(dot(id,vec2(57.7,311.3)))*2167.85);
    float d=length(fract(p)-.5);
    float pixel=max(.01,fwidth(d));
    return step(.965,seed)*(1.-smoothstep(0.,.16+pixel,d))*smoothstep(.01,.38,v.y);
}

#endif

void main(){
#ifdef SKY_VERTEX
    vec2 uv=vec2((gl_VertexID<<1)&2,gl_VertexID&2);
    gl_Position=vec4(uv*2.-1.,1.,1.);
    mat4 inv=inverse(skyView);
    vec4 farPoint=inv*gl_Position,nearPoint=inv*vec4(gl_Position.xy,-1.,1.);
    ray=farPoint.xyz/farPoint.w-nearPoint.xyz/nearPoint.w;
    atmosphere();
    mistTint=fogColor(mat4x3(vec3(.94,.97,.80),vec3(.75,.94,1.),vec3(1.,.73,.41),vec3(.24,.26,.48))*biome);
    vec3 top=mat4x3(vec3(.23,.72,.81),vec3(.08,.47,.97),vec3(.18,.48,.41),vec3(.045,.047,.16))*biome;
    top=mix(mix(top,vec3(.41,.30,.62),amber),vec3(.027,.039,.135),night);
    dayLight=mix(top,vec3(.31,.43,.58)*(1.-.68*night),rain);
    skyLight=mix(vec3(.20,.64,.68)*skyLight,vec3(.07,.08,.19),biome.w);
    clear=(1.-biome.w)*(1.-.87*rain)*(1.-.57*hazeDensity);
    starGain=night*clear;
    disc=mix(vec3(1.,.91,.54),vec3(.66,.86,1.),night);
#else
    vec3 v=normalize(ray);
    vec3 sky=mix(mistTint,dayLight,smoothstep(-.075,.65+.3*hazeDensity,v.y));
    sky=mix(skyLight,sky,smoothstep(-.9,-.08,v.y));
    if(clear>0.){
        if(starGain>0.)sky+=stars(v)*vec3(.72,.86,1.)*starGain;
        float d=length(v-sun);
        sky+=disc*clear*(.28*exp(-d*4.3)+.43*exp(-d*22.));
        sky=mix(sky,disc,clear*(1.-smoothstep(.038,.044,d)));
    }
    color=vec4(sky,1.);
#endif
}
