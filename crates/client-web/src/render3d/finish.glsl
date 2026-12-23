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
    vec3 a=abs(cross(rx,ry)),x=vec3(1,0,0),z=vec3(0,0,1);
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
    mat2x3 frame=basisUV(gx,gy,dx,dy);
    int slot=id==8?1:min(id,8);
    vec2 ray=parallax(slot,frame,u_cam_pos.xyz-pos,n);
    vec4 xy,d;
    if(!maps(slot,axes*rest,gx,gy,ray,xy,d))return vec3(0.);
    if(id==8){
        c*=.933+.134*d.b;
        rough=clamp(.68*rough+.235*d.b,.31,.72);
        return vec3(0.);
    }
    n=tilt(n,xy.rg,frame);
    vec3 dye=dyeRGB(slot,xy);
    rough=d.g;
    if(id==0){
        c*=clamp(.35+1.79*dot(dye,vec3(.2126,.7152,.0722)),.58,1.43);
        c=mix(c,vec3(1.,.59,.16)*(.69+.55*d.a),rise(.17,.93,d.b));
        metal=max(metal,.64*d.b);
    }else if(id==1){
        vec3 grain=c*clamp(.38+2.35*dye.r,.37,1.48);
        c=mix(grain,dye,.16+.72*rise(.29,.68,dye.g));
    }else if(id==2){
        float enamel=rise(.018,.15,max(c.r-5.*c.g,max(c.b-c.g,c.g-c.r))),wear=(1.-d.b)*mix(.68,.1,enamel);
        vec3 oxide=mix(vec3(.11,.19,.21),vec3(.04,.24,.17),rise(.06,.27,c.r-c.b));
        c=mix(c*clamp(.49+1.23*dye.r,.48,1.42),oxide,wear);
        metal=max(mix(.57,.35,enamel),metal)*(1.-wear);
    }else if(id==3 || id==4){
        c=mix(c,dye,id==3?.68:.62)*mix(id==3?.55:.68,1.,rise(.13,.41,d.a));
    }else if(id==5){
        c=c.b>c.r?c*(.37+1.23*dye.r):mix(c,dye,.65);
        c*=.46+.54*rise(.12,.49,d.a);
    }else if(id==6){
        c=mix(c,dye,.79)*(.69+.54*d.a);
    }else if(id==7){
        c*=.84+.37*d.a;
        n=normalize(mix(normalize(normal),n,.43));
    }else{
        float paint=rise(.01,.15,max(c.g,c.b)-c.r),
              grain=clamp(.38+2.35*dot(dye,vec3(.2126,.7152,.0722)),.38,1.48);
        c=mix(c*grain,dye,mix(.24,.018,paint));
    }
    c*=.73+.27*d.r;
    if(id>=3)rough=mix(rough,.21,rain);
    if(id==7){
        vec3 v=normalize(u_cam_pos.xyz-pos);
        float back=max(0.,dot(-n,sun)),trans=.14*d.b*back*back*(.35+.65*max(0.,dot(-v,sun)));
        return sqrt(c)*trans*vec3(1.,.73,.39)+dew(axes*rest,gx,gy,frame,n,v);
    }
    if(id==2){
        vec3 h=normalize(sun+normalize(u_cam_pos.xyz-pos));
        float x=dot(h,frame[0]),y=dot(h,frame[1]),w=max(.034,rough*rough);
        float lobe=w/(w+.47*x*x+7.5*y*y);
        return .62*metal*sqrt(c)*lobe*lobe*max(0.,dot(n,h));
    }
    return vec3(0.);
}

#ifndef HERO
// Staggered broad and fine leaves. Each chart is fixed to a pair of axes
// in the rest pose so moving the eye never slides a stroke along a branch.
float leafUV(vec2 q,float px){
    vec2 a=vec2(q.x+.38*q.y,q.y-.38*q.x)*3.56,b=vec2(q.x-.68*q.y,q.y+.68*q.x)*5.97;
    float broad=stroke(a,px*3.8)+.87*stroke(a.yx+.5,px*3.8),
          fine=stroke(b,px*7.2)+.69*stroke(b.yx+.5,px*7.2);
    return broad*fall(.048,.134,px)+fine*fall(.017,.064,px);
}

float crownUV(vec3 p,vec3 n,vec3 face,float px){
    // A bent lighting normal may be tangent to the actual brush plane.
    // Fade that projection completely before it can stretch into streaks.
    vec3 plane=abs(face)/max(length(face),1e-14),axis=sqrt(plane)*(.57+.43*abs(n));
    vec3 w=axis*axis*axis*axis,wgt=w/max(dot(w,vec3(1)),.0001);
    float dots=0.;
    if(wgt.x>.015)dots+=wgt.x*leafUV(p.zy,px);
    if(wgt.y>.015)dots+=wgt.y*leafUV(p.xz,px);
    if(wgt.z>.015)dots+=wgt.z*leafUV(p.xy,px);
    return dots;
}

// Carve small pockets out of the outermost layer of leaves. Cull a pocket
// in both depth and colour and close it as it approaches a pixel across.
bool leafGap(vec3 p,vec3 n,vec3 v,vec3 area){
    // Project the footprint onto the eye plane at grazing incidence.
    float projected=abs(dot(area,v)),px=2.35*sqrt(projected);
    float grazing=projected/max(length(area),1e-14),facing=abs(dot(n,v));
    float rim=fall(.146,.836,min(facing,.057+1.52*grazing+.29*facing));
    float band=fall(.045,.117,px)*rim;
    if(band<.08)return false;
    vec2 q=p.xy+vec2(.62,.39)*p.z,r=p.zy+vec2(.29,-.73)*p.x;
    float bud=.51*wash(q*5.79)+.49*wash(r*6.01),twig=wash((q+.53*r)*2.46);
    float fray=(wash(13.13*r)-.5)*fall(.019,.057,px);
    return bud+.29*(twig-.5)+.44*fray<.59*band;
}

vec3 leafWash(vec3 p,vec3 n,vec3 face,vec3 c,float px){
    float fade=fall(.022,.11,px),dots=crownUV(p,n,face,px);
    float lobes=.57*wash(p.xz*1.83)+.43*wash(p.xy*1.93+p.z*.49),spiral=wash(p.xz*4.92+p.y*2.33);
    float indent=rise(.39,.84,.26+.73*lobes+.46*(spiral-.5)+.21*dots),
          tone=lobes+.43*(wash(p.zy*7.17+p.x*.92)-.5)*fade+.57*dots;
    float sky=rise(-.49,1.12,.46*n.y+.45*dot(n,sun)+.83*(tone-.5)+.18*indent);
    vec3 shade=mix(vec3(.26,.68,1.48),vec3(1.02,.99,.67),sky);
    float olive=rise(.011,.094,c.g-c.r);
    vec3 tip=mix(vec3(.11,.063,.069),vec3(.108,.098,.023),olive);
    vec3 bounce=(1.-sky)*mix(vec3(.018,.006,.021),vec3(.002,.025,.036),olive);
    vec3 canopy=c*shade+bounce+tip*sky*sky*rise(-.16,.29,dots);
    return canopy*clamp(.29+.47*tone+.53*indent+.84*dots,.21,1.84);
}

int structure(vec3 c,vec3 n){
    if(FX==10)return 7;
    if(FX==9)return 9;
    // The terrain pass already combined all three projections.
    if(FX==8)return -1;
    if(FX!=0 || u_rough_metal.y>.25)return -1;
    if(pos.y>1.55 && n.y>.29 && n.y<.999 && (c.r>2.25*c.g || c.b>c.r*1.17))return 5;
    if(abs(n.y)>.68)return -1;
    if(c.r<.36)return c.r>1.25*c.g && min(abs(n.x),abs(n.z))>.05?6:9;
    if(c.g>c.r)return -1;
    return c.r>.54 && c.g<.84*c.r && pos.y>1.1?4:3;
}
#endif
