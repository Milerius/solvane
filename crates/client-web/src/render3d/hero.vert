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

// Breath, ears, tail, legs, grazing neck and head turn of the three animal
// meshes. The same numbers in the same order as beast() in hero.wgsl.
void beast(inout vec3 p,inout vec3 n,int id,vec4 gait){
    float walk=max(0.,gait.y),feed=max(0.,-gait.y),t=gait.z;
    float breath=sin(2.1*t);
    float munch=feed*(.86+.14*sin(9.*t));
    if(id==0){
        float chest=smoothstep(.34,.66,p.y)*(1.-smoothstep(.22,.55,abs(p.z)));
        float leg=(1.-smoothstep(.18,.52,p.y))*smoothstep(.03,.11,abs(p.x));
        float tail=smoothstep(.36,.72,-p.z);
        float ear=smoothstep(.93,1.08,p.y)*smoothstep(.1,.24,p.z);
        float head=smoothstep(.2,.46,p.z+1.2*max(0.,p.y-.8))*smoothstep(.34,.56,p.y);
        p.x*=1.+chest*.045*breath;
        p.y+=chest*.013*breath;
        float stride=gait.x+(p.x*p.z>0.?0.:3.14159265);
        p.z+=leg*walk*.15*cos(stride);
        p.y+=leg*walk*.085*max(0.,-sin(stride));
        p.x+=tail*(.075*sin(2.6*t)+.09*walk*sin(gait.x)+.06*feed*sin(6.*t));
        p.y+=tail*(.03*sin(1.7*t)+.07*walk);
        p.x+=ear*.03*sin(3.3*t)*smoothstep(.55,.95,sin(.71*t));
        mat2 dip=swivel(head*(.05*breath-1.12*munch));
        vec2 neck=vec2(.7,.2);
        p.yz=neck+dip*(p.yz-neck);
        n.yz=dip*n.yz;
        mat2 turn=swivel(head*.8*gait.w);
        p.xz=turn*p.xz;
        n.xz=turn*n.xz;
        return;
    }
    // The sentinel and the wisp hover. Shards, tendrils and horns trail.
    float shard=smoothstep(.36,.5,abs(p.x));
    float hem=1.-smoothstep(.3,.72,p.y);
    float horn=smoothstep(1.16,1.5,p.y);
    float head=smoothstep(.98,1.24,p.y);
    float side=p.x<0.?-1.:1.;
    p.xz*=1.+.028*breath*(1.-shard);
    p.y+=shard*(.045*sin(1.6*t+1.7*side)+.05*walk*sin(gait.x+1.57*side));
    p.z+=shard*.09*walk*side*cos(gait.x);
    p.x+=hem*(id==2?.055:.022)*sin(2.3*t+5.*p.y);
    p.z-=hem*.17*walk;
    p.x+=horn*.024*sin(1.4*t);
    p.z+=head*.07*munch;
    p.y-=head*.05*munch;
    mat2 turn=swivel(head*.85*gait.w);
    p.xz=turn*p.xz;
    n.xz=turn*n.xz;
}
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
    vec3 local=a_pos,bent=a_norm;
    if(u_skinned==4)beast(local,bent,u_guide,u_gait);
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
    normal=mat3(model)*bent;
    geoNorm=normalize(normal);
    v_tangent=vec4(mat3(model)*a_tangent.xyz,a_tangent.w);
    uv=a_uv;
    sunCoord=(u_light*world).xyz*.5+.5;
}
