// Day in permille, regional weather index, intensity and lamp switch.
// The shadow camera has the same direction as the key light. The detached
// portrait pass has an identity basis and keeps the studio lights instead.
// These values are constant across each draw. The depth programs discard unused outputs.
uniform mat4 u_light;
uniform vec4 climate,biome;
flat out vec3 sun,skyLight,dayLight,mistTint;
flat out float rain,hazeDensity,shadowWidth;
float night,amber;
vec3 ambient();
vec3 fogColor(vec3 day);
vec3 direct(vec3 day);
void atmosphere(){
    shadowWidth=2./length(vec3(u_light[0].x,u_light[1].x,u_light[2].x));
    vec3 axis=-vec3(u_light[0].z,u_light[1].z,u_light[2].z);
    sun=normalize(abs(axis.z)>.5?vec3(-.46,.93,.58):axis);
    float t=climate.x;
    night=1.-smoothstep(0.,126.,t)+smoothstep(690.,837.,t);
    amber=smoothstep(0.,95.,t)*(1.-smoothstep(125.,295.,t))
        +smoothstep(530.,693.,t)*(1.-smoothstep(723.,831.,t));
    rain=climate.y==3.?climate.z:0.;
    hazeDensity=climate.y==2.?climate.z:.51*rain;
    skyLight=ambient();
#ifdef BOTANICAL
    dayLight=direct(vec3(1.42,1.01,.57));
    mistTint=fogColor(vec3(.82,.9,.88));
#elif !defined(SKY_VERTEX)
    dayLight=direct(mat4x3(vec3(1.38,.93,.54),vec3(1.29,1.,.72),vec3(1.45,.81,.41),vec3(.39,.36,.53))*biome);
    mistTint=fogColor(mat4x3(vec3(.94,.92,.78),vec3(.68,.87,1.),vec3(1.,.81,.61),vec3(.17,.18,.33))*biome);
#endif
}
vec3 fogColor(vec3 day){
    vec3 dawn=mix(day,vec3(1.,.61,.37),amber);
    dawn=mix(dawn,vec3(.69,.80,.86),hazeDensity);
    return mix(dawn,vec3(.145,.195,.37),night);
}
vec3 direct(vec3 day){
    vec3 key=mix(day,vec3(2.46,.78,.23),amber);
    return mix(key,vec3(.21,.32,.61),night)*(1.-.72*rain-.16*hazeDensity);
}
vec3 ambient(){
    vec3 tint=mix(vec3(1.),vec3(.92,.69,.78),amber);
    return mix(tint,vec3(.22,.31,.57),night)*(1.-.27*rain);
}
