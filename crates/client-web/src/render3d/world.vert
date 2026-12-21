#version 300 es
layout(location=0) in vec3 a_pos;
layout(location=1) in vec3 a_norm;
layout(location=2) in vec4 a_col;
layout(location=4) in vec4 a_joints;
uniform mat4 u_vp,u_model,u_light;
uniform float u_time;
uniform vec3 keeper;
uniform highp int u_fx_mode;
out vec3 pos,normal,sunCoord;
out vec4 pigment;
void elder(inout vec3 p,inout vec3 n){
    int joint=int(a_joints.x);
    float phase=keeper.x,walk=keeper.y;
    float beat=walk*cos(phase);
    vec2 shift=sway(phase,walk,u_time);
    if(joint>=16 && joint<=20){
        vec2 foot=footpath(phase,p.x)*walk*(1.-smoothstep(.21,.45,p.y));
        p.zy+=vec2(-foot.x,foot.y);
        return;
    }
    float body=smoothstep(.22,1.04,p.y);
    float arm=0.;
    if(joint==1 || joint==21){
        float hem=1.-smoothstep(.20,.80,p.y);
        float side=2.*smoothstep(-.16,.16,p.x)-1.;
        p.z-=hem*side*.135*walk*cos(phase-.22);
        p.y+=hem*.045*walk*max(0.,-side*sin(phase));
        p.x+=hem*.034*walk*sin(phase-.36);
    }else if(joint==14){
        // The entire lantern and the right hand pivot together at the grip.
        float swing=.072*walk*sin(phase-.25)+.024*(1.-walk)*sin(1.64*u_time);
        mat2 tilt=swivel(swing);
        vec2 grip=vec2(1.07,-.267);
        p.yz=grip+tilt*(p.yz-grip);
        n.yz=tilt*n.yz;
        body=1.;
        arm=.082;
    }else if(joint>=8 && joint<=13){
        body=1.;
        arm=joint>=12?.082:-.145;
        if(joint==8 || joint==12)arm*=1.-smoothstep(.94,1.20,p.y);
    }
    if(joint==13 || joint==14)p.y+=.019+.018*walk;
    float turn=body*(.30*keeper.z-.119*beat+.041*(1.-walk)*sin(.93*u_time));
    if(joint==5)turn+=.70*keeper.z+.075*beat;
    mat2 twist=swivel(turn);
    p.z+=arm*beat;
    p.xz=twist*p.xz;
    n.xz=twist*n.xz;
    p.xy+=body*shift;
}
void main(){
    if(u_fx_mode==4 || u_fx_mode==13 || u_fx_mode==14){
        vec2 corner=vec2(gl_VertexID&1,gl_VertexID>>1)*2.-1.;
        pos=vec3(corner.x*150.,-.38,corner.y*150.);
        if(u_fx_mode!=4)pos.y=u_fx_mode==13?-36.:-18.;
        gl_Position=u_vp*vec4(pos,1.);
        // Keep the open sea cleanly below the coplanar exported bay and tide pools.
        gl_Position.z+=.0004*gl_Position.w;
        normal=vec3(0,1,0);
        pigment=vec4(1.);
    }else{
        vec3 local=a_pos;
        normal=a_norm;
        if(u_fx_mode==16)elder(local,normal);
        pos=(u_model*vec4(local,1.)).xyz;
        normal=mat3(u_model)*normal;
        pigment=a_col;
        if(u_fx_mode==10){
            bool crown=pos.y-u_hero_pos.y>1.45;
            float base=crown?u_model[3].y-1.6:u_hero_pos.y;
            pos=wind(pos,pos.y-base,u_time,crown);
        }
        gl_Position=u_vp*vec4(pos,1.);
    }
    sunCoord=(u_light*vec4(pos,1.)).xyz*.5+.5;
}
