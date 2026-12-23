// @part world_geometry
struct WorldVertex {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) pigment: vec4<f32>,
}

struct WorldPixel {
    @invariant @builtin(position) clip: vec4<f32>,
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) pigment: vec3<f32>,
    @location(3) @interpolate(flat) id: u32,
}

// Mode 10 is foliage. Low leaves share the hero's ground, crowns their own root.
fn placed(id: u32, position: vec3<f32>) -> vec3<f32> {
    let model = model_matrix(id);
    let p = (model * vec4<f32>(position,1.0)).xyz;
    if (surfaces[id].finish.z == 25.0) {
        let phase = 2.31*frame.u_time.x+1.79*p.y+0.65*p.x;
        return p+vec3<f32>(0,0,0.049*wave(phase)+0.016*wave(2.2*phase));
    }
    if (surfaces[id].finish.z != 10.0) { return p; }
    let crown = p.y-player.y > 1.45;
    return wind(p,p.y-select(player.y,model[3].y-1.6,crown),crown);
}

@vertex
fn world_vs(input: WorldVertex, @builtin(instance_index) i: u32) -> WorldPixel {
    let id = instance_ids[i];
    let p = placed(id,input.position);
    let n = geometric(basis(model_matrix(id)),input.normal);
    return WorldPixel(frame.view_proj*vec4<f32>(p,1.0), p, n, input.pigment.rgb, id);
}

@vertex
fn world_shadow(@location(0) pos: vec3<f32>, @builtin(instance_index) i: u32) -> @invariant @builtin(position) vec4<f32> {
    return frame.light_vp * vec4<f32>(placed(instance_ids[i],pos),1.0);
}

fn canopy(pos: vec2<f32>) -> f32 {
    let t = frame.u_time.z*0.25;
    let p = pos + vec2<f32>(0.52,-0.31)*t;
    let breeze = vec2<f32>(wave(1.37*p.y+t),wave(1.81*p.x-0.74*t));
    let seed = mat2x2<f32>(1.7,-0.93,1.1,1.56)*p+breeze;
    let crown = vec2<f32>(wave(seed.x),wave(seed.y));
    let gaps = p*vec2<f32>(5.43,4.87)+1.9*breeze+crown+1.570796;
    return smoothstep(-0.55,0.51,crown.x*crown.y+0.54*wave(gaps.x)*wave(gaps.y));
}

// A continuous field in metres. No UV seam or camera-relative seeds.
fn rock_seed(a: vec2<f32>) -> f32 {
    let v = fract(a.xyx*vec3<f32>(0.1031,0.11369,0.13787));
    let b = v + dot(v,v.yzx+19.19);
    return fract((b.x+b.y)*b.z);
}

fn wash(q: vec2<f32>) -> f32 {
    let p = floor(q);
    let s = smoothstep(vec2<f32>(0),vec2<f32>(1),fract(q));
    let a = mix(rock_seed(p),rock_seed(p+vec2<f32>(1,0)),s.x);
    let b = mix(rock_seed(p+vec2<f32>(0,1)),rock_seed(p+1.0),s.x);
    return mix(a,b,s.y);
}

// Curved midrib and a pointed leaf outline. Jitter the axis and centre per cell.
fn stroke(q: vec2<f32>, pixel: f32) -> f32 {
    let seed = rock_seed(floor(q));
    let delta = fract(q)-0.39-0.22*fract(vec2<f32>(5.73,13.07)*seed);
    let angle = seed*3.141593;
    let axis = vec2<f32>(cosine(angle),wave(angle));
    let u = dot(delta,axis);
    let v = dot(delta,vec2<f32>(-axis.y,axis.x))+0.27*u*u;
    let edge = 7.24*u*u+5.23*abs(v);
    let aa = clamp(1.59*pixel,0.046,0.64);
    let shape = 1.0-smoothstep(0.94-aa,0.94+aa,edge);
    let vein = 1.0-smoothstep(0.0,0.032+pixel,abs(v));
    return shape*(0.81*fract(17.39*seed)-0.53+0.42*smoothstep(-aa,aa,6.0*v)+0.13*vein);
}

// Staggered broad and fine leaves. Each chart is fixed to a pair of axes
// in the rest pose so moving the eye never slides a stroke along a branch.
fn leaf_chart(q: vec2<f32>, pixel: f32) -> f32 {
    let a = vec2<f32>(q.x+0.38*q.y,q.y-0.38*q.x)*3.56;
    let b = vec2<f32>(q.x-0.68*q.y,q.y+0.68*q.x)*5.97;
    let broad = stroke(a,pixel*3.8)+0.87*stroke(a.yx+0.5,pixel*3.8);
    let fine = stroke(b,pixel*7.2)+0.69*stroke(b.yx+0.5,pixel*7.2);
    return broad*(1.0-smoothstep(0.048,0.134,pixel))+fine*(1.0-smoothstep(0.017,0.064,pixel));
}

fn leaf_charts(p: vec3<f32>, n: vec3<f32>, face: vec3<f32>, pixel: f32) -> f32 {
    // A bent lighting normal may be tangent to the actual brush plane.
    // Fade that projection completely before it can stretch into streaks.
    let plane = abs(face)/max(length(face),1e-14);
    let axis = sqrt(plane)*(0.57+0.43*abs(n));
    let w = axis*axis*axis*axis;
    let weight = w/max(dot(w,vec3<f32>(1)),0.0001);
    var flecks = 0.0;
    if (weight.x>0.015) { flecks += weight.x*leaf_chart(p.zy,pixel); }
    if (weight.y>0.015) { flecks += weight.y*leaf_chart(p.xz,pixel); }
    if (weight.z>0.015) { flecks += weight.z*leaf_chart(p.xy,pixel); }
    return flecks;
}

struct Land {
    sod: f32,
    cobble: f32,
    cliff: f32,
    wear: f32,
    weights: vec3<f32>,
}

// Use the triangle plane for masonry eligibility. A smoothed vertex normal
// belongs to adjoining faces too, and can hide a surprisingly steep grade.
fn terrain_cover(n: vec3<f32>, dx: vec3<f32>, dy: vec3<f32>, dye: vec3<f32>, outside: bool) -> Land {
    let a = abs(cross(dx,dy));
    let level = max(a.x,a.z) < a.y*0.0015 && n.y>0.72;
    let face = a/max(length(a),1e-14);
    let grade = 1.0-face.y;
    let slope = max(grade,min(1.0-n.y,0.044+1.6*grade));
    let bluff = smoothstep(0.048,0.31,slope);
    let grass = smoothstep(-0.044,0.049,dye.g-max(dye.r,dye.b));
    let traffic = smoothstep(0.025,0.205,dye.r-dye.g);
    // The survey marks an earth shoulder in neutral pigment where a flat
    // terrace ends. Fade out the last fragments of mortar before the grade.
    let flagstone = smoothstep(0.018,0.147,dye.r-dye.g);
    let cover = select(0.0,flagstone,level);
    let w = n*n*n*n;
    let weights = w/max(0.0001,dot(w,vec3<f32>(1)));
    if (!outside) {
        let leaf = dye.g>max(dye.r,dye.b)+0.018;
        return Land(select(0.0,1.0,leaf),select(1.0,0.0,leaf),0.0,0.0,weights);
    }
    // A rounded crest can have an almost vertical lighting normal over
    // a steep bank. Fade its top chart with the actual geometric grade.
    let cap = 1.0-0.84*smoothstep(0.047,0.31,grade);
    let rock = sqrt(face)*(0.55+0.45*abs(n))*vec3<f32>(1,cap,1);
    let r = rock*rock*rock*rock;
    let triplane = r/max(0.0001,dot(r,vec3<f32>(1)));
    return Land(grass,cover,bluff,traffic,mix(vec3<f32>(0,1,0),triplane,bluff));
}

// Dip and fine bedding are continuous across both vertical charts. Filter
// the minor seams as well as the grain before either becomes subpixel.
fn bedding(p: vec3<f32>, pixel: f32) -> vec2<f32> {
    let dip = p.y+dot(p.xz,vec2<f32>(0.086,-0.063))+0.23*wash(p.xz*0.39);
    let broad = wave(14.8*dip+1.9*wave(4.3*dip));
    let sharp = wave(48.7*dip+1.2*broad)*(1.0-smoothstep(0.019,0.077,pixel));
    let seam = smoothstep(0.49,1.0,broad+0.21*sharp);
    return vec2<f32>(1.0-0.31*seam+0.081*sharp,0.16*broad+0.08*sharp);
}

struct Relief {
    color: vec3<f32>,
    slope: vec3<f32>,
    ao: f32,
}

fn gravel(q: vec2<f32>, pixel: f32) -> f32 {
    // Jittered chips catch the light on one edge and occlude the downhill side.
    let tiles = vec2<f32>(q.x+0.37*q.y,q.y-0.37*q.x)*9.4;
    let seed = rock_seed(floor(tiles));
    let offset = fract(tiles)-0.25-0.5*fract(vec2<f32>(7.9,11.31)*seed);
    let r = length(offset*vec2<f32>(0.91,1.31))-0.11-0.13*seed;
    let aa = clamp(5.4*pixel,0.02,0.19);
    let edge = (1.0-smoothstep(-aa,aa,r))*(1.0-smoothstep(0.018,0.067,pixel));
    return edge*(smoothstep(-0.15,0.095,offset.x-offset.y)-0.47)*(0.83*smoothstep(0.31,0.87,seed));
}

fn chisel(p: vec3<f32>, ink: vec3<f32>, pixel: f32) -> vec3<f32> {
    let q = p.xz+vec2<f32>(0.84,0.72)*p.y;
    let small = (wash(q*21.0)-0.5)*(1.0-smoothstep(0.013,0.053,pixel));
    let pore = (wash(q*73.0)-0.5)*(1.0-smoothstep(0.003,0.021,pixel));
    let grit = 0.87+0.169*wash(q*2.7)+0.193*small+0.38*pore;
    let warm = smoothstep(0.048,0.13,ink.r-ink.g)*(1.0-smoothstep(0.19,0.42,ink.g));
    let rings = dot(p.xz,vec2<f32>(51.9,71.3))+2.7*wash(p.xz*4.9+p.y*0.46);
    let fibre = wave(rings+1.74*wave(rings*0.46+p.y*4.1))+0.47*wave(2.07*rings);
    let grain = 1.0+0.165*fibre*(1.0-smoothstep(0.011,0.065,pixel));
    return ink*grit*mix(1.0,grain,warm);
}

fn landscape(p: vec3<f32>, pixel: f32, ground_ink: vec3<f32>, land: Land, rock: Relief) -> Relief {
    let q = vec2<f32>(0.82*p.x+0.57*p.z,0.82*p.z-0.57*p.x)+vec2<f32>(0.63,-0.31)*p.y;
    let town = wash(q*0.074+vec2<f32>(7.1,2.4));
    let yard = wash(q*0.64+town);
    let close = 1.0-smoothstep(0.008,0.041,pixel);
    let grit = (wash(q*24.0+yard)-0.5)*close;
    let chips = (wash(q*5.7)-0.5)*(1.0-smoothstep(0.04,0.17,pixel));
    let path = land.wear*smoothstep(0.21,0.85,yard+chips*0.39);
    let stain = mix(vec3<f32>(0.72,0.79,0.91),vec3<f32>(1.16,1.035,0.88),town);
    let joint = 1.0-smoothstep(0.62,0.97,rock.ao);
    let verge = smoothstep(0.12,0.91,1.0-land.wear+0.37*chips+0.32*yard);
    let lichen = mix(vec3<f32>(0.142,0.086,0.043),vec3<f32>(0.081,0.144,0.043),verge);
    let patina = joint*(0.16+0.65*verge)*(1.0-0.57*path);
    let scuff = mix(rock.color,ground_ink,0.64*path);
    let slab = mix(scuff,lichen,patina)*(0.84+0.18*yard+0.17*grit);
    let turf = mix(ground_ink,rock.color,0.62*(1.0-smoothstep(0.0,0.038,land.cobble)))*vec3<f32>(0.81,0.89,0.84);
    let soil = mix(vec3<f32>(0.196,0.14,0.081),vec3<f32>(0.403,0.299,0.182),
                   saturate(0.24+0.28*yard+0.25*path+0.34*chips+0.66*grit));
    let grass = smoothstep(0.01,0.99,land.sod+0.28*chips+0.12*grit);
    let scree = soil*(1.0+0.94*gravel(q+0.19*chips,pixel));
    let trail = mix(scree,turf,grass)*(0.87+0.24*yard+0.16*chips+0.36*grit);
    let road = mix(trail,slab,smoothstep(0.04,0.91,land.cobble+chips*0.19*land.cobble));
    let fault = bedding(p,pixel);
    let ledge = mix(rock.color,ground_ink,0.18)*fault.x*(0.81+0.31*yard+0.17*grit);
    let color = mix(road,ledge,land.cliff)*stain;
    let rake = max(land.cliff,max(land.cobble,grass*(1.0-smoothstep(0.0,0.04,land.cobble))));
    let detail = rake*mix(0.76,1.0,close)*(1.0-0.46*path*land.cobble);
    let slope = rock.slope*detail+vec3<f32>(0.067*grit,fault.y*land.cliff,0.049*chips);
    // The generator paints low-value soil under the actual roots and footings.
    let contact = smoothstep(0.024,0.16,max(ground_ink.r,ground_ink.g));
    return Relief(color*(0.61+0.39*contact),slope,mix(1.0,rock.ao,rake));
}

fn tree_space(point: vec3<f32>) -> vec3<f32> {
    // Undo the leading displacement of a wind-blown crown before painting.
    let time = frame.u_time.z;
    let phase = dot(point.xz,vec2<f32>(0.73,0.41))+1.64*time;
    let gust = 0.65+0.35*wave(0.81*time+dot(point.xz,vec2<f32>(0.31,-0.28)));
    let sway = vec3<f32>(wave(phase)+0.32*wave(2.37*phase),0.0,0.62*cosine(0.87*phase));
    return point-0.093*gust*sway;
}

// Carve small pockets out of the outermost layer of leaves. Cull a pocket
// in both depth and colour and close it as it approaches a pixel across.
fn leaf_gap(p: vec3<f32>, n: vec3<f32>, v: vec3<f32>, area: vec3<f32>) -> bool {
    // At a silhouette the tangent footprint diverges. Project onto the
    // eye plane so an edge still frays when the face is nearly edge-on.
    let pixel = 2.35*sqrt(abs(dot(area,v)));
    let grazing = abs(dot(area,v))/max(length(area),1e-14);
    let facing = abs(dot(n,v));
    let rim = 1.0-smoothstep(0.146,0.836,min(facing,0.057+1.52*grazing+0.29*facing));
    let band = (1.0-smoothstep(0.045,0.117,pixel))*rim;
    if (band<0.08) { return false; }
    let q = p.xy+vec2<f32>(0.62,0.39)*p.z;
    let r = p.zy+vec2<f32>(0.29,-0.73)*p.x;
    let bud = 0.51*wash(q*5.79)+0.49*wash(r*6.01);
    let twig = wash((q+0.53*r)*2.46);
    let fray = (wash(13.13*r)-0.5)*(1.0-smoothstep(0.019,0.057,pixel));
    return bud+0.29*(twig-0.5)+0.44*fray < 0.59*band;
}

fn leaf_wash(point: vec3<f32>, n: vec3<f32>, face: vec3<f32>, c: vec3<f32>, pixel: f32) -> vec3<f32> {
    let p = tree_space(point);
    let fade = 1.0-smoothstep(0.022,0.11,pixel);
    let flecks = leaf_charts(p,n,face,pixel);
    let lobes = 0.57*wash(p.xz*1.83)+0.43*wash(p.xy*1.93+p.z*0.49);
    let spiral = wash(p.xz*4.92+p.y*2.33);
    let indent = smoothstep(0.39,0.84,0.26+0.73*lobes+0.46*(spiral-0.5)+0.21*flecks);
    let tone = lobes+0.43*(wash(p.zy*7.17+p.x*0.92)-0.5)*fade+0.57*flecks;
    let sky = smoothstep(-0.49,1.12,0.46*n.y+0.45*dot(n,frame.sun_dir.xyz)+0.83*(tone-0.5)+0.18*indent);
    let shade = mix(vec3<f32>(0.26,0.68,1.48),vec3<f32>(1.02,0.99,0.67),sky);
    let olive = smoothstep(0.011,0.094,c.g-c.r);
    let tip = mix(vec3<f32>(0.11,0.063,0.069),vec3<f32>(0.108,0.098,0.023),olive);
    let bounce = (1.0-sky)*mix(vec3<f32>(0.018,0.006,0.021),vec3<f32>(0.002,0.025,0.036),olive);
    let canopy = c*shade+bounce+tip*sky*sky*smoothstep(-0.16,0.29,flecks);
    return canopy*clamp(0.29+0.47*tone+0.53*indent+0.84*flecks,0.21,1.84);
}

// Derive gradients before atlas wrapping. Tangent +Y points up the PNG.
fn plane(p: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, u: vec3<f32>, v: vec3<f32>,
         origin: vec2<f32>, rate: f32, base: vec3<f32>, strength: f32) -> Relief {
    let uv = origin+0.01+0.48*fract(p*rate);
    let gx = dx*(0.48*rate);
    let gy = dy*(0.48*rate);
    let dye = textureSampleGrad(terrain_albedo,linear_repeat,uv,gx,gy);
    let detail = textureSampleGrad(terrain_normal_ao,linear_repeat,uv,gx,gy);
    let amount = dye.a*detail.a;
    let rgb = mix(base,to_linear(dye.rgb),strength*amount)*mix(1.0,detail.b,0.74*amount);
    let tilt = detail.rg*2.0-1.0;
    return Relief(rgb, (u*tilt.x + v*tilt.y)*(0.68*amount),detail.b);
}

fn triplanar(p: vec3<f32>, n: vec3<f32>, dx: vec3<f32>, dy: vec3<f32>,
             base: vec3<f32>, wood: bool, land: Land) -> Relief {
    let meadow = !wood && land.cobble < 0.04;
    let tile = select(vec2<f32>(0.5,0.0),vec2<f32>(0.0),meadow);
    let origin = select(tile,vec2<f32>(0.5),wood);
    let rate = select(select(0.34,0.46,meadow),0.32,wood);
    let strength = select(select(0.28*smoothstep(0.04,0.31,base.r),0.52,meadow),0.42,wood);
    let x = vec3<f32>(1,0,0);
    let y = vec3<f32>(0,1,0);
    let z = vec3<f32>(0,0,1);
    let cliff = vec2<f32>(0.0,0.5);
    let flip = vec2<f32>(1.0,-1.0);
    let weights = land.weights;
    var result = Relief(vec3<f32>(0),vec3<f32>(0),0.0);
    if (weights.x > 0.0001) {
        let r = plane(p.zy*flip,dx.zy*flip,dy.zy*flip,z,y,cliff,0.21,base,0.46);
        result.color += r.color*weights.x;
        result.slope += r.slope*weights.x;
        result.ao += r.ao*weights.x;
    }
    if (weights.y > 0.0001) {
        let r = plane(p.xz,dx.xz,dy.xz,x,-z,origin,rate,base,strength);
        result.color += r.color*weights.y;
        result.slope += r.slope*weights.y;
        result.ao += r.ao*weights.y;
    }
    if (weights.z > 0.0001) {
        let r = plane(p.xy*flip,dx.xy*flip,dy.xy*flip,x,y,cliff,0.21,base,0.46);
        result.color += r.color*weights.z;
        result.slope += r.slope*weights.z;
        result.ao += r.ao*weights.z;
    }
    return result;
}

fn aperture(fighter: vec3<f32>, clip: vec4<f32>, radius: vec2<f32>) -> f32 {
    if (fighter.z <= clip.w+0.02) { return 1.0; }
    let v = (clip.xy/clip.w-fighter.xy)*fighter.z/radius;
    return smoothstep(0.45,1.0,dot(v,v));
}

fn cover_alpha(p: vec3<f32>, mode: f32) -> f32 {
    if (mode == 18.0 || mode == 19.0 || mode == 23.0 || mode == 24.0) { return 1.0; }
    let a = frame.arena;
    let delta = p.xz-a.xz;
    var alpha = 1.0;
    if (a.w != 0.0 && p.y > a.y+0.55) {
        let view = frame.cam_pos.xyz-p;
        let projected = delta + view.xz*(a.y-p.y)/max(0.1,view.y);
        let front = max(abs(delta.x),abs(delta.y))<9.5 && dot(delta,frame.cam_ray_inv_dist.xz)>0.5;
        if (((mode == 17.0 || mode == 25.0) && front) || in_arena_mask(projected,0u)) {
            alpha = frame.combat_fx.y;
        }
    }
    // Island props standing on playable tiles yield with the lights.
    if (a.w != 0.0 && frame.climate.w < 1.5 && mode < 17.0 && p.y > a.y+0.04 && in_arena_mask(delta,0u)) {
        let view = frame.cam_pos.xyz-p;
        if (in_arena_mask(delta+view.xz*(a.y-p.y)/max(0.1,view.y),0u)) { alpha = 1.0-frame.combat_fx.x; }
    }
    if (frame.combat_fx.w>0.0 && (mode>=17.0 || a.w>0.0)) {
        // clip.w is linear eye distance on classic, GL and reverse Z. Project
        // the fighter radius in each axis, independent of resolution and zoom.
        let clip = frame.view_proj*vec4<f32>(p,1.0);
        let m = transpose(frame.view_proj);
        let radius = frame.combat_fx.w*vec2<f32>(length(cross(m[0].xyz,m[3].xyz)),
                                                length(cross(m[1].xyz,m[3].xyz)));
        alpha *= min(aperture(frame.arena_rows[3].yzw,clip,radius),
                     aperture(frame.arena_rows[7].yzw,clip,radius));
    }
    return alpha;
}

// The classic colour pass and Cinema depth prepass share a pixel-stable
// pattern. Retiring masks no longer open pit floors.
fn arena_cut(p: vec3<f32>, pixel: vec2<f32>, mode: f32) -> bool {
    let a = frame.arena;
    if (a.w > 0.0 && p.y > a.y-0.63 && in_arena_mask(p.xz-a.xz,4u)) { return true; }
    let ign = fract(52.982 * fract(dot(pixel,vec2<f32>(0.06711056,0.00583715))));
    return ign >= cover_alpha(p,mode);
}

fn coast_light(light: vec3<f32>, p: vec3<f32>, base: vec3<f32>, n: vec3<f32>, v: vec3<f32>,
               mode: f32) -> vec3<f32> {
    if (mode == 24.0) {
        let t = frame.u_time.x*0.53;
        let swell = wave(p.x*0.86+p.z*1.12+t)+0.43*wave(p.z*3.71-t);
        let crest = smoothstep(0.86,1.43,swell);
        let sea = mix(vec3<f32>(0.015,0.125,0.208),vec3<f32>(0.082,0.42,0.46),crest);
        let mist = smoothstep(18.0,48.0,distance(focus().xz,p.xz));
        return mix(sea,vec3<f32>(0.33,0.51,0.59),mist);
    }
    var lit = light;
    var detail = 1.0;
    if (mode == 23.0 && on_board(p)) {
        if (frame.combat_fx.z > 1.5) {
            let high = saturate((p.y-frame.arena.y)/0.6);
            return vec3<f32>(0.91,0.95,1.0)*(0.23+0.28*high)*select(1.0,0.65,abs(n.y)<0.62);
        }
        let rise = p.y-frame.arena.y;
        let trim = rise-0.2*round(5.0*rise);
        if (frame.combat_fx.z > 0.5 && trim > 0.004 && trim < 0.08 && abs(n.y) > 0.62) { detail = 0.75; }
    }
    if (frame.climate.w < 1.5) { return lit; }
    let entry = smoothstep(-11.5,-6.5,p.z);
    let boss = 1.0-smoothstep(-31.5,-26.5,p.z);
    var bounce = mix(vec3<f32>(0.65,0.52,0.41),vec3<f32>(110,143,168)/255.0,entry);
    bounce = mix(bounce,vec3<f32>(0.34,0.255,0.34),boss);
    lit = lit*mix(1.0,0.72,boss)+base*bounce*(0.36+0.11*n.y);
    // Clip the dust shaft to the visible segment from surface to camera.
    if (p.z < -36.0 || frame.cam_pos.z < -36.0) {
        let d = p.xz-vec2<f32>(0,-46);
        let along = clamp(-dot(v.xz,d)/max(0.001,dot(v.xz,v.xz)),0.0,length(frame.cam_pos.xyz-p));
        let h = p.y+along*v.y;
        let radius = 2.49-0.112*(h-3.0);
        var beam = 1.0-smoothstep(0.72,1.0,length(d+along*v.xz)/max(0.2,radius));
        beam *= smoothstep(2.94,3.8,h)*(1.0-smoothstep(9.4,10.14,h));
        let pool = (1.0-smoothstep(1.38,2.61,length(d)))*max(0.0,n.y);
        lit += vec3<f32>(1.0,0.67,0.24)*(0.14*beam+base*pool*1.62);
    }
    return lit*detail;
}

fn finish_architecture(lit: vec3<f32>, p: vec3<f32>, base: vec3<f32>, n: vec3<f32>,
                       v: vec3<f32>, mode: f32) -> vec3<f32> {
    let tint = mix(0.30,1.0,cover_alpha(p,mode));
    return coast_light(lit,p,base,n,v,mode)*tint*select(1.0,0.28,mode == 26.0);
}

fn wetness(p: vec3<f32>, up: f32) -> f32 {
    let coast = (1.0-smoothstep(0.045,0.49,abs(p.y+0.36)))*(1.0-smoothstep(0.76,1.0,up));
    let pond = (1.0-smoothstep(3.21,4.36,length(p.xz-vec2<f32>(-27,31))))*
               (1.0-smoothstep(0.07,0.62,abs(p.y-3.77)));
    let spring = (1.0-smoothstep(5.82,6.95,length(p.xz-vec2<f32>(-23,-88))))*
                 (1.0-smoothstep(0.07,0.54,abs(p.y-4.79)));
    let shore = max(coast,max(pond,spring));
    if (p.x > -28.0 || p.z > 26.0) { return shore; }
    let stream = (1.0-smoothstep(0.07,0.53,abs(p.y-4.61)))*(1.0-smoothstep(0.16,1.1,abs(bank(p.xz))));
    let rim = min(length(p.xz-vec2<f32>(-78.32,-4.0)),length(p.xz-vec2<f32>(-34.54,20.42)));
    let spill = (1.0-smoothstep(2.4,4.0,rim))*(1.0-smoothstep(4.65,5.48,p.y));
    let runs = vec2<f32>(abs(abs(p.x+45.0)-3.2),p.z+1.55);
    let spray = (1.0-smoothstep(1.59,3.8,length(runs)))*(1.0-smoothstep(11.57,12.1,p.y));
    return max(max(shore,stream),0.79*max(spill,spray));
}

fn emission(p: vec3<f32>, mode: f32, glow: vec3<f32>) -> vec3<f32> {
    let t = frame.u_time.x;
    let glass = all(abs(glow-vec3<f32>(1.0,0.44,0.07)) < vec3<f32>(0.002));
    if (mode == 3.0 || (glass && mode == 0.0 && (p.x < 0.0 || p.z > 20.0))) {
        return glow*(0.09+frame.climate.w*(2.06+0.08*wave(t*3.2+p.x)));
    }
    if (mode == 2.0) { return glow*(1.45+0.35*wave(t*1.8+p.y*0.66)); }
    if (mode == 26.0) { return vec3<f32>(0.0); }
    if (mode == 6.0) {
        return select(glow,fire_color(p.z),frame.climate.w>1.5)*(2.0+0.28*wave(t*6.5+p.y*5.0));
    }
    return glow;
}

// Shared by the classic colour pass and Cinema's opaque depth prepass.
fn scenery_cutaway(p: vec3<f32>, pixel: vec2<f32>, mode: f32) -> bool {
    if (mode >= 16.0 || frame.climate.w>1.5) { return false; }
    if (mode != 15.0) { return frame.arena.w == 0.0 && sight_line_cutaway(p,pixel,false); }
    let ray = frame.cam_ray_inv_dist;
    let subject = focus();
    let rel = p-subject;
    let depth = dot(rel,ray.xyz);
    // Keep 11 cm above the rising floor for nosings, up to the landing.
    let front = dot(rel.xz,ray.xz);
    let tread = min(3.36+0.11,subject.y-0.44+max(0.0,-0.48*rel.z));
    // Keep low furniture (desks, chairs, tables) solid; only ghost tall occluders.
    if (front <= 0.04 || p.y <= max(tread,subject.y+0.22)) { return false; }
    // Softly ghost tall foreground walls/columns without erasing furniture.
    let wall = 0.68*smoothstep(0.10,0.54,front)*smoothstep(1.75,2.35,rel.y);
    let r = length(rel-ray.xyz*depth)/max(0.25,1.0-depth*ray.w);
    let keep = max(0.35,min(1.0-wall,smoothstep(0.75,1.45,r)));
    return noise(pixel) >= keep;
}

// Batched cypress, ivy and enamel keep their own colours and normals.
fn stone_weight(base: vec3<f32>, mode: f32) -> f32 {
    let hi = max(base.r,max(base.g,base.b));
    let lo = min(base.r,min(base.g,base.b));
    let chroma = (hi-lo)/max(hi,0.001);
    return mix(select(0.62,0.72,mode==23.0),0.04,smoothstep(0.26,0.65,chroma));
}

// @part world_classic
@fragment
fn world_fs(input: WorldPixel, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    let p = input.pos;
    let dx = dpdx(p);
    let dy = dpdy(p);
    let pixel = length(fwidth(p));
    let leaves = surfaces[input.id].finish.z == 10.0;
    let geo = normalize(select(-input.normal,input.normal,front || leaves));
    let light = visibility(p,geo);
    let finish = surfaces[input.id].finish;
    let mode = finish.z;
    let clearance = finish.w;
    if ((clearance <= 0.0 && scenery_cutaway(p,input.clip.xy,mode)) || arena_cut(p,input.clip.xy,mode)) { discard; }
    let glow = surfaces[input.id].emission_zone.xyz;
    let exterior = (mode == 0.0 || mode == 8.0 || mode == 9.0 || mode == 10.0)
                && frame.biome.w < 0.5 && all(glow == vec3<f32>(0.0));
    let v = normalize(frame.cam_pos.xyz-p);
    if (leaves && leaf_gap(tree_space(p),geo,v,cross(dx,dy))) { discard; }
    let a = atmosphere();
    var key = daylight(a);
    var n = geo;
    var base = input.pigment*surfaces[input.id].color.rgb;
    var foliage = 0.0;
    var wet = 0.0;
    let detailed = !on_board(p) || frame.combat_fx.z < 1.5;
    if (detailed && (mode == 23.0 || (mode == 17.0 && finish.y < 0.3))) {
        let r = triplanar(p,n,dx,dy,base,false,terrain_cover(n,dx,dy,base,false));
        let weight = stone_weight(base,mode);
        base = mix(base,r.color,weight);
        n = normalize(n+weight*(r.slope-n*dot(n,r.slope)));
    }
    if (exterior && detailed) {
        let grass = smoothstep(0.018,0.13,base.g-max(base.r,base.b));
        foliage = max(grass,frame.biome.z*smoothstep(0.07,0.31,0.52*base.r-base.b));
        let dapple = mix(vec3<f32>(0.77,0.83,0.92),vec3<f32>(1.09,1.06,1.01),canopy(p.xz));
        key *= mix(vec3<f32>(1.0),dapple,smoothstep(0.55,0.78,n.y));
        if (mode == 8.0 || mode == 9.0) {
            let land = terrain_cover(n,dx,dy,base,mode == 8.0);
            var r = triplanar(p,n,dx,dy,base,mode == 9.0,land);
            if (mode == 8.0) { r = landscape(p,pixel,base,land,r); }
            base = r.color;
            n = normalize(n+r.slope-n*dot(n,r.slope));
            let uv = p.xz*0.052 + vec2<f32>(0.006,-0.003)*frame.u_time.z;
            key *= 1.0-0.14*textureSampleGrad(cloud_mist,linear_repeat,uv,dx.xz*0.052,dy.xz*0.052).a;
        }
        if (mode == 0.0 && finish.y<0.25) { base = chisel(p,base,pixel); }
        if (leaves) { base = leaf_wash(p,n,cross(dx,dy),base,pixel); }
        if (mode != 9.0) {
            wet = wetness(p,n.y);
            let tint = select(vec3<f32>(0.54,0.61,0.58),vec3<f32>(0.47,0.54,0.49),p.y > 4.0);
            base *= mix(vec3<f32>(1.0),tint,wet);
        }
    }
    let glaze = select(0.0,a.rain*smoothstep(0.57,0.96,n.y)*(1.0-0.88*foliage),exterior);
    base *= 1.0-0.31*glaze;
    let rough = mix(finish.x,0.22,max(wet,glaze));
    let ndl = saturate(dot(n,frame.sun_dir.xyz));
    let rim = fourth(1.0-saturate(dot(n,v)));
    let cavity = select(0.0,(1.0-light)*(1.0-0.66*max(n.y,0.0)),exterior);
    let sky = hemisphere(n,a)*mix(vec3<f32>(1.0),vec3<f32>(0.56,0.72,0.92),cavity);
    var lit = base*(sky+light*ndl*key)*(1.0-finish.y*0.42);
    if (leaves) {
        let back = saturate(dot(-frame.sun_dir.xyz,v));
        let thin = saturate(0.44-0.56*dot(n,frame.sun_dir.xyz));
        lit += sqrt(base)*key*(0.21+0.79*light)*thin*(0.09+0.46*back*back)*vec3<f32>(1.0,0.74,0.34);
    }
    lit += highlights(base,n,v,rough,finish.y,key,light,rim)*select(1.0,0.22,leaves);
    let reflected = reflect(-v,n);
    if (glaze > 0.0) {
        let h = saturate(dot(reflected,frame.sun_dir.xyz));
        let h16 = fourth(fourth(h));
        let drops = drop_rings(p.xz,max(length(dx),length(dy)),a.rain);
        lit += glaze*(ambient(a)*vec3<f32>(0.35,0.52,0.79)*(0.045+0.39*rim)
            + key*light*(h16*h16*h16*fourth(h)*h*h) + vec3<f32>(0.21,0.31,0.4)*drops);
    }
    lit += ambient(a)*vec3<f32>(1.0,0.86,0.57)*rim*(0.03+0.16*light)*(1.2-rough);
    lit += foliage*rim*light*vec3<f32>(0.22,0.13,0.025)*(0.5+0.5*ndl);
    lit += lamp_light(p,base,n,reflected*(1.0-rough*0.62)) + emission(p,mode,glow);
    lit = finish_architecture(lit,p,base,n,v,mode);
    if (mode == 18.0) { lit += vec3<f32>(0.18,1.18,0.92)*(1.12+0.35*wave(4.0*frame.u_time.x)+rim); }
    let color = finish_light(lit,p,input.clip.xy,n,light,a);
    // Opaque alpha encodes height for the bed. A faded crown needs its coverage.
    return vec4<f32>(color.rgb,select(color.a,crown_alpha(p,clearance),clearance > 0.0));
}
