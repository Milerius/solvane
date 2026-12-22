flat in vec3 sun,skyLight,dayLight,mistTint;
flat in float rain,hazeDensity,shadowWidth;
uniform vec4 climate;

// Pixel coordinates only. Changing the frame time must never move the veil.
float interleavedGradient(vec2 pixel){
    return fract(52.982*fract(dot(pixel,vec2(.06711056,.00583715))));
}

float fourth(float x){
    x*=x;
    return x*x;
}

// Endpoint-constrained fits on [0,1], sampled against the reference
// transfer functions in the shader tests.
vec3 linear22(vec3 x){
    vec3 s=sqrt(x);
    return x*x*(.107074813+.986827046*sqrt(s)-.093901859*s);
}
vec3 film(vec3 v){
    v=clamp(v*(2.51*v+.03)/(v*(2.43*v+.59)+.14),0.,1.);
    vec3 q=sqrt(sqrt(v));
    return q*(.023366980+q*(1.35113404+q*(-.77181340+q*(.58557100-.18825862*q))));
}

// Bias by a fraction of a world texel along the geometric normal. The
// orthographic projection changes scale between arena and exploration.
float visibility(vec3 geometric) {
    vec3 p=sunCoord;
    float edge=max(abs(p.x-.5),abs(p.y-.5));
    if(edge>=.5||p.z<0.||p.z>=1.)return 1.;
    float texel=1./float(textureSize(u_shadow,0).x);
    float cosine=clamp(dot(geometric,sun),0.,1.);
    float slope=sqrt(1.-cosine*cosine);
    float worldTexel=texel*shadowWidth;
    p+=.5*mat3(u_light)*geometric*(worldTexel*slope*.85);
    p.z-=worldTexel*(.32+min(2.4,slope/max(.26,cosine)))/49.9;
    // Rotated 3x3 tent kernel. Each tap is a bilinear depth comparison.
    const vec3 taps[9]=vec3[9](
        vec3(-.86,-1.90,1.),vec3(.52,-1.38,2.),vec3(1.90,-.86,1.),
        vec3(-1.38,-.52,2.),vec3(0.,0.,4.),vec3(1.38,.52,2.),
        vec3(-1.90,.86,1.),vec3(-.52,1.38,2.),vec3(.86,1.90,1.));
    float lit=0.;
    for(int i=0;i<9;i++){
        lit+=taps[i].z*texture(u_shadow,p+vec3(texel*taps[i].xy,0.));
    }
    return mix(lit/16.,1.,smoothstep(.44,.5,edge));
}

