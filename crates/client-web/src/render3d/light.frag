#version 300 es
precision highp float;
precision highp sampler2DShadow;
in vec3 pos,normal,sunCoord;
uniform vec3 u_emissive;
uniform vec4 u_cam_pos,u_sight,u_lanterns[6];
uniform mat4 u_light;
uniform vec2 u_rough_metal;
uniform vec4 biome,arena,u_combat_fx;
uniform vec4 arenaRows[8];
// Layer zero includes all shaped cells. Layer four opens the pit floors.
bool inMask(vec2 delta,int layer){
    ivec2 cell=ivec2(floor(delta+6.5));
    if(any(lessThan(cell,ivec2(0))) || any(greaterThan(cell,ivec2(12))))return false;
    int row=int(arenaRows[layer+cell.y/4][cell.y%4]);
    return (row&(1<<cell.x))!=0;
}
float box(vec2 p){return max(abs(p.x),abs(p.y));}
// Distance to the union of square cells, including chamfered and broken rims.
// The first outside tile centre reaches 0.68 luma at full focus.
float dimWeight(vec2 p){
    if(box(p)>7.5)return 1.;
    if(inMask(p,0))return 0.;
    vec2 cell=floor(p+.5);
    float d2=1.;
    for(int y=-1;y<=1;y++)for(int x=-1;x<=1;x++){
        vec2 c=cell+vec2(x,y);
        if(inMask(c,0)){
            vec2 q=max(abs(p-c)-.5,0.);
            d2=min(d2,dot(q,q));
        }
    }
    float d=sqrt(d2);
    return smoothstep(0.,1.,d)+2.24*d2*(1.-d)*(1.-d);
}
vec3 exteriorTint(vec3 rgb,bool onBoard){
    if(u_combat_fx.x<=.001 || onBoard)return rgb;
    vec3 dim=mix(vec3(1.),vec3(.5,.5,.52),u_combat_fx.x);
    return rgb*mix(vec3(1.),dim,dimWeight(pos.xz-arena.xz));
}
#ifdef HERO
in vec3 geoNorm;
in vec4 v_tangent;
in vec2 uv;
uniform highp sampler2D u_albedo_tex,u_normal_tex,u_dye_mask_tex;
uniform vec3 u_dyes[4];
uniform float u_flash;
uniform vec3 u_tone;
uniform vec4 u_plant_focus;
#else
in vec4 pigment;
uniform float u_time;
uniform vec4 u_focus;
uniform vec4 u_base_color;
uniform float u_clearance;
uniform highp int u_fx_mode;
#define FX u_fx_mode
uniform bool u_has_tide;
uniform highp sampler2D terrain_albedo,terrain_normal_ao,cloud_mist,u_bed;
uniform mat4 u_vp;
#endif
uniform sampler2DShadow u_shadow;
out vec4 color;
const vec3 honey=vec3(1.,.42,.095);

#include "visibility.glsl"
#include "detail.glsl"
#include "finish.glsl"
// Depth and projected radius about the camera-to-hero line.
vec2 sightLine(vec3 focus){
    vec3 ray=u_sight.xyz,rel=pos-focus;
    float depth=dot(rel,ray),radius=length(rel-ray*depth)/max(.25,1.-depth*u_sight.w);
    return vec2(depth,radius);
}

void cutaway(vec2 sight){
    if(sight.x>.86 && pos.y>.54 && sight.y<.85){
        float dither=interleavedGradient(gl_FragCoord.xy);
        if(dither>rise(.5,.85,sight.y)) discard;
    }
}

vec3 fireColor(float z){
    if(climate.w<1.5)return honey;
    vec3 flame=mix(vec3(255.,178.,89.),vec3(255.,155.,61.),rise(-11.5,-6.5,z));
    return linear22(mix(flame,vec3(217.,130.,54.),fall(-31.5,-26.5,z))/255.);
}

// A bounded inverse-square pool shared by wood, stone, actors and ripples.
vec3 lampLight(vec3 base,vec3 n,vec3 reflection){
    vec3 lit=vec3(0.);
    if(climate.w<.5)return lit;
    for(int i=0;i<6;i++){
        vec3 path=u_lanterns[i].xyz-pos;
        float r2=dot(path,path)+.045;
        if(r2>36.)continue;
        vec3 l=path*inversesqrt(r2);
        float flicker=u_lanterns[i].w,pool=fall(12.,36.,r2)/(.85+r2);
        float glint=max(0.,dot(l,reflection));
        glint*=glint;
        glint*=glint;
        glint*=glint;
        glint*=glint;
        glint*=glint;
        vec3 fire=fireColor(u_lanterns[i].z);
        lit+=fire*flicker*pool*(.038+base*max(0.,dot(n,l))+glint*3.)*(3.25+biome.w);
        lit+=fire*(.062*flicker)/(r2+.04);
    }
    return lit;
}

#ifndef HERO
// clip.w is linear eye distance, independent of the depth-buffer convention.
float aperture(vec3 fighter,vec4 clip,vec2 radius){
    if(fighter.z<=clip.w+.02)return 1.;
    vec2 v=(clip.xy/clip.w-fighter.xy)*fighter.z/radius;
    return rise(.45,1.,dot(v,v));
}

float coverAlpha(vec3 view,bool actor){
    if(actor || FX==18 || FX==19 || FX==23 || FX==24)return 1.;
    vec2 delta=pos.xz-arena.xz;
    float alpha=1.;
    if(arena.w!=0. && pos.y>arena.y+.55){
        vec2 projected=delta+view.xz*(arena.y-pos.y)/max(.1,view.y);
        bool front=box(delta)<9.5 && dot(delta,u_sight.xz)>.5;
        if(((FX==17 || FX==25) && front) || inMask(projected,0))
            alpha=u_combat_fx.y;
    }
    // Island props standing on playable tiles yield with the lights.
    if(arena.w!=0. && climate.w<1.5 && FX<17 && pos.y>arena.y+.04 && inMask(delta,0)
        && inMask(delta+view.xz*(arena.y-pos.y)/max(.1,view.y),0))alpha=1.-u_combat_fx.x;
    if(u_combat_fx.w>0. && (FX>=17 || arena.w>0.)){
        vec4 clip=u_vp*vec4(pos,1.);
        mat4 m=transpose(u_vp);
        vec2 radius=u_combat_fx.w*vec2(length(cross(m[0].xyz,m[3].xyz)),
                                        length(cross(m[1].xyz,m[3].xyz)));
        // The last three lanes of each 13-row layer are free.
        alpha*=min(aperture(arenaRows[3].yzw,clip,radius),
                   aperture(arenaRows[7].yzw,clip,radius));
    }
    return alpha;
}

vec3 coastLight(vec3 lit,vec3 base,vec3 n,vec3 v,bool onBoard){
    if(FX==24){
        float t=u_time*.53,swell=sin(pos.x*.86+pos.z*1.12+t)+.43*sin(pos.z*3.71-t);
        float crest=rise(.86,1.43,swell);
        vec3 sea=mix(vec3(.015,.125,.208),vec3(.082,.42,.46),crest);
        float mist=rise(18.,48.,distance(u_focus.xz,pos.xz));
        return mix(sea,vec3(.33,.51,.59),mist);
    }
    float detail=1.;
    if(onBoard && FX==23){
        if(u_combat_fx.z>1.5){
            // The common cell pass supplies the top face, keep physical risers.
            float high=clamp((pos.y-arena.y)/.6,0.,1.);
            return vec3(.91,.95,1.)*(.23+.28*high)*(abs(n.y)<.62?.65:1.);
        }
        // Inlay sits just above each 20 cm tread. Leave the stone itself lit.
        float rise=pos.y-arena.y,trim=rise-.2*round(5.*rise);
        if(u_combat_fx.z>.5 && trim>.004 && trim<.08 && abs(n.y)>.62)detail=.75;
    }
    if(climate.w<1.5)return lit;
    float entry=rise(-11.5,-6.5,pos.z),boss=fall(-31.5,-26.5,pos.z);
    vec3 bounce=mix(vec3(.65,.52,.41),vec3(110.,143.,168.)/255.,entry);
    bounce=mix(bounce,vec3(.34,.255,.34),boss);
    lit=lit*mix(1.,.72,boss)+base*bounce*(.36+.11*n.y);
    // Warm shaft through the oculus. Integrate along the visible ray only,
    // tapering the illuminated dust from the dais to the opening overhead.
    if(pos.z<-36. || u_cam_pos.z<-36.){
        vec2 d=pos.xz-vec2(0.,-46.);
        float r=length(d),along=clamp(-dot(v.xz,d)/max(.001,dot(v.xz,v.xz)),0.,length(u_cam_pos.xyz-pos));
        float h=pos.y+along*v.y,radius=2.49-.112*(h-3.);
        float beam=fall(.72,1.,length(d+along*v.xz)/max(.2,radius));
        beam*=rise(2.94,3.8,h)*fall(9.4,10.14,h);
        float pool=fall(1.38,2.61,r)*max(0.,n.y);
        lit+=vec3(1.,.67,.24)*(.14*beam+base*pool*1.62);
    }
    return lit*detail;
}

float canopy(vec2 p){
    float t=u_time*.25;
    p+=vec2(.52,-.31)*t;
    vec2 breeze=sin(p.yx*vec2(1.37,1.81)+vec2(t,-.74*t)),crown=sin(mat2(1.7,-.93,1.1,1.56)*p+breeze);
    vec2 gaps=cos(p*vec2(5.43,4.87)+1.9*breeze+crown);
    return rise(-.55,.51,crown.x*crown.y+.54*gaps.x*gaps.y);
}

vec4 cloudLayer(float dist){
    bool farBank=FX==13;
    vec2 drift=farBank?vec2(.0021,-.0009):vec2(.0053,.0013),uv=pos.xz/(farBank?53.:32.)+drift*u_time;
    vec4 bank=texture(cloud_mist,uv);
    vec3 shade=farBank?vec3(.69,.86,.99):vec3(1.,.98,.85);
    float fade=fall(61.,93.,dist);
    return vec4(mix(bank.rgb,shade,farBank?.31:.12)*skyLight,bank.a*fade*(farBank?.89:.74));
}

vec3 toLinear(vec3 rgb){
    // Quartic constrained at the linear knee and at white.
    vec3 hi=.001174653+rgb*(.023819955+rgb*(.587507589+rgb*(.477364725-.089866921*rgb)));
    return mix(rgb/12.92,hi,step(.04045,rgb));
}

struct Land {
    float sod,cobble,cliff,wear;
    vec3 axis;
};

// Use the triangle plane for masonry eligibility. A smoothed vertex normal
// belongs to adjoining faces too, and can hide a surprisingly steep grade.
Land coverAt(vec3 n,vec3 dx,vec3 dy,vec3 dye,bool outside){
    vec3 a=abs(cross(dx,dy));
    bool level=max(a.x,a.z)<a.y*.0015 && n.y>.72;
    vec3 face=a/max(length(a),1e-14);
    float grade=1.-face.y,slope=max(grade,min(1.-n.y,.044+1.6*grade));
    float bluff=rise(.048,.31,slope),grass=rise(-.044,.049,dye.g-max(dye.r,dye.b));
    float traffic=rise(.025,.205,dye.r-dye.g);
    // The survey marks an earth shoulder in neutral pigment where a flat
    // terrace ends. Fade out the last fragments of mortar before the grade.
    float cover=level?rise(.018,.147,dye.r-dye.g):0.;
    if(!outside){
        vec3 w=n*n*n*n;
        bool leaf=dye.g>max(dye.r,dye.b)+.018;
        return Land(leaf?1.:0.,leaf?0.:1.,0.,0.,w/max(.0001,dot(w,vec3(1))));
    }
    // A rounded crest can have an almost vertical lighting normal over
    // a steep bank. Fade its top chart with the actual geometric grade.
    float cap=1.-.84*rise(.047,.31,grade);
    vec3 rock=sqrt(face)*(.55+.45*abs(n))*vec3(1,cap,1),r=rock*rock*rock*rock;
    vec3 triplane=r/max(.0001,dot(r,vec3(1)));
    return Land(grass,cover,bluff,traffic,mix(vec3(0,1,0),triplane,bluff));
}

// Dip and fine bedding are continuous across both vertical charts. Filter
// the minor seams as well as the grain before either becomes subpixel.
vec2 bedding(vec3 p,float px){
    float dip=p.y+dot(p.xz,vec2(.086,-.063))+.23*wash(p.xz*.39),broad=sin(14.8*dip+1.9*sin(4.3*dip));
    float sharp=sin(48.7*dip+1.2*broad)*fall(.019,.077,px),seam=rise(.49,1.,broad+.21*sharp);
    return vec2(1.-.31*seam+.081*sharp,.16*broad+.08*sharp);
}

struct Relief {
    vec3 color,slope;
    float ao;
};

float gravel(vec2 q,float px){
    // Jittered chips catch the light on one edge and occlude the downhill side.
    vec2 tiles=vec2(q.x+.37*q.y,q.y-.37*q.x)*9.4;
    float seed=hash2(floor(tiles));
    vec2 offset=fract(tiles)-.25-.5*fract(vec2(7.9,11.31)*seed);
    float r=length(offset*vec2(.91,1.31))-.11-.13*seed,aa=clamp(5.4*px,.02,.19);
    float edge=fall(-aa,aa,r)*fall(.018,.067,px);
    return edge*(rise(-.15,.095,offset.x-offset.y)-.47)*(.83*rise(.31,.87,seed));
}

vec3 chisel(vec3 p,vec3 ink,float px){
    vec2 q=p.xz+vec2(.84,.72)*p.y;
    float small=(wash(q*21.)-.5)*fall(.013,.053,px),pore=(wash(q*73.)-.5)*fall(.003,.021,px);
    float grit=.87+.169*wash(q*2.7)+.193*small+.38*pore;
    float warm=rise(.048,.13,ink.r-ink.g)*fall(.19,.42,ink.g),
          rings=dot(p.xz,vec2(51.9,71.3))+2.7*wash(p.xz*4.9+p.y*.46);
    float fibre=sin(rings+1.74*sin(rings*.46+p.y*4.1))+.47*sin(2.07*rings),
          grain=1.+.165*fibre*fall(.011,.065,px);
    return ink*grit*mix(1.,grain,warm);
}

Relief landscape(vec3 p,float px,vec3 ink,Land m,Relief r){
    vec2 q=vec2(.82*p.x+.57*p.z,.82*p.z-.57*p.x)+vec2(.63,-.31)*p.y;
    float town=wash(q*.074+vec2(7.1,2.4)),yard=wash(q*.64+town);
    float nearby=fall(.008,.041,px),grit=(wash(q*24.+yard)-.5)*nearby;
    float chip=(wash(q*5.7)-.5)*fall(.04,.17,px),path=m.wear*rise(.21,.85,yard+chip*.39);
    vec3 hue=mix(vec3(.72,.79,.91),vec3(1.16,1.035,.88),town);
    float joint=fall(.62,.97,r.ao),verge=rise(.12,.91,1.-m.wear+.37*chip+.32*yard);
    vec3 lichen=mix(vec3(.142,.086,.043),vec3(.081,.144,.043),verge);
    float patina=joint*(.16+.65*verge)*(1.-.57*path);
    vec3 scuff=mix(r.color,ink,.64*path),slab=mix(scuff,lichen,patina)*(.84+.18*yard+.17*grit);
    vec3 turf=mix(ink,r.color,.62*fall(0.,.038,m.cobble))*vec3(.81,.89,.84),
         soil=mix(vec3(.196,.14,.081),vec3(.403,.299,.182),
                   sat(.24+.28*yard+.25*path+.34*chip+.66*grit));
    float grass=rise(.01,.99,m.sod+.28*chip+.12*grit);
    vec3 scree=soil*(1.+.94*gravel(q+.19*chip,px)),
         trail=mix(scree,turf,grass)*(.87+.24*yard+.16*chip+.36*grit);
    vec3 road=mix(trail,slab,rise(.04,.91,m.cobble+chip*.19*m.cobble));
    vec2 fault=bedding(p,px);
    vec3 ledge=mix(r.color,ink,.18)*fault.x*(.81+.31*yard+.17*grit),
         rgb=mix(road,ledge,m.cliff)*hue;
    float rake=max(m.cliff,max(m.cobble,grass*fall(0.,.04,m.cobble))),
          gain=rake*mix(.76,1.,nearby)*(1.-.46*path*m.cobble);
    vec3 slope=r.slope*gain+vec3(.067*grit,fault.y*m.cliff,.049*chip);
    // The generator paints low-value soil under the actual roots and footings.
    float contact=rise(.024,.16,max(ink.r,ink.g));
    return Relief(rgb*(.61+.39*contact),slope,r.ao);
}

// Accumulate the three projections with derivatives taken before wrapping.
// Increasing PNG V points against the second normal axis.
void plane(inout Relief r,float w,mat2x3 axes,vec3 dx,vec3 dy,vec2 origin,float rate,vec3 c,float strength){
    if(w<=.0001)return;
    vec2 uv=origin+.01+.48*fract((pos*axes)*rate);
    vec2 x=dx*axes*(.48*rate),y=dy*axes*(.48*rate);
    vec4 ink=textureGrad(terrain_albedo,uv,x,y),d=textureGrad(terrain_normal_ao,uv,x,y);
    float a=ink.a*d.a;
    r.color+=w*mix(c,toLinear(ink.rgb),strength*a)*mix(1.,d.b,.74*a);
    r.slope+=axes*((d.rg-.5)*vec2(1.36,-1.36))*(w*a);
    r.ao+=w*d.b;
}

Relief triplanar(vec3 dx,vec3 dy,vec3 c,Land land){
    bool wood=FX==9,grass=!wood && land.cobble<.04;
    vec2 uv=wood?vec2(.5):grass?vec2(0.):vec2(.5,0.);
    float rate=wood?.32:grass?.46:.34,k=wood?.42:grass?.52:.28*rise(.04,.31,c.r);
    vec3 x=vec3(1,0,0),y=vec3(0,-1,0),z=vec3(0,0,1),w=land.axis;
    Relief r=Relief(vec3(0),vec3(0),0.);
    plane(r,w.x,mat2x3(z,y),dx,dy,vec2(0,.5),.21,c,.46);
    plane(r,w.y,mat2x3(x,z),dx,dy,uv,rate,c,k);
    plane(r,w.z,mat2x3(x,y),dx,dy,vec2(0,.5),.21,c,.46);
    return r;
}

void relief(inout vec3 base,inout vec3 n,inout vec3 key,vec3 dx,vec3 dy,float px,bool onBoard){
    if(onBoard && u_combat_fx.z>1.5)return;
    float stone=1.;
    if(FX==17 || FX==23){
        // Batched cypress, ivy and enamel keep their own colours and normals.
        float hi=max(base.r,max(base.g,base.b)),lo=min(base.r,min(base.g,base.b)),
              chroma=(hi-lo)/max(hi,.001);
        stone=mix(FX==23?.72:.62,.04,rise(.26,.65,chroma));
    }else{
        vec2 shadeUV=pos.xz*.052+vec2(.006,-.003)*u_time;
        float shadow=textureGrad(cloud_mist,shadeUV,dx.xz*.052,dy.xz*.052).a;
        key*=1.-.14*shadow;
    }
    Land cover=coverAt(n,dx,dy,base,FX==8);
    Relief slab=triplanar(dx,dy,base,cover);
    if(FX==8)slab=landscape(pos,px,base,cover,slab);
    base=mix(base,slab.color,stone);
    n=normalize(n+stone*(slab.slope-n*dot(n,slab.slope)));
}

float sunlitSurface(inout vec3 key,vec3 albedo,vec3 n,bool onBoard){
    float grass=rise(.018,.13,albedo.g-max(albedo.r,albedo.b)),
          amber=biome.z*rise(.07,.31,.52*albedo.r-albedo.b);
    float facing=rise(.55,.78,n.y);
    if(onBoard || facing<=.001)return max(grass,amber);
    vec3 sunlit=mix(vec3(.77,.83,.92),vec3(1.09,1.06,1.01),canopy(pos.xz));
    key*=mix(vec3(1.),sunlit,facing);
    return max(grass,amber);
}

#include "shore.glsl"

float wetness(vec3 p,float up){
    vec2 q=p.xz;
    float h=p.y;
    float coast=fall(.045,.49,abs(h+.36))*fall(.76,1.,up);
    float pond=fall(3.21,4.36,length(q-vec2(-27,31)))*fall(.07,.62,abs(h-3.77));
    float spring=fall(5.82,6.95,length(q-vec2(-23,-88)))*fall(.07,.54,abs(h-4.79));
    float shore=max(coast,max(pond,spring));
    if(p.x>-28. || p.z>26.)return shore;
    float stream=fall(.07,.53,abs(h-4.61))*fall(.16,1.1,abs(bank(q)));
    float rim=min(length(q-vec2(-78.32,-4)),length(q-vec2(-34.54,20.42)));
    float spill=fall(2.4,4.,rim)*fall(4.65,5.48,h);
    vec2 runs=vec2(abs(abs(p.x+45.)-3.2),p.z+1.55);
    float spray=fall(1.59,3.8,length(runs))*fall(11.57,12.1,h);
    return max(max(shore,stream),.79*max(spill,spray));
}

// Horizontal and vertical derivatives of a travelling Gerstner component.
// Each band retires before its projected period reaches two pixels.
void swell(inout vec3 dx,inout vec3 dz,vec2 flow,mat2 heading,vec2 band,float L,float slope){
    float k=6.2831853/L,along=dot(flow,band);
    // Filter the actual projected wavelength, including compression in a bend.
    float fade=fall(.18*L,.5*L,fwidth(along));
    if(fade==0.)return;
    float phase=k*along-sqrt(9.81*k)*u_time;
    vec2 d=heading*band,h=-d*sin(phase);
    vec3 dp=vec3(h.x,cos(phase),h.y)*(slope*fade);
    dx+=dp*d.x;
    dz+=dp*d.y;
}

vec3 ripples(vec2 bend){
    vec2 d=vec2(-.8,.6),flow=vec2(dot(pos.xz,d),dot(pos.xz,vec2(-d.y,d.x)));
    bool river=FX==11;
    if(river){
        // Blend distances relative to each junction. Rotating world coordinates
        // directly would squeeze dozens of crests into the mouth of the race.
        vec2 q=pos.xz+vec2(35.,4.),mill=pos.xz+vec2(56.16,3.);
        float turn=rise(-7.,-1.,q.x),race=fall(1.9,3.,abs(mill.x))*rise(0.,3.,mill.y);
        vec2 west=vec2(-q.x,-q.y-bend.x),south=vec2(q.y,-q.x+bend.y);
        flow=mix(mix(west,south,turn),vec2(21.16-mill.y,mill.x-1.),race);
        d=normalize(vec2(-1.+turn+race,turn-race));
    }
    vec3 dx=vec3(1.,0.,0.),dz=vec3(0.,0.,1.);
    mat2 heading=mat2(d,vec2(-d.y,d.x));
    float size=river?.61:1.;
    swell(dx,dz,flow,heading,vec2(1.,0.),3.8*size,.081);
    swell(dx,dz,flow,heading,vec2(.88,.475),1.54*size,.093);
    swell(dx,dz,flow,heading,vec2(.77,-.638),.68*size,.074);
    swell(dx,dz,flow,heading,vec2(.53,.848),.29*size,.048);
    return normalize(cross(dz,dx));
}

vec4 cascade(vec3 up,vec3 key,vec3 mist,float dist,float px,float lit){
    bool west=FX==12?pos.x<-60.:abs(up.x)>abs(up.z);
    float x=west?pos.z:pos.x,drop=max(0.,(FX==12?4.61:2.)-pos.y);
    float flight=(sqrt(1.+19.62*drop)-1.)/9.81,y=flight-u_time;
    float braid=x+.038*sin(8.*x+5.*flight)+.022*sin(7.*y+4.*x),
          ribbon=sin(14.*braid)+.52*cos(27.*braid+1.6*flight);
    float strand=px>=.05?0.:cos(67.*braid+sin(28.*y))*fall(.012,.05,px),
          air=textureLod(cloud_mist,vec2(.68*x,1.42*y),max(0.,log2(px*400.))).a;
    float foam=rise(-.95,1.41,ribbon+.45*strand+.8*air+.23*sin(44.*y+x));
    foam=mix(foam,1.,.34*fall(.0,.52,drop)+.23*rise(3.,11.,drop));
    vec3 white=mix(vec3(.029,.17,.18),vec3(1.56,1.75,1.77),foam);
    float haze=1.-exp(-.027*max(0.,dist-16.)-.062*max(0.,-pos.y));
    return vec4(mix(film(white*(.65*skyLight+.35*lit*key)),mist,haze),.61+.39*foam);
}

float foamMask(float depth,vec2 slope,float px,vec2 bend){
    float edge=depth,pool=0.;
    if(FX==11){
        edge=pos.z>26.?0.:min(edge,max(0.,bank(pos.xz,bend)+.12));
        pool=fall(.18,1.78,distance(pos.xz,vec2(-56.16,-3.)));
    }else if(FX==1){
        float plunge=min(distance(pos.yz,vec2(1.25,-3.27)),distance(pos.yz,vec2(-.19,-2.24)));
        pool=fall(.09,.68,plunge)*fall(.72,1.14,abs(pos.x-1.48));
    }
    float contact=fall(.025,.19,edge);
    if(contact+pool<=0.)return 0.;
    vec2 q=pos.xz+.29*slope;
    float lace=textureLod(cloud_mist,q*.56+vec2(.075,.04)*u_time,max(0.,log2(px*300.))).a,
          curl=sin(9.*q.x+sin(13.*q.y+u_time)+2.*u_time);
    float thread=fall(.008,.045+px,abs(edge-.064-.027*curl));
    return clamp((.38*thread+.51*contact+pool)*rise(.17,.79,lace+.18*curl+.16),0.,1.);
}

float thickness(vec4 bed){
    // Invert the height encoding of the opaque pass. Sky clears to one.
    return pos.y+10.*bed.a-6.;
}

// Alpha encodes height in 39 mm steps. Check every source texel before
// interpolation so a single dry sample cannot tint a wet neighbour.
vec4 refractedBed(vec2 uv,vec4 original){
    ivec2 size=textureSize(u_bed,0);
    vec2 p=uv*vec2(size)-.5;
    ivec2 ij=ivec2(floor(p));
    if(any(lessThan(ij,ivec2(0)))||any(greaterThanEqual(ij+1,size)))return original;
    vec4 a=texelFetch(u_bed,ij,0),b=texelFetch(u_bed,ij+ivec2(1,0),0),
         c=texelFetch(u_bed,ij+ivec2(0,1),0),d=texelFetch(u_bed,ij+1,0);
    if(min(min(thickness(a),thickness(b)),min(thickness(c),thickness(d)))<=.02)return original;
    vec2 f=fract(p);
    return mix(mix(a,b,f.x),mix(c,d,f.x),f.y);
}

// A soft, broken sun focus and rounded gravel anchored to the bed.
vec3 gravel(vec3 bed,vec2 p,float px,float lit){
    vec2 q=p*vec2(6.7,8.4);
    q+=.19*sin(q.yx*1.6)+.12*sin(q*.91);
    vec2 seed=floor(q);
    float hue=fract(dot(sin(seed),vec2(17.3,36.1)));
    vec2 uv=fract(q)-.5;
    float r=length(uv)*mix(1.85,2.52,hue),pebble=fall(.59,1.,r);
    vec3 stone=mix(vec3(.12,.115,.045),vec3(.39,.227,.072),hue);
    stone*=.43+pebble*(.78+.55*uv.y-.44*uv.x);
    float focus=sin(9.*p.x+1.7*u_time+sin(p.y*6.))+cos(13.*p.y-2.1*u_time+sin(p.x*7.)),
          detail=fall(.013,.072,px);
    return mix(bed,stone,.42*detail)*(1.+.085*lit*focus*detail);
}

// The resolved bed has already passed through film(). Undo both the
// transfer curve and the rational shoulder before blending radiance.
vec3 radiance(vec3 rgb){
    vec3 y=min(vec3(.992),linear22(rgb)),a=2.51-2.43*y,b=.03-.59*y;
    return (sqrt(b*b+.56*a*y)-b)/ (2.*a);
}

vec3 reflection(vec3 R,vec3 key){
    vec3 sky=mix(vec3(1.23,.86,.46),vec3(.12,.33,.61),rise(.0,.83,R.y));
    sky+=.42*textureLod(cloud_mist,R.xz*.58+u_time*.003,2.).a;
    sky*=skyLight;
    float spot=fourth(max(0.,dot(R,sun)));
    sky+=key*spot*spot*spot;
    vec4 probe=u_vp*vec4(pos+R*2.35,1.);
    if(probe.w>0.){
        vec2 st=.5+.5*probe.xy/probe.w;
        float edge=box(st-.5);
        if(edge>=.5)return sky;
        vec4 shore=textureLod(u_bed,st,0.);
        float wgt=rise(.04,.31,-thickness(shore))*fall(.42,.5,edge);
        if(wgt>0.)sky=mix(sky,radiance(shore.rgb),wgt);
    }
    return sky;
}

// Each impact grows at a fixed point in the world. Filter the thin rim
// and retire it before a fragment covers the whole drop.
float dropRings(float px){
    if(rain==0. || px>=.074)return 0.;
    vec2 p=pos.xz*1.6;
    float seed=fract(dot(sin(floor(p)),vec2(43.71,78.47))),age=fract(u_time*(1.2+seed)+101.*seed);
    vec2 q=fract(p)-.5+.15*sin(seed*vec2(42.,18.));
    float d=length(q)-age*.34,rim=fall(.002,.016+px,abs(d));
    return rain*rim*(1.-age)*fall(.015,.074,px);
}

vec4 waterSurface(vec3 v,vec3 key,float dist,bool onBoard){
    vec3 up=normalize(normal);
    if(dot(up,v)<0.)up=-up;
    float px=length(fwidth(pos)),light=visibility(up);
    // Only the cascade-only draw is uniform enough to skip the ripple derivatives.
    if(FX==12)return cascade(up,key,mistTint,dist,px,light);
    vec2 bends=FX==11?channel(pos.xz):vec2(0.);
    vec3 n=ripples(bends);
    if(abs(up.y)<.65)
        return cascade(up,key,mistTint,dist,px,light);
    vec4 bed=texelFetch(u_bed,ivec2(gl_FragCoord.xy),0);
    float depth=max(.0,thickness(bed));
    vec3 ray=refract(-v,n,.7502);
    // Project the bent ray endpoint with the camera's actual perspective.
    // In the resolved height field, a dry bank is in front of this entry.
    float vertical=max(.32,-ray.y),bend=rise(.02,.13,depth);
    vec4 bent=bed;
    if(bend>0.){
        vec4 hit=u_vp*vec4(pos+ray*(min(depth,.95)/vertical),1.);
        bent=refractedBed(.5+.5*hit.xy/max(.001,hit.w),bed);
    }
    float metres=max(.0,mix(depth,thickness(bent),bend)),path=metres/vertical;
    vec3 bottom=radiance(mix(bed.rgb,bent.rgb,bend));
    vec2 point=pos.xz+ray.xz*path;
    if(metres<.48 && px<.072)bottom=mix(bottom,gravel(bottom,point,px,light),fall(.3,.48,metres));
    vec3 sss=exp(-vec3(3.55,1.56,1.74)*path*mix(.3,1.,rise(.18,.62,metres))),
         body=mix(vec3(.022,.21,.2),vec3(.01,.07,.135),rise(1.25,1.55,metres));
    vec3 through=mix(body*skyLight*(.67+.33*light),bottom,sss);
    float grazing=1.-clamp(dot(n,v),0.,1.),fresnel=.02+.98*fourth(grazing)*grazing;
    vec3 R=reflect(-v,n);
    R.y=abs(R.y)+.002;
    R=normalize(R);
    float NdotH=clamp(dot(n,normalize(sun+v)),0.,1.),glitter=0.;
    if(NdotH>.86){
        float p4=fourth(NdotH),p16=fourth(p4),p32=p16*p16,p128=fourth(p32),p256=p128*p128;
        glitter=p32*p128*1.4+p256*p256*p256*p128*p4*6.;
    }
    vec3 rgb=mix(through,reflection(R,key),fresnel)+key*(light*glitter);
    rgb+=lampLight(vec3(.07,.13,.11),n,R);
    rgb=mix(rgb,skyLight*vec3(1.42,1.59,1.55)*(.65+.35*light),foamMask(depth,n.xz,px,bends));
    if(rain>0.)rgb+=vec3(.29,.44,.53)*dropRings(px);
    rgb=mix(film(rgb),mistTint,rise(19.,69.,dist*(1.+hazeDensity)));
    return vec4(exteriorTint(rgb,onBoard),1.);
}
#endif

#include "forward.glsl"

void main(){
    vec3 view=u_cam_pos.xyz-pos;
    float dist=length(view);
#ifndef HERO
    if(FX==13 || FX==14){
        color=cloudLayer(dist);
        color.rgb=mix(color.rgb,mistTint,.36*rise(21.,74.,dist));
        return;
    }
#endif
    vec3 v=view/dist;
    float px=length(fwidth(pos));
    vec3 rx=dFdx(rest),ry=dFdy(rest),dx=dFdx(pos),dy=dFdy(pos);
    bool onBoard=arena.w>0. && inMask(pos.xz-arena.xz,0);
    Surface s;
    s.key=dayLight;
#ifdef HERO
    s.base=vec4(dyedAlbedo(s.mask),1.);
    s.geom=normalize(normal);
    s.n=mappedNormal(s.geom);
#else
    // After Solmere arrives leave the 10 x 17 tide pool transparent down
    // to the submerged colonnade, as in the authored bay mesh.
    if(FX==4 && u_has_tide && abs(pos.x-24.)<5. && abs(pos.z-2.)<8.5)discard;

    // Opaque lily pads and spray share the animated pond mesh.
    bool water=(FX==1 || FX==5 || FX==11 || FX==12) && u_base_color.a<.99;
    if(water || FX==4 || FX==5 || FX==12){
        color=waterSurface(v,s.key,dist,onBoard);
        return;
    }
    bool terrain=FX==8 || FX==9;
    s.actor=FX==7 || FX==16 || (FX>=19 && FX<=22 && climate.w<1.5);
    s.exterior=(FX==0 || terrain || FX==10) && biome.w<.5 && !any(greaterThan(u_emissive,vec3(0.)));
    // Only actual pits remove the floor. Retiring masks no longer cut holes.
    if(!s.actor && arena.w>0. && pos.y>arena.y-.63 && inMask(pos.xz-arena.xz,4))discard;
    s.cover=coverAlpha(view,s.actor);
    if(interleavedGradient(gl_FragCoord.xy)>=s.cover)discard;
    s.base=sceneryBase();
    s.geom=normalize(normal);
    s.n=gl_FrontFacing || FX==10?s.geom:-s.geom;
    if(FX==10 && leafGap(rest,s.geom,v,cross(dx,dy)))discard;
    s.foliage=0.;
    if(s.exterior)s.foliage=sunlitSurface(s.key,s.base.rgb,s.n,onBoard);
    if((terrain && s.exterior) || FX==23 || (FX==17 && u_rough_metal.y<.3))
        relief(s.base.rgb,s.n,s.key,dx,dy,px,onBoard);
    s.wet=0.;
    if(s.exterior && FX!=9){
        if(FX==0 && u_rough_metal.y<.25)s.base.rgb=chisel(pos,s.base.rgb,px);
        if(FX==10)s.base.rgb=leafWash(rest,s.n,cross(rx,ry),s.base.rgb,px);
        s.wet=wetness(pos,s.n.y);
        vec3 damp=pos.y>4.?vec3(.47,.54,.49):vec3(.54,.61,.58);
        s.base.rgb*=mix(vec3(1.),damp,s.wet);
    }
#endif
    s.metal=u_rough_metal.y;
    s.rough=u_rough_metal.x;
    s.glint=vec3(0.);
    if(textureSize(pbr,0).z>1 && !any(greaterThan(u_emissive,vec3(0.)))){
#ifdef HERO
        int id=textile(s.base.rgb,s.mask,s.metal);
        if(u_breeze>=0.)id=s.mask.r>.5?6:7;
        else if(u_plant_focus.w>0.)id=-1;
        // Only mounts use the 256px saddle mask. This keeps cloth dyes
        // independent of leather even if a rider picks a warm red dye.
        else if(u_skinned==1 && textureSize(u_dye_mask_tex,0).x==256 && id!=2)id=s.mask.b>.18?1:8;
#else
        int id=s.actor?textile(s.base.rgb,vec4(0.),s.metal):onBoard?-1:structure(s.base.rgb,s.n);
#endif
        s.glint=fastDetail(id,s.base.rgb,s.n,s.rough,s.metal,rx,ry,dx,dy);
    }
    shade(s,v,dist,onBoard,max(length(dx),length(dy)));
}
