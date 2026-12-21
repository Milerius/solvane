mat2 swivel(float a){
    return mat2(cos(a),-sin(a),sin(a),cos(a));
}
// One planted half-cycle travels 55 cm. Ease the returning foot over the ground.
vec2 footpath(float phase,float x){
    float cycle=fract(phase/6.2831853+step(x,0.)*.5);
    float swing=max(0.,2.*cycle-1.);
    float lift=sin(3.14159265*swing);
    return vec2(.275+1.1*(smoothstep(0.,1.,swing)-cycle),.105*lift*lift);
}
vec2 sway(float phase,float walk,float t){
    vec2 idle=vec2(.019*sin(1.37*t),.015*sin(2.23*t));
    vec2 stride=vec2(.036*sin(phase),.021-.021*cos(2.*phase));
    return mix(idle,stride,walk);
}
