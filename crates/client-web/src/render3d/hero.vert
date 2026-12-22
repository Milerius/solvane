#version 300 es
layout(location=0) in vec3 a_pos;
layout(location=1) in vec3 a_norm;
layout(location=2) in vec4 a_tangent;
layout(location=3) in vec2 a_uv;
layout(location=4) in vec4 a_joints;
layout(location=5) in vec4 a_weights;
uniform mat4 u_vp, u_model, u_bones[32];
uniform int u_skinned;
uniform float u_breeze;
uniform vec4 u_gait;
uniform int u_guide;
out vec3 pos, normal, sunCoord;
out vec3 geoNorm;
out vec4 v_tangent;
out vec2 uv;

out vec3 rest;
out float headWeight;
void main(){
    rest=a_pos;
    headWeight=dot(a_weights,vec4(equal(a_joints,vec4(5.))));
    atmosphere();
    mat4 model=u_model;
    if(u_skinned==1){
        ivec4 j=ivec4(a_joints);
        mat4 skin=u_bones[j.x]*a_weights.x+u_bones[j.y]*a_weights.y
                 +u_bones[j.z]*a_weights.z+u_bones[j.w]*a_weights.w;
        model=model*skin;
    }
    vec3 local=a_pos;
    if(u_skinned==2){
        float phase=u_gait.x,walk=u_gait.y,t=u_gait.z;
        float beat=walk*cos(phase);
        float side=2.*smoothstep(-.080,.080,local.x)-1.;
        float shoulder=smoothstep(.16,.31,abs(local.x));
        float arm=shoulder*smoothstep(.40,.73,local.y)*(1.-smoothstep(.88,1.20,local.y));
        float chest=smoothstep(.27,1.08,local.y);
        float head=smoothstep(1.04,1.32,local.y);
        float leg=(1.-smoothstep(.09,.70,local.y))*abs(side);
        // The pole and hanging lantern follow their grips, never the leg.
        bool pole=u_guide==0 && local.x<-.29 && local.z>.14;
        bool lantern=u_guide==1 && local.x<-.23 && local.z>.03 && local.y<.85;
        if(pole || lantern){
            arm=1.;
            chest=1.;
            head=0.;
            leg=0.;
            if(pole)local.y+=.017;
        }
        // Both hands support the Archivist's book as the shoulders turn.
        if(u_guide==2)arm*=1.-smoothstep(.10,.19,local.z);
        float turn=chest*(.34*u_gait.w+.125*beat+.047*(1.-walk)*sin(.86*t));
        mat2 twist=swivel(turn+head*(.66*u_gait.w-.08*beat));
        model[0].xyz=u_model[0].xyz*twist[0].x+u_model[2].xyz*twist[0].y;
        model[2].xyz=u_model[0].xyz*twist[1].x+u_model[2].xyz*twist[1].y;
        if(leg*walk>0.){
            vec2 foot=footpath(phase,local.x)*leg*walk;
            local.z+=foot.x/length(u_model[2].xyz);
            local.y+=foot.y;
        }
        local.z-=.135*arm*side*beat;
        local.y+=arm*.022*walk*abs(sin(phase));
        local.xy+=chest*sway(phase,walk,t);
        local.z+=chest*.034*walk;
    }
    vec4 world=model*vec4(local,1.);
    if(u_breeze>=0.)
        world.xyz=wind(world.xyz,world.y-u_model[3].y,u_breeze,u_skinned==3);
    gl_Position=u_vp*world;
    pos=world.xyz;
    normal=mat3(model)*a_norm;
    geoNorm=normalize(normal);
    v_tangent=vec4(mat3(model)*a_tangent.xyz,a_tangent.w);
    uv=a_uv;
    sunCoord=(u_light*world).xyz*.5+.5;
}
