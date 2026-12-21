mat2 swivel(float a){
    float c=cos(a),s=sin(a);
    return mat2(c,-s,s,c);
}
// One planted half-cycle travels 55 cm. Ease the returning foot over the ground.
vec2 footpath(float phase,float x){
    float cycle=fract(phase/6.2831853+step(x,0.)*.5);
    float swing=max(0.,2.*cycle-1.);
    float lift=swing>0.?sin(3.14159265*swing):0.;
    return vec2(.275+1.1*(smoothstep(0.,1.,swing)-cycle),.105*lift*lift);
}
vec2 sway(float phase,float walk,float t){
    vec2 idle=vec2(.019*sin(1.37*t),.015*sin(2.23*t));
    float stepX=sin(phase);
    vec2 stride=vec2(.036*stepX,.042*stepX*stepX);
    return mix(idle,stride,walk);
}
