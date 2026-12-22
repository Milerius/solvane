@fragment
fn nearest_depth(input: Screen) -> @location(0) f32 {
    let q=vec2<i32>(input.clip.xy)*2;
    let last=vec2<i32>(textureDimensions(eye_depth))-1;
    let a=textureLoad(eye_depth,q,0);
    let b=textureLoad(eye_depth,min(q+vec2<i32>(1,0),last),0);
    let c=textureLoad(eye_depth,min(q+vec2<i32>(0,1),last),0);
    let d=textureLoad(eye_depth,min(q+1,last),0);
    return max(max(a,b),max(c,d));
}

@fragment
fn reduce_depth(input: Screen) -> @location(0) f32 {
    // Mips round down. Include the final row/column for odd source sizes.
    let size=vec2<i32>(textureDimensions(pyramid));
    let q=vec2<i32>(input.clip.xy)*2;
    let count=select(vec2<i32>(2),size-q,q+vec2<i32>(3)>=size);
    var nearest=0.0;
    for (var y=0;y<count.y;y++) {
        for (var x=0;x<count.x;x++) {
            nearest=max(nearest,textureLoad(pyramid,q+vec2<i32>(x,y),0).x);
        }
    }
    return nearest;
}

fn half_position(q: vec2<i32>) -> vec3<f32> {
    let size=vec2<i32>(textureDimensions(pyramid));
    let pos=clamp(q,vec2<i32>(0),size-1);
    let z=textureLoad(pyramid,pos,0).x;
    let ray=eye_ray((vec2<f32>(pos)+0.5)/vec2<f32>(size));
    return frame.cam_pos.xyz+ray*metres(z);
}

fn shortest(q: vec2<i32>, offset: vec2<i32>, p: vec3<f32>) -> vec3<f32> {
    let a=p-half_position(q-offset);
    let b=half_position(q+offset)-p;
    return select(a,b,dot(b,b)<dot(a,a));
}

fn contact_light(p: vec3<f32>, n: vec3<f32>, z: f32) -> f32 {
    if (z>=18.0 || dot(n,frame.sun_dir.xyz)<=0.0) { return 1.0; }
    for (var i=1;i<=4;i++) {
        let q=project(p+n*0.015+frame.sun_dir.xyz*(f32(i)*0.07));
        if (any(abs(q.xy-0.5)>=vec2<f32>(0.5))) { break; }
        let d=textureLoad(eye_depth,edge_coord(q.xy,textureDimensions(eye_depth)),0);
        let gap=q.z-metres(d);
        if (d>0.0 && gap>0.018 && gap<0.18) {
            return mix(0.52,1.0,smoothstep(12.0,18.0,z));
        }
    }
    return 1.0;
}

fn horizon(at: vec2<i32>, p: vec3<f32>, eye: vec3<f32>, direction: vec2<f32>, radius: f32) -> f32 {
    var best=-1.0;
    for (var j=1;j<=4;j++) {
        let offset=vec2<i32>(round(direction*max(1.0,f32(j*j)*radius/16.0)));
        let v=half_position(at+offset)-p;
        let d2=dot(v,v);
        if (d2<0.00001 || d2>=0.4225) { continue; }
        let h=dot(eye,v)*inverseSqrt(d2);
        best=max(best,mix(h,-1.0,smoothstep(0.06,0.4225,d2)));
    }
    return acos(clamp(best,-1.0,1.0));
}

// Integral of projected cosine over a horizon arc. Reuse the projected
// normal and the parabolic wave approximation for both ends of each slice.
fn arc(h: f32, cosine_n: f32, sine_n: f32) -> f32 {
    let cos_twice=cosine(2.0*h)*cosine_n+wave(2.0*h)*sine_n;
    return 0.25*(cosine_n-cos_twice+2.0*h*sine_n);
}

fn gtao(at: vec2<i32>, p: vec3<f32>, n: vec3<f32>, z: f32) -> f32 {
    if (z>=35.0) { return 1.0; }
    let directions=array<vec2<f32>,4>(vec2<f32>(1,0),vec2<f32>(0.7071,0.7071),
        vec2<f32>(0,1),vec2<f32>(-0.7071,0.7071));
    let eye=unit(frame.cam_pos.xyz-p);
    let radius=min(32.0,0.325*camera.projection.z/max(0.1,z));
    var total=0.0;
    for (var i=0;i<4;i++) {
        let d=directions[i];
        let axis=unit(cross(eye,camera.right.xyz*d.x-camera.up.xyz*d.y));
        let projected=n-axis*dot(n,axis);
        let length_n=max(length(projected),0.0001);
        let c=clamp(dot(projected,eye)/length_n,0.0,1.0);
        let s=dot(projected,cross(axis,eye))/length_n;
        let angle=sign(s)*acos(c);
        let lo=max(-horizon(at,p,eye,-d,radius),angle-1.570796);
        let hi=min(horizon(at,p,eye,d,radius),angle+1.570796);
        total+=length_n*(arc(lo,c,s)+arc(hi,c,s));
    }
    return mix(clamp(0.25*total,0.18,1.0),1.0,smoothstep(24.0,35.0,z));
}

@fragment
fn gtao_fs(input: Screen) -> @location(0) vec4<f32> {
    let q=vec2<i32>(input.clip.xy);
    let d=textureLoad(pyramid,q,0).x;
    if (d<=0.0 || metres(d)>=35.0) { return vec4<f32>(0.5,0.5,1.0,1.0); }
    let p=world_at(input.uv,d);
    let x=shortest(q,vec2<i32>(1,0),p);
    let y=shortest(q,vec2<i32>(0,1),p);
    let n=unit(cross(y,x));
    let z=metres(d);
    return vec4<f32>(oct_encode(n),gtao(q,p,n,z),contact_light(p,n,z));
}
