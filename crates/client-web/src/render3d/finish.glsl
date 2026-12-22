// Bind-pose charts keep stitches still on skinned and vertex-painted actors.
in vec3 rest;
in float headWeight;
#ifdef HERO
uniform float u_breeze;
uniform highp int u_skinned;
#endif

int textile(vec3 c,vec4 m,float metal){
    if(metal>.3 || m.a>.3)return 2;
    if(m.b>.18)return 0;
    if(m.r>.18)return 8;
    if(m.g>.18)return -1;
    if(headWeight>.38)return c.r>1.45*c.g?8:-1;
    return c.r>1.45*c.g && c.r>c.b*1.14?(rest.y>.56 && c.r>.41?8:1):0;
}

vec3 fastDetail(int id,inout vec3 c,inout vec3 n,inout float rough,inout float metal,
                vec3 rx,vec3 ry,vec3 dx,vec3 dy){
    if(id<0)return vec3(0.);
    const float rate[10]=float[10](2.632,3.571,4.167,.347,.463,.397,.606,.667,3.571,.556);
    vec3 a=abs(cross(rx,ry));
    vec3 x=vec3(1,0,0),z=vec3(0,0,1);
    mat2x3 chart=mat2x3(a.x>a.z?z:x,vec3(0,-1,0));
    if(a.y>max(a.x,a.z))chart=mat2x3(x,z);
    if(id==5 && max(a.x,a.z)>1.e-12){
        vec3 plane=normalize(cross(rx,ry));
        plane*=sign(dot(plane,n));
        vec3 u=normalize(cross(vec3(0,1,0),plane));
        chart=mat2x3(u,cross(u,plane));
    }
    mat3x2 axes=transpose(chart)*rate[id];
    vec2 gx=axes*rx,gy=axes*ry;
    mat2x3 frame=detailBasis(gx,gy,dx,dy);
    int slot=id==8?1:min(id,8);
    vec2 ray=detailOffset(slot,frame,u_cam_pos.xyz-pos,n);
    vec4 xy,d;
    if(!detailPair(slot,axes*rest,gx,gy,ray,xy,d))return vec3(0.);
    if(id==8){
        c*=.933+.134*d.b;
        rough=clamp(.68*rough+.235*d.b,.31,.72);
        return vec3(0.);
    }
    n=tilt(n,xy.rg,frame);
    vec3 dye=detailDye(slot,xy);
    rough=d.g;
    if(id==0){
        c*=clamp(.35+1.79*dot(dye,vec3(.2126,.7152,.0722)),.58,1.43);
        c=mix(c,vec3(1.,.59,.16)*(.69+.55*d.a),smoothstep(.17,.93,d.b));
        metal=max(metal,.64*d.b);
    }else if(id==1){
        vec3 grain=c*clamp(.38+2.35*dye.r,.37,1.48);
        c=mix(grain,dye,.16+.72*smoothstep(.29,.68,dye.g));
    }else if(id==2){
        float enamel=smoothstep(.018,.15,max(c.r-5.*c.g,max(c.b-c.g,c.g-c.r)));
        float wear=(1.-d.b)*mix(.68,.1,enamel);
        vec3 oxide=mix(vec3(.11,.19,.21),vec3(.04,.24,.17),smoothstep(.06,.27,c.r-c.b));
        c=mix(c*clamp(.49+1.23*dye.r,.48,1.42),oxide,wear);
        metal=max(mix(.57,.35,enamel),metal)*(1.-wear);
    }else if(id==3 || id==4){
        c=mix(c,dye,id==3?.68:.62)*mix(id==3?.55:.68,1.,smoothstep(.13,.41,d.a));
    }else if(id==5){
        c=c.b>c.r?c*(.37+1.23*dye.r):mix(c,dye,.65);
        c*=.46+.54*smoothstep(.12,.49,d.a);
    }else if(id==6){
        c=mix(c,dye,.79)*(.69+.54*d.a);
    }else if(id==7){
        c*=.76+.66*d.a;
    }else{
        float paint=smoothstep(.01,.15,max(c.g,c.b)-c.r);
        float grain=clamp(.38+2.35*dot(dye,vec3(.2126,.7152,.0722)),.38,1.48);
        c=mix(c*grain,dye,mix(.24,.018,paint));
    }
    c*=.73+.27*d.r;
    if(id>=3)rough=mix(rough,.21,rain);
    if(id==7){
        vec3 v=normalize(u_cam_pos.xyz-pos);
        float back=max(0.,dot(-n,sun));
        float trans=(.16+.25*d.b)*back*back*(.35+.65*max(0.,dot(-v,sun)));
        return sqrt(c)*trans*vec3(1.,.73,.39)+dew(axes*rest,gx,gy,frame,n,v);
    }
    if(id==2){
        vec3 h=normalize(sun+normalize(u_cam_pos.xyz-pos));
        float x=dot(h,frame[0]),y=dot(h,frame[1]);
        float w=max(.034,rough*rough);
        float lobe=w/(w+.47*x*x+7.5*y*y);
        return .62*metal*sqrt(c)*lobe*lobe*max(0.,dot(n,h));
    }
    return vec3(0.);
}

#ifndef HERO
int structure(vec3 c,vec3 n){
    if(u_fx_mode==10)return 7;
    if(u_fx_mode==9)return 9;
    if(u_fx_mode==8 && abs(n.y)<.45 && c.r>.35)return 3;
    if(u_fx_mode!=0 || u_rough_metal.y>.25)return -1;
    if(pos.y>1.55 && n.y>.29 && n.y<.999 && (c.r>2.25*c.g || c.b>c.r*1.17))return 5;
    if(abs(n.y)>.68)return -1;
    if(c.r<.36)return c.r>1.25*c.g && min(abs(n.x),abs(n.z))>.05?6:9;
    if(c.g>c.r)return -1;
    return c.r>.54 && c.g<.84*c.r && pos.y>1.1?4:3;
}
#endif
