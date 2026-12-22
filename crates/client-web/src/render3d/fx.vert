#version 300 es
uniform mat4 vp,u_light;
out vec3 shaft,rayStep;
uniform vec4 center;
uniform vec3 right;
uniform vec3 endpoint;
uniform vec2 slope;
uniform float heights[25];
uniform float progress;
uniform highp int mode;
uniform vec3 u_clock; // Seconds, pulse and wind offset.
uniform vec4 particles[128];
out vec2 uv;
out float glow,leaf;

// The camera right and perspective forward axes form an orthonormal frame.
vec3 billboardUp(){
    return cross(right,vec3(vp[0].w,vp[1].w,vp[2].w));
}
vec2 rotateCard(vec2 q,float a){
    float c=cos(a),s=sin(a);
    return mat2(c,s,-s,c)*q;
}

// particles.w stores the stable slot and normalized lifetime. Only the
// compacted prefix is drawn. Ripples lie flat and other cards face the eye.
vec3 ambientMote(){
    vec4 instance=particles[gl_InstanceID];
    float slot=floor(instance.w), age=fract(instance.w);
    float phase=slot*2.399963+u_clock.x;
    vec2 q=uv;
    float tilt=0.,size=.135;
    if(slot<64.){
        vec2 delta=abs(instance.xz-center.xz);
        glow=1.-smoothstep(.72,1.,max(delta.x,delta.y)/center.w);
        if(slot<40.){
            glow*=.58+.31*sin(phase*1.6);
            size=.095+.033*cos(phase);
        }else{
            leaf=1.;
            tilt=phase*1.56+.83*sin(phase);
            q.x*=.62+.37*sin(phase*2.);
            glow*=.95*sin(3.14159*age);
        }
    }else if(slot<88.){
        leaf=2.;
        size=instance.x< -29.?.52+1.02*age:.28+.64*age;
        q.y*=.71;
        tilt=.29*sin(phase);
        glow=.56*sin(age*3.14159);
    }else if(slot<112.){
        bool halo=slot<100.;
        size=halo?.51:.082;
        glow=endpoint.z*(halo?.56+.085*sin(phase*3.2):1.-age);
    }else if(slot<120.){
        float wings=.5+.5*sin(u_clock.x*(25.+3.*cos(slot))+slot);
        q.x*=.24+.76*wings;
        tilt=.71*sin(phase*1.7);
        size=.17;
        leaf=4.+mod(slot,3.);
        glow=.82+.17*wings;
    }else if(slot<128.){
        leaf=3.;
        glow=.81*(1.-age);
        return instance.xyz+vec3(q.x,0.,q.y)*(.1+.29*age);
    }else if(slot<132.){
        // Integrate a tapered column along the sun direction on a
        // camera-facing strip. Depth testing clips it against the canopy.
        leaf=7.;
        float height=.5+.5*q.y;
        float width=(.86+.29*cos(slot*3.4))*(1.12-.43*height);
        glow=age*(.112+.028*sin(u_clock.x*.45+slot*3.));
        vec3 axis=-normalize(vec3(u_light[0].z,u_light[1].z,u_light[2].z));
        glow*=(1.-endpoint.z)*(endpoint.x==3.?1.-endpoint.y:1.);
        vec3 eyeRay=vec3(vp[0].w,vp[1].w,vp[2].w);
        vec3 across=cross(eyeRay,axis);
        float span=dot(across,across);
        across=span>.0001?across*inversesqrt(span):right;
        vec3 samplePos=instance.xyz+axis*height*9.7+across*q.x*width;
        shaft=(u_light*vec4(samplePos,1.)).xyz*.5+.5;
        rayStep=mat3(u_light)*eyeRay*width*.26;
        return samplePos;
    }else if(slot<133.){
        if(endpoint.x==3. && endpoint.y>.15){
            leaf=3.;
            glow=.8*(1.-age);
            return instance.xyz+vec3(q.x,.16,q.y)*(.084+.22*age);
        }
        leaf=8.;
        glow=.45*(1.-age)*(1.-age);
        size=.11+.31*age;
        instance.xyz+=vec3(.16*age,.065+.22*age,0.);
        q.y*=.63;
        tilt=.31*sin(phase);
    }else{
        leaf=slot<136.?9.:10.;
        tilt=phase*2.35+.91*sin(phase*1.7);
        q.x*=.54+.43*sin(phase*3.2);
        size=.098;
        glow=sin(age*3.14159);

    }
    vec3 up=billboardUp();
    if(tilt!=0.)q=rotateCard(q,tilt);
    return instance.xyz+size*(right*q.x+up*q.y);
}

vec3 sprout(float phase){
    bool pearl=mode==9;
    float angle=6.2831853*float(gl_VertexID/2)/(pearl?12.:6.)+phase*.18;
    float h=float((pearl?gl_InstanceID:gl_InstanceID%3)+(gl_VertexID&1))/(pearl?8.:3.);
    vec2 ring=vec2(cos(angle),sin(angle));
    glow=.62+.28*ring.x+.10*sin(phase*2.);
    leaf=h;
    if(pearl){
        vec2 circle=ring*sin(h*3.14159265)*.146;
        return vec3(circle.x,.26-.146*cos(h*3.14159265)+.035*sin(phase),circle.y);
    }
    float blade=float(gl_InstanceID/3);
    float turn=blade*2.4+.12*sin(phase);
    float width=mode==8?.083*sin(h*3.14159265):.078*(h>.9?0.:1.);
    vec2 d=ring*width;
    if(mode==8) d.x*=.32;
    d.x+=h*(blade==0.?0.:.21);
    float c=cos(turn),s=sin(turn);
    d=mat2(c,s,-s,c)*d;
    return vec3(d.x,.02+h*(blade==0.?.49:.33+.05*s),d.y);
}

vec3 burst(vec3 p){
    float age=endpoint.y>0.?.23:progress, i=float(gl_InstanceID);
    glow=1.-progress;
    float spread=age*(2.-age);
    float size=mode==32?1.72:1.28;
    bool arc=center.w==2.||center.w==3.||center.w>=6.;
    if(center.w==3.||center.w>=5.)size*=1.2;
    if(i==0.){
        p.xz+=uv*(.28+size*spread);
        p.y+=.10+.17*age;
    }else if(arc && i==1.){
        leaf=4.;
        p+=right*uv.x*.74+vec3(0.,.08+1.24*(uv.y+1.),0.);
    }else if(center.w==1. && i<10.){
        // Tall tilted crystals with their bases pinned to the target's tile.
        leaf=5.;
        float a=i*2.4,h=(uv.y+1.)*.5;
        float reach=smoothstep(.0,.17,age)*(1.-smoothstep(.42,.91,age));
        p+=vec3(cos(a),0.,sin(a))*(.21+reach*(.15+.52*h))
            +right*uv.x*.14+vec3(0.,.08+h*reach*(.93+.47*sin(a)),0.);
    }else if((mode==33||mode==35) && i==1.){
        // A translucent shield shell or a narrow vertical column.
        leaf=2.;
        float h=mode==33?1.06:1.72;
        p+=right*uv.x*(mode==33?1.03:.78)+vec3(0,(uv.y+1.)*h,0);
    }else if((mode==33||mode==35||mode==38)&&i<=5.){
        float t=fract(age*1.3+i*.2);
        p.xz+=uv*(mode==33?1.05-.43*t:.72+.18*sin(t*9.));
        p.y+=.09+t*(mode==35?2.45:1.72);
        glow*=sin(t*3.14159);
        leaf=3.;
    }else{
        float a=i*2.39996+age*(mode==35?6.:1.3);
        float radius=.13+spread*size*(.52+.19*sin(i*7.));
        float y=.27+sin(age*2.7)*(.82+.55*sin(4.*a));
        if(mode==34||mode==35||mode==33)y=.12+age*(1.75+.64*sin(i));
        if(center.w==4.||center.w==5.)y=.16+age*(2.5+sin(i)-1.9*age);
        if(mode==36)p.xz+=endpoint.xz/max(length(endpoint.xz),.01)*spread*1.27;
        p+=vec3(cos(a)*radius,y,sin(a)*radius);
        p+=right*uv.x*.088+vec3(0,uv.y*(mode==35?.46:.19),0);
        leaf=1.;
    }
    return p;
}

// Wrap a stationary volume about the current focus. The flight paths
// stay in world space even when the camera turns through a storm.
vec3 weather(){
    float i=float(gl_InstanceID);
    vec3 hash=fract(sin((i+1.)*vec3(3.13,15.77,27.61))*18657.54);
    bool fire=i<44.;
    bool rain=endpoint.x==3. && !fire;
    float phase=i*2.39+u_clock.x*(.8+hash.z);
    float age=fract(hash.y+u_clock.x*(rain?1.67:.13));
    vec2 wind=rain?vec2(2.76,-1.34):vec2(1.6,.32)+u_clock.z;
    vec2 drift=hash.xz*24.+(fire?.08:1.)*wind*u_clock.x;
    if(!rain)drift+=vec2(.72*cos(phase),.61*sin(phase));
    vec2 delta=mod(drift-center.xz+12.,24.)-12.;
    float edge=1.-smoothstep(8.7,12.,length(delta));
    float y=fire?1.5+hash.y+.71*cos(phase):7.8-age*8.6;
    vec3 point=center.xyz+vec3(delta.x,y-1.,delta.y);
    glow=edge*smoothstep(1.6,3.,(vp*vec4(point,1.)).w);
    if(fire){
        leaf=1.;
        glow*=endpoint.z*(.6+.38*sin(phase*2.1));
        return point+.136*(right*uv.x+billboardUp()*uv.y);
    }
    glow*=endpoint.y*smoothstep(0.,.12,age)*(1.-smoothstep(.77,1.,age));
    if(rain){
        vec3 streak=vec3(-.197,1.,.096);
        return point+right*uv.x*.012+streak*uv.y*(.18+.16*hash.y);
    }
    leaf=2.;
    vec2 q=uv*vec2(.55+.43*sin(phase*2.8),1.);
    float a=phase+sin(u_clock.x*2.2+i);
    q=rotateCard(q,a);
    return point+(.064+.056*hash.x)*(right*q.x+billboardUp()*q.y);
}

void main(){
    uv=vec2(gl_VertexID&1,gl_VertexID>>1)*2.-1.;
    vec3 p=center.xyz;
    glow=1.;
    leaf=0.;
    shaft=vec3(0.);
    rayStep=vec3(0.);
    float phase=u_clock.x*2.6+center.x+center.z;
    if(mode==57){
        p=weather();
    }else if(mode==58){
        // Three letters rise from a sleeper. Each one grows, sways and fades.
        float age=fract(u_clock.x*.21+float(gl_InstanceID)/3.+center.x*.37);
        p+=right*(.16+.30*age+.05*sin(age*9.))+vec3(0.,.72+.78*age,0.);
        p+=(.065+.075*age)*(right*uv.x+billboardUp()*uv.y);
        glow=center.w*sin(age*3.14159);
    }else if(mode==54){
        int x=gl_InstanceID%13,z=gl_InstanceID/13%13,face=gl_InstanceID/169;
        if((int(heights[z])&(1<<x))==0){gl_Position=vec4(2.,2.,2.,1.);return;}
        p+=vec3(x,.014,z);
        if(face==0){
            p.xz+=uv*.5;
            leaf=mod(float(x+z),2.);
        }else{
            int signum=face%2==0?1:-1;
            int nx=x+(face<=2?signum:0),nz=z+(face>2?signum:0);
            if(nx>=0&&nx<13&&nz>=0&&nz<13&&(int(heights[nz])&(1<<nx))!=0){
                gl_Position=vec4(2.,2.,2.,1.);
                return;
            }
            vec2 side=vec2(float(signum),uv.x);
            p.xz+=(face<=2?side:side.yx)*.5;
            p.y+=(uv.y-1.)*1.35;
            leaf=-1.;
        }
        shaft=p;
    }else if(mode==55){
        leaf=float(gl_InstanceID);
        if(gl_InstanceID==0)p+=vec3(uv.x*1.12,(uv.y+1.)*1.40,-.22);
        else p+=vec3(uv.x*1.06,.053,uv.y*.66);
    }else if(mode==56){
        // Two beveled coffers. The upper half pivots about the back hinge.
        int f=gl_InstanceID%6;
        bool lid=gl_InstanceID>=6;
        vec3 q=vec3(uv,float(1-2*(f%2)));
        q=f<2?q:f<4?q.zyx:q.xzy;
        leaf=float(f);
        glow=lid?1.:0.;
        q*=vec3(.57,lid?.135:.245,.38);
        if(lid){
            float a=center.w*1.23;
            q.yz=rotateCard(q.yz+vec2(.135,.38),-a)+vec2(.54,-.38);
        }else q.y+=.285;
        p+=q;
    }else if(mode==5){
        vec4 home=particles[2*gl_InstanceID],motion=particles[2*gl_InstanceID+1];
        leaf=home.w;
        glow=motion.z;
        shaft=vec3(home.y,motion.w,0.);
        vec3 axis=vec3(motion.x,0.,motion.y);
        vec3 side=vec3(axis.z,0.,-axis.x);
        if(leaf>2.5)p=home.xyz+.15*uv.x*side+.39*uv.y*axis;
        else if(leaf>1.5)p=home.xyz+.98*uv.x*side+.41*uv.y*axis;
        else{
            vec3 up=billboardUp();
            p=home.xyz+.185*((.64+.37*glow)*right*uv.x+up*uv.y);
        }
    }else if(mode==45 || mode==46){
        int face=gl_InstanceID;
        leaf=float(face);
        float span=center.w;
        if(face==5)p+=vec3(uv.x*.5,.047,uv.y*.5);
        else if(face==4)p+=vec3(uv.x*span,mode==45?1.30:-.60,uv.y*span);
        else{
            float side=(face%2==0?span:-span);
            p.xz+=face<2?vec2(side,uv.x*span):vec2(uv.x*span,side);
            p.y+=mode==45?uv.y*.68+.62:mix(-.60,.047,.5+.5*uv.y);
        }
    }else if((mode>=14 && mode<20)||(mode>=40 && mode<50)){
        ivec2 ij=ivec2(gl_InstanceID%4,gl_InstanceID/4)+ivec2(gl_VertexID&1,gl_VertexID>>1);
        uv=vec2(ij)*.5-1.;
        p.xz+=uv*center.w;
        p.y=heights[ij.x+5*ij.y]+.047;
    }else if(mode==29){
        float i=float(gl_InstanceID);
        float t=max(0.,progress-.045*i);
        p=mix(p,endpoint,t);
        p.y+=4.*t*(1.-t)*(.38+.07*distance(center.xyz,endpoint));
        float a=i*2.4+progress*10.;
        if(i>0.)p+=vec3(cos(a),sin(a),sin(a*1.7))*.053;
        float size=i==0.?.32:.155-.013*i;
        p+=size*(right*uv.x+vec3(0,uv.y,0));
        glow=1.-i*.11;
        leaf=step(.5,i);
    }else if(mode>=30){
        p=burst(p);
    }else if(mode>=20){
        p+=vec3(uv.x,dot(slope,uv),uv.y)*center.w;
        // Rotate tile UVs by the authoritative axis, independent of animated yaw.
        if((mode&1)!=0)uv=vec2(-uv.y,uv.x);
        if((mode&2)!=0)uv=-uv;
    }else if(mode>=8 && mode<=10){
        p+=sprout(phase);
    }else if(mode==7 || mode>=11){
        float size=center.w;
        if(gl_InstanceID>0){
            float seed=float(gl_InstanceID)*1.57;
            float age=fract(u_clock.x*.54+seed);
            float a=seed+u_clock.x*1.35;
            p+=vec3(.21*cos(a),.56*age-.15,.21*sin(a));
            glow=sin(age*3.14159);
            size=.052;
            leaf=1.;
        }else glow=.69+.31*sin(phase);
        p+=size*(right*uv.x+vec3(0,uv.y,0));
    }else if(mode==4){
        p=ambientMote();
    }else{
        p+=vec3(uv.x,dot(slope,uv),uv.y)*center.w;
    }
    gl_Position=vp*vec4(p,1.);
}
