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
vec3 exteriorTint(vec3 rgb,bool insideBoard){
    if(u_combat_fx.x<=.001 || insideBoard)return rgb;
    vec3 dim=mix(vec3(1.),vec3(.50,.50,.52),u_combat_fx.x);
    return rgb*mix(vec3(1.),dim,dimWeight(pos.xz-arena.xz));
}
#ifdef HERO
in vec3 geoNorm;
in vec4 v_tangent;
in vec2 uv;
uniform highp sampler2D u_albedo_tex, u_normal_tex, u_dye_mask_tex;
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
uniform bool u_has_tide;
uniform highp sampler2D terrain_albedo,terrain_normal_ao,cloud_mist,u_bed;
uniform mat4 u_vp;
#endif
uniform sampler2DShadow u_shadow;
out vec4 color;
const vec3 honey=vec3(1.,.42,.095);

#include "visibility.glsl"
// Depth and projected radius about the camera-to-hero line.
vec2 sightLine(vec3 focus){
    vec3 ray=u_sight.xyz;
    vec3 rel=pos-focus;
    float depth=dot(rel,ray);
    float radius=length(rel-ray*depth)/max(.25,1.-depth*u_sight.w);
    return vec2(depth,radius);
}

void cutaway(vec2 sight){
    if(sight.x>.86 && pos.y>.54 && sight.y<.85){
        float dither=interleavedGradient(gl_FragCoord.xy);
        if(dither>smoothstep(.50,.85,sight.y)) discard;
    }
}

vec3 fireColor(float z){
    if(climate.w<1.5)return honey;
    vec3 flame=mix(vec3(255.,178.,89.),vec3(255.,155.,61.),smoothstep(-11.5,-6.5,z));
    return linear22(mix(flame,vec3(217.,130.,54.),1.-smoothstep(-31.5,-26.5,z))/255.);
}

// A bounded inverse-square pool shared by wood, stone, actors and ripples.
vec3 lampLight(vec3 base,vec3 n,vec3 reflection){
    vec3 lit=vec3(0.);
    if(climate.w<.5)return lit;
    for(int i=0;i<6;i++) {
        vec3 path=u_lanterns[i].xyz-pos;
        float r2=dot(path,path)+.045;
        if(r2>36.)continue;
        vec3 l=path*inversesqrt(r2);
        float flicker=u_lanterns[i].w;
        float pool=(1.-smoothstep(12.,36.,r2))/(.85+r2);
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
    return smoothstep(.45,1.,dot(v,v));
}

float coverAlpha(vec3 view,bool actor){
    if(actor || u_fx_mode==18 || u_fx_mode==19 || u_fx_mode==23 || u_fx_mode==24)return 1.;
    vec2 delta=pos.xz-arena.xz;
    float alpha=1.;
    if(arena.w!=0. && pos.y>arena.y+.55){
        vec2 projected=delta+view.xz*(arena.y-pos.y)/max(.1,view.y);
        bool front=box(delta)<9.5 && dot(delta,u_sight.xz)>.5;
        if(((u_fx_mode==17 || u_fx_mode==25) && front) || inMask(projected,0))
            alpha=u_combat_fx.y;
    }
    if(u_combat_fx.w>0. && (u_fx_mode>=17 || arena.w>0.)){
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

vec3 coastLight(vec3 lit,vec3 base,vec3 n,vec3 v,bool insideBoard){
    if(u_fx_mode==24){
        float t=u_time*.53;
        float swell=sin(pos.x*.86+pos.z*1.12+t)+.43*sin(pos.z*3.71-t);
        float crest=smoothstep(.86,1.43,swell);
        vec3 sea=mix(vec3(.015,.125,.208),vec3(.082,.42,.46),crest);
        float mist=smoothstep(18.,48.,distance(u_focus.xz,pos.xz));
        return mix(sea,vec3(.33,.51,.59),mist);
    }
    float detail=1.;
    if(insideBoard && u_fx_mode==23){
        if(u_combat_fx.z>1.5){
            // The common cell pass supplies the top face, keep physical risers.
            float high=clamp((pos.y-arena.y)/.6,0.,1.);
            return vec3(.91,.95,1.)*(.23+.28*high)*(abs(n.y)<.62?.65:1.);
        }
        // Inlay sits just above each 20 cm tread. Leave the stone itself lit.
        float rise=pos.y-arena.y, trim=rise-.2*round(5.*rise);
        if(u_combat_fx.z>.5 && trim>.004 && trim<.08 && abs(n.y)>.62)detail=.75;
    }
    if(climate.w<1.5)return lit;
    float entry=smoothstep(-11.5,-6.5,pos.z);
    float boss=1.-smoothstep(-31.5,-26.5,pos.z);
    vec3 bounce=mix(vec3(.65,.52,.41),vec3(110.,143.,168.)/255.,entry);
    bounce=mix(bounce,vec3(.34,.255,.34),boss);
    lit=lit*mix(1.,.72,boss)+base*bounce*(.36+.11*n.y);
    // Warm shaft through the oculus. Integrate along the visible ray only,
    // tapering the illuminated dust from the dais to the opening overhead.
    if(pos.z< -36. || u_cam_pos.z< -36.){
        vec2 d=pos.xz-vec2(0.,-46.);
        float r=length(d);
        float along=clamp(-dot(v.xz,d)/max(.001,dot(v.xz,v.xz)),0.,length(u_cam_pos.xyz-pos));
        float h=pos.y+along*v.y;
        float radius=2.49-.112*(h-3.);
        float beam=1.-smoothstep(.72,1.,length(d+along*v.xz)/max(.2,radius));
        beam*=smoothstep(2.94,3.8,h)*(1.-smoothstep(9.4,10.14,h));
        float pool=(1.-smoothstep(1.38,2.61,r))*max(0.,n.y);
        lit+=vec3(1.,.67,.24)*(.14*beam+base*pool*1.62);
    }
    return lit*detail;
}

float canopy(vec2 p){
    float t=u_time*.25;
    p+=vec2(.52,-.31)*t;
    vec2 breeze=sin(p.yx*vec2(1.37,1.81)+vec2(t,-.74*t));
    vec2 crown=sin(mat2(1.7,-.93,1.1,1.56)*p+breeze);
    vec2 gaps=cos(p*vec2(5.43,4.87)+1.9*breeze+crown);
    return smoothstep(-.55,.51,crown.x*crown.y+.54*gaps.x*gaps.y);
}

vec4 cloudLayer(float dist){
    bool farBank=u_fx_mode==13;
    vec2 drift=farBank?vec2(.0021,-.0009):vec2(.0053,.0013);
    vec2 uv=pos.xz/(farBank?53.:32.)+drift*u_time;
    vec4 bank=texture(cloud_mist,uv);
    vec3 shade=farBank?vec3(.69,.86,.99):vec3(1.,.98,.85);
    float fade=1.-smoothstep(61.,93.,dist);
    return vec4(mix(bank.rgb,shade,farBank?.31:.12)*skyLight,bank.a*fade*(farBank?.89:.74));
}

vec3 toLinear(vec3 rgb){
    // Quartic constrained at the linear knee and at white.
    vec3 hi=.001174653+rgb*(.023819955+rgb*(.587507589+rgb*(.477364725-.089866921*rgb)));
    return mix(rgb/12.92,hi,step(.04045,rgb));
}

// PNG rows run downward. Increasing tangent Y points up the image, toward
// world -Z on flat ground or +Y along the vertical strata.
void relief(inout vec3 base,inout vec3 n,inout vec3 daylight,vec3 dx,vec3 dy,bool insideBoard){
    if(insideBoard && u_combat_fx.z>1.5)return;
    float stone=1.;
    if(u_fx_mode==17 || u_fx_mode==23){
        // Batched cypress, ivy and enamel keep their own colours and normals.
        float hi=max(base.r,max(base.g,base.b)),lo=min(base.r,min(base.g,base.b));
        float chroma=(hi-lo)/max(hi,.001);
        stone=mix(u_fx_mode==23?.72:.62,.04,smoothstep(.26,.65,chroma));
    }else{
        vec2 shadeUV=pos.xz*.052+vec2(.006,-.003)*u_time;
        float shadow=textureGrad(cloud_mist,shadeUV,dx.xz*.052,dy.xz*.052).a;
        daylight*=1.-.14*shadow;
    }
    bool cliff=abs(n.y)<.62;
    bool wood=u_fx_mode==9;
    bool meadow=base.g>max(base.r,base.b)+.018;
    float pigmentWeight=cliff || wood || meadow?1.:smoothstep(.04,.31,base.r);
    if(pigmentWeight<=.001)return;
    vec2 quadrantOrigin=cliff?vec2(0.,.5):wood?vec2(.5):meadow?vec2(0.):vec2(.5,0.);
    vec3 U=vec3(1.,0.,0.),V=vec3(0.,0.,1.);
    if(cliff){
        if(abs(n.x)>abs(n.z))U=vec3(0.,0.,1.);
        V=vec3(0.,-1.,0.);
    }
    float repeatRate=cliff?.21:wood?.32:meadow?.46:.34;
    mat3x2 project=transpose(mat2x3(U,V))*repeatRate;
    vec2 world_uv=project*pos;
    vec2 uv=quadrantOrigin+.01+.48*fract(world_uv);
    vec2 gx=.48*(project*dx),gy=.48*(project*dy);
    vec4 dye=textureGrad(terrain_albedo,uv,gx,gy);
    float strength=dye.a*pigmentWeight;
    if(strength<=.001)return;
    vec4 detail=textureGrad(terrain_normal_ao,uv,gx,gy);
    float amount=strength*detail.a*stone;
    if(amount<=.001)return;
    vec3 baked=toLinear(dye.rgb);
    // Keep dark inlay and saturated enamel intact on otherwise pale tiles.
    float weight=cliff?.46:wood?.42:meadow?.52:.28;
    base=mix(base,baked,weight*amount);
    base*=mix(1.,detail.b,.74*amount);
    vec2 xy=2.*detail.rg-1.;
    if(dot(xy,xy)*amount*amount<=.000001)return;
    vec3 T=normalize(U-n*dot(n,U));
    vec3 B=normalize(-V+n*dot(n,V)+T*dot(T,V));
    vec3 mapped=T*xy.x+B*xy.y+n*sqrt(max(0.,1.-dot(xy,xy)));
    n=normalize(mix(n,mapped,.68*amount));
}

float sunlitSurface(inout vec3 daylight,vec3 albedo,vec3 n,bool insideBoard){
    float grass=smoothstep(.018,.13,albedo.g-max(albedo.r,albedo.b));
    float amber=biome.z*smoothstep(.07,.31,.52*albedo.r-albedo.b);
    float facing=smoothstep(.55,.78,n.y);
    if(insideBoard || facing<=.001)return max(grass,amber);
    vec3 sunlit=mix(vec3(.77,.83,.92),vec3(1.09,1.06,1.01),canopy(pos.xz));
    daylight*=mix(vec3(1.),sunlit,facing);
    return max(grass,amber);
}

#include "shore.glsl"

// Horizontal and vertical derivatives of a travelling Gerstner component.
// Each band retires before its projected period reaches two pixels.
void swell(inout vec3 dx,inout vec3 dz,vec2 flow,mat2 heading,vec2 band,float L,float slope){
    float k=6.2831853/L;
    float along=dot(flow,band);
    // Filter the actual projected wavelength, including compression in a bend.
    float fade=1.-smoothstep(.18*L,.50*L,fwidth(along));
    if(fade==0.)return;
    float phase=k*along-sqrt(9.81*k)*u_time;
    vec2 d=heading*band;
    vec2 h=-d*sin(phase);
    vec3 dp=vec3(h.x,cos(phase),h.y)*(slope*fade);
    dx+=dp*d.x;
    dz+=dp*d.y;
}

vec3 ripples(vec2 bend){
    vec2 d=vec2(-.8,.6);
    vec2 flow=vec2(dot(pos.xz,d),dot(pos.xz,vec2(-d.y,d.x)));
    bool river=u_fx_mode==11;
    if(river){
        // Blend distances relative to each junction. Rotating world coordinates
        // directly would squeeze dozens of crests into the mouth of the race.
        vec2 q=pos.xz+vec2(35.,4.);
        vec2 mill=pos.xz+vec2(56.16,3.);
        float turn=smoothstep(-7.,-1.,q.x);
        float race=(1.-smoothstep(1.9,3.,abs(mill.x)))*smoothstep(0.,3.,mill.y);
        vec2 west=vec2(-q.x,-q.y-bend.x);
        vec2 south=vec2(q.y,-q.x+bend.y);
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

vec4 cascade(vec3 up,vec3 daylight,vec3 mist,float dist,float pixel,float lit){
    bool west=u_fx_mode==12?pos.x< -60.:abs(up.x)>abs(up.z);
    float x=west?pos.z:pos.x;
    float drop=max(0.,(u_fx_mode==12?4.61:2.)-pos.y);
    float flight=(sqrt(1.+19.62*drop)-1.)/9.81;
    float y=flight-u_time;
    float braid=x+.038*sin(8.*x+5.*flight)+.022*sin(7.*y+4.*x);
    float ribbon=sin(14.*braid)+.52*cos(27.*braid+1.6*flight);
    float strand=pixel>=.05?0.:cos(67.*braid+sin(28.*y))*(1.-smoothstep(.012,.05,pixel));
    float air=textureLod(cloud_mist,vec2(.68*x,1.42*y),max(0.,log2(pixel*400.))).a;
    float foam=smoothstep(-.95,1.41,ribbon+.45*strand+.8*air+.23*sin(44.*y+x));
    foam=mix(foam,1.,.34*(1.-smoothstep(.0,.52,drop))+.23*smoothstep(3.,11.,drop));
    vec3 white=mix(vec3(.029,.17,.18),vec3(1.56,1.75,1.77),foam);
    float haze=1.-exp(-.027*max(0.,dist-16.)-.062*max(0.,-pos.y));
    return vec4(mix(film(white*(.65*skyLight+.35*lit*daylight)),mist,haze),.61+.39*foam);
}

float foamMask(float depth,vec2 slope,float pixel,vec2 bend){
    float edge=depth;
    float pool=0.;
    if(u_fx_mode==11){
        edge=pos.z>26.?0.:min(edge,max(0.,bank(pos.xz,bend)+.12));
        pool=1.-smoothstep(.18,1.78,distance(pos.xz,vec2(-56.16,-3.)));
    }else if(u_fx_mode==1){
        float plunge=min(distance(pos.yz,vec2(1.25,-3.27)),distance(pos.yz,vec2(-.19,-2.24)));
        pool=(1.-smoothstep(.09,.68,plunge))*(1.-smoothstep(.72,1.14,abs(pos.x-1.48)));
    }
    float contact=1.-smoothstep(.025,.19,edge);
    if(contact+pool<=0.)return 0.;
    vec2 q=pos.xz+.29*slope;
    float lace=textureLod(cloud_mist,q*.56+vec2(.075,.04)*u_time,max(0.,log2(pixel*300.))).a;
    float curl=sin(9.*q.x+sin(13.*q.y+u_time)+2.*u_time);
    float thread=1.-smoothstep(.008,.045+pixel,abs(edge-.064-.027*curl));
    return clamp((.38*thread+.51*contact+pool)*smoothstep(.17,.79,lace+.18*curl+.16),0.,1.);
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
    vec4 a=texelFetch(u_bed,ij,0),b=texelFetch(u_bed,ij+ivec2(1,0),0);
    vec4 c=texelFetch(u_bed,ij+ivec2(0,1),0),d=texelFetch(u_bed,ij+1,0);
    if(min(min(thickness(a),thickness(b)),min(thickness(c),thickness(d)))<=.02)return original;
    vec2 f=fract(p);
    return mix(mix(a,b,f.x),mix(c,d,f.x),f.y);
}

// A soft, broken sun focus and rounded gravel anchored to the bed.
vec3 gravel(vec3 bed,vec2 p,float pixel,float lit){
    vec2 q=p*vec2(6.7,8.4);
    q+=.19*sin(q.yx*1.6)+.12*sin(q*.91);
    vec2 seed=floor(q);
    float hue=fract(dot(sin(seed),vec2(17.3,36.1)));
    vec2 uv=fract(q)-.5;
    float r=length(uv)*mix(1.85,2.52,hue);
    float pebble=1.-smoothstep(.59,1.,r);
    vec3 stone=mix(vec3(.12,.115,.045),vec3(.39,.227,.072),hue);
    stone*=.43+pebble*(.78+.55*uv.y-.44*uv.x);
    float focus=sin(9.*p.x+1.7*u_time+sin(p.y*6.))+cos(13.*p.y-2.1*u_time+sin(p.x*7.));
    float detail=1.-smoothstep(.013,.072,pixel);
    return mix(bed,stone,.42*detail)*(1.+.085*lit*focus*detail);
}

// The resolved bed has already passed through film(). Undo both the
// transfer curve and the rational shoulder before blending radiance.
vec3 radiance(vec3 rgb){
    vec3 y=min(vec3(.992),linear22(rgb));
    vec3 a=2.51-2.43*y,b=.03-.59*y;
    return (sqrt(b*b+.56*a*y)-b)/ (2.*a);
}

vec3 reflection(vec3 R,vec3 daylight){
    vec3 sky=mix(vec3(1.23,.86,.46),vec3(.12,.33,.61),smoothstep(.0,.83,R.y));
    sky+=.42*textureLod(cloud_mist,R.xz*.58+u_time*.003,2.).a;
    sky*=skyLight;
    float spot=fourth(max(0.,dot(R,sun)));
    sky+=daylight*spot*spot*spot;
    vec4 probe=u_vp*vec4(pos+R*2.35,1.);
    if(probe.w>0.){
        vec2 st=.5+.5*probe.xy/probe.w;
        float edge=box(st-.5);
        if(edge>=.5)return sky;
        vec4 shore=textureLod(u_bed,st,0.);
        float weight=smoothstep(.04,.31,-thickness(shore))*(1.-smoothstep(.42,.50,edge));
        if(weight>0.)sky=mix(sky,radiance(shore.rgb),weight);
    }
    return sky;
}

// Each impact grows at a fixed point in the world. Filter the thin rim
// and retire it before a fragment covers the whole drop.
float dropRings(float pixel){
    if(rain==0. || pixel>=.074)return 0.;
    vec2 p=pos.xz*1.6;
    float seed=fract(dot(sin(floor(p)),vec2(43.71,78.47)));
    float age=fract(u_time*(1.2+seed)+101.*seed);
    vec2 q=fract(p)-.5+.15*sin(seed*vec2(42.,18.));
    float d=length(q)-age*.34;
    float rim=1.-smoothstep(.002,.016+pixel,abs(d));
    return rain*rim*(1.-age)*(1.-smoothstep(.015,.074,pixel));
}

vec4 waterSurface(vec3 v,vec3 daylight,float dist,bool insideBoard){
    vec3 up=normalize(normal);
    if(dot(up,v)<0.)up=-up;
    float pixel=length(fwidth(pos));
    float light=visibility(up);
    // Only the cascade-only draw is uniform enough to skip the ripple derivatives.
    if(u_fx_mode==12)return cascade(up,daylight,mistTint,dist,pixel,light);
    vec2 bends=u_fx_mode==11?channel(pos.xz):vec2(0.);
    vec3 n=ripples(bends);
    if(abs(up.y)<.65)
        return cascade(up,daylight,mistTint,dist,pixel,light);
    vec4 bed=texelFetch(u_bed,ivec2(gl_FragCoord.xy),0);
    float depth=max(.0,thickness(bed));
    vec3 ray=refract(-v,n,.7502);
    // Project the bent ray endpoint with the camera's actual perspective.
    // In the resolved height field, a dry bank is in front of this entry.
    float vertical=max(.32,-ray.y);
    float bend=smoothstep(.02,.13,depth);
    vec4 bent=bed;
    if(bend>0.){
        vec4 hit=u_vp*vec4(pos+ray*(min(depth,.95)/vertical),1.);
        bent=refractedBed(.5+.5*hit.xy/max(.001,hit.w),bed);
    }
    float metres=max(.0,mix(depth,thickness(bent),bend));
    float path=metres/vertical;
    vec3 bottom=radiance(mix(bed.rgb,bent.rgb,bend));
    vec2 point=pos.xz+ray.xz*path;
    if(metres<.48 && pixel<.072)bottom=mix(bottom,gravel(bottom,point,pixel,light),1.-smoothstep(.30,.48,metres));
    vec3 transmission=exp(-vec3(3.55,1.56,1.74)*path*mix(.30,1.,smoothstep(.18,.62,metres)));
    vec3 body=mix(vec3(0.022,0.21,0.20),vec3(0.010,0.070,0.135),smoothstep(1.25,1.55,metres));
    vec3 through=mix(body*skyLight*(.67+.33*light),bottom,transmission);
    float grazing=1.-clamp(dot(n,v),0.,1.);
    float fresnel=.02+.98*fourth(grazing)*grazing;
    vec3 R=reflect(-v,n);
    R.y=abs(R.y)+0.002;
    R=normalize(R);
    float NdotH=clamp(dot(n,normalize(sun+v)),0.,1.);
    float glitter=0.;
    if(NdotH>.86){
        float p4=fourth(NdotH),p16=fourth(p4),p32=p16*p16;
        float p128=fourth(p32),p256=p128*p128;
        glitter=p32*p128*1.4+p256*p256*p256*p128*p4*6.;
    }
    vec3 rgb=mix(through,reflection(R,daylight),fresnel)+daylight*(light*glitter);
    rgb+=lampLight(vec3(.07,.13,.11),n,R);
    rgb=mix(rgb,skyLight*vec3(1.42,1.59,1.55)*(.65+.35*light),foamMask(depth,n.xz,pixel,bends));
    if(rain>0.)rgb+=vec3(.29,.44,.53)*dropRings(pixel);
    rgb=mix(film(rgb),mistTint,smoothstep(19.,69.,dist*(1.+hazeDensity)));
    return vec4(exteriorTint(rgb,insideBoard),1.);
}

vec3 emission(){
    if(u_fx_mode==26)return vec3(0.);
    float pulse=1.;
    if(u_fx_mode==2)pulse=1.45+.35*sin(u_time*1.8+pos.y*.66);
    // The island's warm window panes and street glass share one emissive
    // material. Keep forge, rune and crypt materials independently lit.
    bool glass=all(lessThan(abs(u_emissive-vec3(1.,.44,.07)),vec3(.002)));
    if(u_fx_mode==3 || (glass && u_fx_mode==0 && (pos.x<0. || pos.z>20.)))
        pulse=.09+climate.w*(2.06+.08*sin(u_time*3.2+pos.x));
    if(u_fx_mode==6)pulse=2.0+.28*sin(u_time*6.5+pos.y*5.);
    if(u_fx_mode==6 && climate.w>1.5)return fireColor(pos.z)*pulse;
    return u_emissive*pulse;
}

vec4 sceneryBase(){
    // Open a feathered window through scenery between camera and avatar.
    vec4 base=pigment*u_base_color;
    if(u_clearance<=0. && (u_fx_mode==7 || u_fx_mode>=16))return base;
    vec2 sight=sightLine(u_focus.xyz);
    if(u_clearance>0. && sight.x>.5)
        base.a=mix(1.,smoothstep(.58,5.,sight.y),u_clearance);
    else if(u_fx_mode==15){
        // Keep 11 cm above the treads and lower high walls as in Cinema.
        vec3 rel=pos-u_focus.xyz;
        float front=dot(rel.xz,u_sight.xz);
        float tread=min(3.36+.11,u_focus.y-.44+max(0.,-.48*rel.z));
        if(front>.04 && pos.y>tread){
            float wall=smoothstep(.10,.54,front)*smoothstep(1.65,2.15,rel.y);
            float dither=interleavedGradient(gl_FragCoord.xy);
            if(dither>=min(1.-wall,smoothstep(1.95,2.8,sight.y))) discard;
        }
    }else if(u_fx_mode!=7 && u_fx_mode<16 && arena.w==0. && climate.w<1.5)cutaway(sight);
    return base;
}
#else
vec3 dyedAlbedo(out vec4 mask){
    mask=texture(u_dye_mask_tex,uv);
    vec3 tint=vec3(1.);
    for(int i=0;i<4;i++) tint+=mask[i]*(u_dyes[i]-1.);
    return texture(u_albedo_tex,uv).rgb*tint*u_tone;
}

vec3 mappedNormal(vec3 N){
    vec3 T=normalize(v_tangent.xyz-N*dot(N,v_tangent.xyz));
    vec3 B=cross(N,T)*v_tangent.w;
    vec3 relief=texture(u_normal_tex,uv).xyz;
    vec3 n=normalize(mat3(T,B,N)*vec3(relief.xy*2.-1.,relief.z));
    return gl_FrontFacing?n:-n;
}

float satinBand(vec3 halfDir, float hair, float light){
    float hTan=dot(normalize(v_tangent.xyz),halfDir);
    return hair*light*(1.-smoothstep(.10,.20,abs(hTan)));
}

#endif
vec3 celLight(vec3 sky, vec3 daylight, float x){
    float w=max(fwidth(x),.02);
    float stepLit=smoothstep(.36-w,.36+w,x);
    vec3 plum=mix(sky*.92,vec3(.29,.26,.41),.19);
    return mix(plum,sky*.49+daylight,stepLit*.54+.46*smoothstep(.06,.91,x));
}

vec3 inkAndGlow(vec3 lit, vec3 base, vec3 v, float metal,vec3 silhouette){
    // Use the unperturbed silhouette so normal-map relief never breaks the ink.
    float g=abs(dot(silhouette,v));
    float fw=max(fwidth(g),.002);
    float ink=1.-smoothstep(.14-fw,.22+fw,g);
    if(metal>.3) ink*=.7;
    if(any(greaterThan(u_emissive,vec3(0.)))) ink=0.;
    return mix(lit,vec3(.015,.014,.045),ink*.72)+u_emissive*(base+.35);
}

vec3 specular(vec3 lit,vec3 base,vec3 n,vec3 halfDir,float metal,float rough,float light,float ndl){
    float nh=max(dot(n,halfDir),0.);
    float a2=fourth(max(rough,.21));
    float d=nh*nh*(a2-1.)+1.;
    vec3 f0=mix(vec3(.036),base.rgb,metal);
    lit+=light*ndl*f0*min(6.,a2/(3.14159*d*d));
    return lit;
}

vec4 finishLight(vec3 lit,float alpha,vec3 n,float light,float dist,bool insideBoard){
    vec3 rgb=film(lit*.9);
    // Very fine sunlit grain breaks up the broad paving and turf facets.
    float grain=interleavedGradient(gl_FragCoord.xy);
    rgb+=(grain-.5)*.018;
    rgb=mix(rgb,vec3(.85,.95,1.),.045*max(0.,n.y)*(1.-light));
    if(!insideBoard){
        float beyond=max(0.,dist-u_cam_pos.w-1.8);
        float valley=1.-smoothstep(-6.,2.,pos.y);
        float mist=(1.-exp(-(.023+.068*hazeDensity)*beyond))*(.75+.25*valley);
        mist+=.36*smoothstep(2.,14.,-pos.y)*(1.-mist);
        rgb=mix(rgb,mistTint,mist);
    }
#ifndef HERO
    if(u_clearance<=0.)
#endif
        alpha=clamp(.6-pos.y*.1,0.,1.);
    return vec4(exteriorTint(rgb,insideBoard),alpha);
}

void main(){
    vec3 view=u_cam_pos.xyz-pos;
    float dist=length(view);
#ifndef HERO
    if(u_fx_mode==13 || u_fx_mode==14){
        color=cloudLayer(dist);
        color.rgb=mix(color.rgb,mistTint,.36*smoothstep(21.,74.,dist));
        return;
    }
#endif
    vec3 v=view/dist;
    bool insideBoard=arena.w>0. && inMask(pos.xz-arena.xz,0);
    vec3 daylight=dayLight;
#ifdef HERO
    vec4 mask;
    vec4 base=vec4(dyedAlbedo(mask),1.);
    vec3 geom=normalize(normal);
    vec3 n=mappedNormal(geom);
#else
    // After Solmere arrives leave the 10 x 17 tide pool transparent down
    // to the submerged colonnade, as in the authored bay mesh.
    if(u_fx_mode==4 && u_has_tide && abs(pos.x-24.)<5. && abs(pos.z-2.)<8.5)discard;

    // Opaque lily pads and spray share the animated pond mesh.
    bool water=(u_fx_mode==1 || u_fx_mode==5 || u_fx_mode==11 || u_fx_mode==12) && u_base_color.a<.99;
    if(water || u_fx_mode==4 || u_fx_mode==5 || u_fx_mode==12){
        color=waterSurface(v,daylight,dist,insideBoard);
        return;
    }
    bool terrain=u_fx_mode==8 || u_fx_mode==9;
    bool actor=u_fx_mode==7 || u_fx_mode==16 || (u_fx_mode>=19 && u_fx_mode<=22 && climate.w<1.5);
    bool exterior=(u_fx_mode==0 || terrain || u_fx_mode==10) && biome.w<.5 && !any(greaterThan(u_emissive,vec3(0.)));
    // Take derivatives before the scenery cutaway can discard fragments.
    vec3 dx=dFdx(pos),dy=dFdy(pos);
    // Only actual pits remove the floor. Retiring masks no longer cut holes.
    if(!actor && arena.w>0. && pos.y>arena.y-.63 && inMask(pos.xz-arena.xz,4))discard;
    float alpha=coverAlpha(view,actor);
    if(interleavedGradient(gl_FragCoord.xy)>=alpha)discard;
    vec4 base=sceneryBase();
    vec3 geom=normalize(normal);
    vec3 n=gl_FrontFacing?geom:-geom;
    float foliage=0.;
    if(exterior)foliage=sunlitSurface(daylight,base.rgb,n,insideBoard);
    if((terrain && exterior) || u_fx_mode==23 || (u_fx_mode==17 && u_rough_metal.y<.3))
        relief(base.rgb,n,daylight,dx,dy,insideBoard);
    float wet=0.;
    if(exterior && u_fx_mode!=9 && pos.x< -28. && pos.z<26. && abs(pos.y-4.61)<.54){
        wet=(1.-smoothstep(.07,.53,abs(pos.y-4.61)))*(1.-smoothstep(.16,1.1,abs(bank(pos.xz))));
        base.rgb*=mix(vec3(1.),vec3(.47,.54,.49),wet);
    }else if(exterior && u_fx_mode!=9 && abs(pos.y+.36)<.24){
        wet=(1.-smoothstep(.035,.24,abs(pos.y+.36)))*(1.-smoothstep(.69,.98,n.y));
        base.rgb*=mix(vec3(1.),vec3(.54,.61,.58),wet);
    }
#endif
    float ndl=max(dot(n,sun),0.);
    float light=visibility(gl_FrontFacing?geom:-geom);
    float metal=u_rough_metal.y;
    float rough=u_rough_metal.x;
#ifndef HERO
    float glaze=exterior?rain*smoothstep(.57,.96,n.y)*(1.-.88*foliage):0.;
    base.rgb*=1.-glaze*.31;
    rough=mix(rough,.22,max(wet,glaze));
#endif
    vec3 sky=mix(vec3(.31,.185,.115),vec3(.29,.46,.71),n.y*.5+.5);
    sky=mix(sky,vec3(.13,.16,.32),biome.w)*skyLight;
#ifdef HERO
    vec3 lit=base.rgb*celLight(sky,daylight,ndl*light)*(1.-metal*.42);
#else
    if(exterior){
        float cavity=(1.-light)*(.34+.66*(1.-max(n.y,0.)));
        sky*=mix(vec3(1.),vec3(.56,.72,.92),cavity);
    }
    vec3 diffuse=actor?celLight(sky,daylight,ndl*light):sky+light*ndl*daylight;
    vec3 lit=base.rgb*diffuse*(1.-metal*.42);
#endif
    vec3 halfDir=normalize(v+sun);
    lit=specular(lit,base.rgb,n,halfDir,metal,rough,light,ndl);
    float rim=fourth(1.-clamp(dot(n,v),0.,1.));
    float back=smoothstep(-.4,.74,dot(-v,sun));
    lit+=daylight*light*rim*(.06+.27*back)*(.35+.65*ndl);
#ifdef HERO
    lit+=vec3(1.,.62,.16)*rim*light*(.05+.28*ndl);
    lit+=.22*satinBand(halfDir,mask.g,light)*daylight;
#else
    if(glaze>0.){
        vec3 R=reflect(-v,n);
        float a=max(0.,dot(R,sun));
        float a3=a*a*a,a12=fourth(a3);
        float pixel=max(length(dx),length(dy));
        lit+=glaze*(skyLight*vec3(.35,.52,.79)*(.045+.39*rim)
            +daylight*light*fourth(a12)*a3*a3
            +vec3(.21,.31,.4)*dropRings(pixel));
    }
    if(!actor)lit+=skyLight*vec3(1.,.86,.57)*rim*(.03+.16*light)*(1.2-rough);
    lit+=foliage*rim*light*vec3(.22,.13,.025)*(.5+.5*ndl);
#endif
    lit+=lampLight(base.rgb,n,reflect(-v,n)*max(.0,1.-rough*.62));
#ifdef HERO
    lit+=base.rgb*vec3(.15,.095,.055)*(.4+.6*max(dot(n,v),0.))*(1.-metal*.65);
    lit=inkAndGlow(lit,base.rgb,v,metal,normalize(geoNorm))+u_flash*vec3(3.2,1.3,.52);
    if(u_plant_focus.w>0.)cutaway(sightLine(u_plant_focus.xyz));
#else
    if(actor){
        lit+=vec3(1.,.62,.16)*rim*light*(.05+.28*ndl);
        lit+=base.rgb*vec3(.15,.095,.055)*(.4+.6*max(dot(n,v),0.))*(1.-metal*.65);
        lit=inkAndGlow(lit,base.rgb,v,metal,geom);
    }else lit+=emission();
    lit=coastLight(lit,base.rgb,n,v,insideBoard);
    lit*=mix(.30,1.,alpha);
    if(u_fx_mode==26)lit*=.28;
    if(u_fx_mode==18)lit+=vec3(.18,1.18,.92)*(u_focus.w+rim);
#endif
    color=finishLight(lit,base.a,n,light,dist,insideBoard);
#ifdef HERO
    // The isolated turntable uses coverage alpha instead of water depth.
    if(u_plant_focus.w<0.)color.a=1.;
#endif
}
