#version 300 es
precision highp float;
in vec2 uv;
uniform vec4 biome;
out vec4 color;
void main(){
    vec3 horizon=mat4x3(vec3(.94,.97,.80),vec3(.75,.94,1.),vec3(1.,.73,.41),vec3(.24,.26,.48))*biome;
    vec3 top=mat4x3(vec3(.23,.72,.81),vec3(.08,.47,.97),vec3(.18,.48,.41),vec3(.045,.047,.16))*biome;
    vec3 sky=mix(horizon,top,smoothstep(.55,1.08,uv.y));
    sky=mix(mix(vec3(.20,.64,.68),vec3(.07,.08,.19),biome.w),sky,smoothstep(-.25,.78,uv.y));
    float sun=length((uv-vec2(.78,.84))*vec2(1.55,1.));
    sky=mix(sky,vec3(1.,.95,.67),exp(-sun*4.7)*(1.-biome.w));
    sky+=vec3(.24,.14,.08)*exp(-sun*17.)*(1.-biome.w);
    color=vec4(sky,1.);
}
