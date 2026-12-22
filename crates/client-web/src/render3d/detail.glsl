// Two straight, linear RGBA layers per material on the reserved array unit.
// A zero-initialized AO tail becomes nonzero only at the end of a complete pair.
uniform highp sampler2DArray pbr;

// The GL programs link before the optional release arrives. Keep the nine
// WebP bases in Fast slot order, checked against both manifests in Node.
vec3 detailDye(int id,vec4 xy){
    const mat3 basis[9]=mat3[9](
        mat3(0.4938,0.4096,0.3869,0.5086,0.4341,0.1439,-0.0885,0.0287,0.2262),
        mat3(0.3686,0.0708,-0.0049,0.7132,0.7673,0.5196,-0.1524,0.0383,0.1526),
        mat3(0.3294,0.1928,0.1166,0.8728,0.5656,0.2167,-0.2077,0.1955,0.3262),
        mat3(0.3283,0.3670,0.2047,0.6362,0.5999,0.5404,0.0742,-0.0679,-0.0120),
        mat3(0.6546,0.3946,0.2752,0.3082,0.5296,0.5281,0.0901,0.0253,-0.0780),
        mat3(0.2726,0.1511,0.2084,0.6192,0.6005,0.3133,0.1820,-0.0981,-0.1715),
        mat3(0.1329,0.1507,0.1267,0.4956,0.6631,0.2477,0.2404,-0.1667,-0.0349),
        mat3(0.5203,0.5592,0.2792,0.4766,0.1643,0.3477,0.0060,0.1839,-0.0951),
        mat3(0.3104,0.0180,-0.0724,0.8268,0.7181,0.4221,-0.2221,0.1002,0.2645)
    );
    vec3 srgb=clamp(basis[id]*vec3(1.,xy.a,xy.b),0.,1.);
    return srgb*(.0125229+srgb*(.6821711+.305306*srgb));
}

// Columns follow increasing texture U and V. Baked positive normal Y
// points up the image, in the opposite direction to increasing V.
mat2x3 detailBasis(vec2 gx,vec2 gy,vec3 dx,vec3 dy){
    vec3 u=dx*gy.y-dy*gx.y,v=dy*gx.x-dx*gy.x;
    vec2 scale=inversesqrt(max(vec2(1.e-24),vec2(dot(u,u),dot(v,v))));
    return mat2x3(u*scale.x,v*scale.y)*sign(gx.x*gy.y-gx.y*gy.x);
}

vec3 tilt(vec3 n,vec2 xy,mat2x3 axes){
    vec2 d=vec2(2.,-2.)*(xy-.5);
    vec3 h=axes*d*inversesqrt(max(.15,1.-dot(d,d)));
    return normalize(n+h-n*dot(n,h));
}

// Keep droplets attached to the swaying blade. Fade them before a pixel
// spans the cell to keep rain from sparkling in the distant canopy.
float dew(vec2 uv,vec2 gx,vec2 gy,mat2x3 axes,vec3 n,vec3 v){
    float radius=146.*max(length(gx),length(gy));
    if(rain<=.01 || radius>=.46)return 0.;
    vec2 cell=146.*uv;
    float seed=fract(52.982*fract(dot(floor(cell),vec2(.06711,.00584))));
    vec2 q=fract(cell)-.25-.5*fract(seed*vec2(13.,71.));
    vec3 drop=normalize(n+3.8*axes*q);
    float h=fourth(max(0.,dot(drop,normalize(sun+v))));
    return rain*fourth(h*h)*smoothstep(0.,.036,.036-dot(q,q))
        *smoothstep(.5,.84,seed)*(1.-smoothstep(.12,.46,radius));
}

vec2 detailOffset(int id,mat2x3 axes,vec3 eye,vec3 n){
    if(id<3 || id==7 || dot(eye,eye)>=100.)return vec2(0.);
    const float depth[6]=float[6](.01458,.00296,.02738,.01576,0.,.01056);
    vec3 v=normalize(eye);
    float z=dot(v,n);
    float fade=(1.-smoothstep(36.,100.,dot(eye,eye)))*smoothstep(.22,.42,z);
    return (v*axes)*(depth[id-3]*fade/max(.52,z));
}

bool detailPair(int id,vec2 q,vec2 dx,vec2 dy,vec2 ray,out vec4 xy,out vec4 orm){
    int layer=2*id;
    if(id<0 || layer+1>=textureSize(pbr,0).z)return false;
    int last=textureSize(pbr,0).x==512?9:10;
    if(texelFetch(pbr,ivec3(0,0,layer+1),last).r<=0.){
        if(texelFetch(pbr,ivec3(0,0,layer+1),last-1).r<=0.)return false;
        xy=textureLod(pbr,vec3(q,float(layer)),float(last-6));
        orm=textureLod(pbr,vec3(q,float(layer+1)),float(last-6));
        return true;
    }
    if(dot(ray,ray)>0.){
        float height=textureGrad(pbr,vec3(q,float(layer+1)),dx,dy).a;
        q+=ray*(height-1.);
    }
    xy=textureGrad(pbr,vec3(q,float(layer)),dx,dy);
    orm=textureGrad(pbr,vec3(q,float(layer+1)),dx,dy);
    return true;
}
