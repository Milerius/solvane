// Ascending and descending masks with ordered edges on both renderers.
float rise(float a,float b,float x){return smoothstep(a,b,x);}
float fall(float a,float b,float x){return 1.-rise(a,b,x);}
float sat(float x){return clamp(x,0.,1.);}

// Two straight, linear RGBA layers per material on the reserved array unit.
// A zero-initialized AO tail becomes nonzero only at the end of a complete pair.
uniform highp sampler2DArray pbr;

// The GL programs link before the optional release arrives. Keep the nine
// WebP bases in Fast slot order, checked against both manifests in Node.
vec3 dyeRGB(int id,vec4 xy){
    const mat3 basis[9]=mat3[9](
        mat3(.4938,.4096,.3869,.5086,.4341,.1439,-.0885,.0287,.2262),
        mat3(.3686,.0708,-.0049,.7132,.7673,.5196,-.1524,.0383,.1526),
        mat3(.3294,.1928,.1166,.8728,.5656,.2167,-.2077,.1955,.3262),
        mat3(.3283,.367,.2047,.6362,.5999,.5404,.0742,-.0679,-.012),
        mat3(.6546,.3946,.2752,.3082,.5296,.5281,.0901,.0253,-.078),
        mat3(.2726,.1511,.2084,.6192,.6005,.3133,.182,-.0981,-.1715),
        mat3(.1329,.1507,.1267,.4956,.6631,.2477,.2404,-.1667,-.0349),
        mat3(.5203,.5592,.2792,.4766,.1643,.3477,.006,.1839,-.0951),
        mat3(.3104,.018,-.0724,.8268,.7181,.4221,-.2221,.1002,.2645)
    );
    vec3 c=clamp(basis[id]*vec3(1.,xy.a,xy.b),0.,1.);
    return c*(.0125229+c*(.6821711+.305306*c));
}

// Columns follow increasing texture U and V. Baked positive normal Y
// points up the image, in the opposite direction to increasing V.
mat2x3 basisUV(vec2 gx,vec2 gy,vec3 dx,vec3 dy){
    vec3 u=dx*gy.y-dy*gx.y,v=dy*gx.x-dx*gy.x;
    vec2 s=inversesqrt(max(vec2(1.e-24),vec2(dot(u,u),dot(v,v))));
    return mat2x3(u*s.x,v*s.y)*sign(gx.x*gy.y-gx.y*gy.x);
}

vec3 tilt(vec3 n,vec2 xy,mat2x3 m){
    vec2 d=vec2(2.,-2.)*(xy-.5);
    vec3 h=m*d*inversesqrt(max(.15,1.-dot(d,d)));
    return normalize(n+h-n*dot(n,h));
}

// Keep droplets attached to the swaying blade. Fade them before a pixel
// spans the cell to keep rain from sparkling in the distant canopy.
float dew(vec2 uv,vec2 gx,vec2 gy,mat2x3 m,vec3 n,vec3 v){
    float r=146.*max(length(gx),length(gy));
    if(rain<=.01 || r>=.46)return 0.;
    vec2 cell=146.*uv;
    float seed=fract(52.982*fract(dot(floor(cell),vec2(.06711,.00584))));
    vec2 q=fract(cell)-.25-.5*fract(seed*vec2(13.,71.));
    vec3 drop=normalize(n+3.8*m*q);
    float h=fourth(max(0.,dot(drop,normalize(sun+v))));
    return rain*fourth(h*h)*rise(0.,.036,.036-dot(q,q))
        *rise(.5,.84,seed)*fall(.12,.46,r);
}

vec2 parallax(int id,mat2x3 m,vec3 eye,vec3 n){
    if(id<3 || id==7 || dot(eye,eye)>=100.)return vec2(0.);
    const float depth[6]=float[6](.01458,.00296,.02738,.01576,0.,.01056);
    vec3 v=normalize(eye);
    float z=dot(v,n),fade=fall(36.,100.,dot(eye,eye))*rise(.22,.42,z);
    return (v*m)*(depth[id-3]*fade/max(.52,z));
}

bool maps(int id,vec2 q,vec2 dx,vec2 dy,vec2 ray,out vec4 xy,out vec4 orm){
    ivec3 size=textureSize(pbr,0);
    int i=id*2,last=size.x==512?9:10;
    if(id<0 || i+1>=size.z)return false;
    ivec3 tail=ivec3(0,0,i+1);
    if(texelFetch(pbr,tail,last).r<=0.){
        if(texelFetch(pbr,tail,last-1).r<=0.)return false;
        float mip=float(last-6);
        xy=textureLod(pbr,vec3(q,i),mip);
        orm=textureLod(pbr,vec3(q,i+1),mip);
        return true;
    }
    if(dot(ray,ray)>0.)q+=ray*(textureGrad(pbr,vec3(q,i+1),dx,dy).a-1.);
    xy=textureGrad(pbr,vec3(q,i),dx,dy);
    orm=textureGrad(pbr,vec3(q,i+1),dx,dy);
    return true;
}

// A continuous field in metres. No UV seam or camera-relative seeds.
float hash2(vec2 a){
    vec3 v=fract(a.xyx*vec3(.1031,.11369,.13787)),b=v+dot(v,v.yzx+19.19);
    return fract((b.x+b.y)*b.z);
}

float wash(vec2 q){
    vec2 p=floor(q),s=smoothstep(vec2(0),vec2(1),fract(q));
    float a=mix(hash2(p),hash2(p+vec2(1,0)),s.x),b=mix(hash2(p+vec2(0,1)),hash2(p+1.),s.x);
    return mix(a,b,s.y);
}

// Pointed strokes shared by the nursery and the larger mainland crowns.
float stroke(vec2 q,float px){
    float seed=hash2(floor(q));
    vec2 d=fract(q)-.39-.22*fract(vec2(5.73,13.07)*seed);
    float a=seed*3.141593;
    vec2 dir=vec2(cos(a),sin(a));
    float u=dot(d,dir),v=dot(d,vec2(-dir.y,dir.x))+.27*u*u;
    float edge=7.24*u*u+5.23*abs(v),aa=clamp(1.59*px,.046,.64);
    float mask=fall(.94-aa,.94+aa,edge),vein=fall(0.,.032+px,abs(v));
    return mask*(.81*fract(17.39*seed)-.53+.42*rise(-aa,aa,6.*v)+.13*vein);
}
