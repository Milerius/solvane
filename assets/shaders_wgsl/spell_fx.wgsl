// @part spells
// One instance per contact. The two vec4s are shared with fx.vert. All time
// comes from the step that landed the blow, including frame overshoot.
struct SpellPixel {
    @invariant @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) @interpolate(flat) ink: vec4<f32>, // brush, dye, age, opacity
    @location(2) @interpolate(flat) detail: vec2<f32>, // impact, facet
}

struct Contact {
    forward: vec3f,
    side: vec3f,
    across: vec3f,
    up: vec3f,
    t: f32,
    kind: i32,
    dye: i32,
    reaction: i32,
    heavy: bool,
    guard: bool,
    calm: bool,
}

struct Stroke {
    p: vec3f,
    uv: vec2f,
    brush: f32,
    opacity: f32,
    facet: f32,
}

const Y_AXIS = vec3f(0.0,1.0,0.0);
const TURN = 6.2831853;

fn around(a: f32) -> vec3f {
    return vec3f(cosine(a),0.0,wave(a));
}

// Unused parts collapse to a point. No transparent screen-sized fallback.
fn empty_stroke() -> Stroke {
    return Stroke(vec3f(0.0),vec2f(0.0),0.0,0.0,0.0);
}

fn sun_pillar(h: Contact, i: i32, q: vec2f) -> Stroke {
    let v: f32 = q.y*0.5+0.5;
    let rise: f32 = 1.0-smoothstep(0.27,0.86,h.t);
    if i == 0 {
        let span: f32 = (0.69-0.21*v)*rise;
        return Stroke(Y_AXIS*(0.07+v*3.35)+h.across*(q.x*span),q,1.0,rise,0.0);
    }
    // A hollow colonnade. Hairlines pin the moving crown to the sun dial.
    if i <= 8 {
        let a: f32 = f32(i)*0.785398+h.t*2.7;
        let p: vec3f = around(a)*(0.32-0.19*v)+Y_AXIS*(0.07+v*(1.9+0.57*wave(a*3.0)));
        return Stroke(p+h.across*q.x*0.024,q,1.0,rise*0.72,1.0);
    }
    if i <= 40 {
        let u: f32 = (f32(i-9)+0.5+0.5*q.x)/32.0;
        let theta: f32 = u*TURN+3.0*h.t;
        let r: f32 = 0.41+0.08*wave(theta*4.0)-0.25*h.t;
        let y: f32 = 0.14+2.32*h.t+0.22*wave(theta)+0.029*q.y;
        return Stroke(r*around(theta)+Y_AXIS*y,vec2f(u,q.y),2.0,rise,1.0);
    }
    return empty_stroke();
}

// Two strokes on different axes. The cutting edge sweeps across the cast
// vector, the trailing strand coils along it.
fn gale(h: Contact, i: i32, q: vec2f) -> Stroke {
    let u: f32 = (f32(i%24)+0.5+0.5*q.x)/24.0;
    let s: f32 = u*2.0-1.0;
    let t: f32 = h.t;
    let taper: f32 = 1.0-s*s;
    if i < 24 {
        let lead: f32 = 1.25*t-0.13+0.52*taper-0.59*s*s;
        let offset: vec3f = (h.forward*(0.17+0.067*s)+Y_AXIS*0.155)*q.y*taper;
        let p: vec3f = h.side*(1.12*s)+Y_AXIS*(0.91+s*0.38+0.31*t)+h.forward*lead;
        return Stroke(p+offset,vec2f(u,q.y),3.0,1.0,0.0);
    }
    let a: f32 = 9.02*u-7.8*t;
    let radius: f32 = (0.33+0.29*u+0.039*q.y)*smoothstep(0.0,0.36,u);
    let coil: vec3f = (h.side*cosine(a)+Y_AXIS*wave(a))*radius;
    let p: vec3f = coil+Y_AXIS*0.87+h.forward*(1.98*u-1.65+1.12*t);
    return Stroke(p,vec2f(u,q.y),2.0,0.82*taper,0.0);
}

// A curl with three continuous bands from trough to breaking foam.
fn tide(h: Contact, i: i32, q: vec2f) -> Stroke {
    let u: f32 = (f32(i%16)+0.5+0.5*q.x)/16.0;
    let v: f32 = (f32(i/16)+0.5+0.5*q.y)/3.0;
    let s: f32 = u*2.0-1.0;
    let crest: f32 = (1.0-s*s)*(1.13+0.195*wave(9.0*u-4.1*h.t)+0.35*u);
    let roll: f32 = v*2.54+0.38*h.t;
    let height: f32 = 0.075+crest*(0.39*wave(roll)+0.56*v);
    let run: f32 = 1.17*h.t+0.042-0.36*s*s+crest*(0.47*v*v*v-0.26*wave(roll));
    let p: vec3f = h.side*((1.062-0.09*v)*s)+Y_AXIS*height+h.forward*(run+0.087);
    return Stroke(p,vec2f(u,v),4.0,smoothstep(0.0,0.23,crest),0.0);
}

// Five swept triangular stems, scored at the joints. The middle bend
// projects outwards before the tip turns back towards the snared unit.
fn bramble(h: Contact, i: i32, q: vec2f) -> Stroke {
    if i >= 45 { return empty_stroke(); }
    let n: f32 = f32(i/9);
    let facet: f32 = f32(i%3);
    let v: f32 = (f32(i/3%3)+0.5+q.y*0.5)/3.0;
    let a: f32 = n*1.256637+0.12;
    let phase: f32 = max(0.0,h.t-0.023*f32(i/9%3));
    let thrust: f32 = (0.11+0.89*smoothstep(0.0,0.22,phase))*(1.0-smoothstep(0.46,0.94,phase));
    let height: f32 = (1.12+0.41*wave(2.42*n+1.3))*thrust;
    let root: vec3f = around(a)*(0.29+0.073*thrust);
    let crook: vec3f = around(a+0.24*v)*thrust*(1.13*v-0.89*v*v*v);
    let size: f32 = (0.17+0.027*wave(4.0*n))*(1.0-v*v);
    let face: vec3f = around((facet+q.x*0.5+0.5)*2.094395+a+0.47*v)*size;
    let p: vec3f = root+crook+face+Y_AXIS*(0.024+height*v);
    return Stroke(p,vec2f(q.x,v),5.0,thrust,cosine(a+facet*2.094395+0.3));
}

fn helix(h: Contact, i: i32, q: vec2f) -> Stroke {
    let u: f32 = (f32(i%24)+0.5+0.5*q.x)/24.0;
    let a: f32 = 7.24*u+3.141593*f32(i/24)+h.t*4.2;
    let width: f32 = (0.021+0.031*wave(u*3.141593))*q.y*(1.0-fourth(u));
    let y: f32 = 0.08+1.73*u+0.62*h.t+width;
    let r: f32 = 0.43+0.13*wave(u*4.0)+width*0.62;
    return Stroke(Y_AXIS*y+r*around(a),vec2f(u,q.y),2.0,0.90-0.58*u*u,f32(i/24));
}

fn shock_rings(h: Contact, i: i32, q: vec2f) -> Stroke {
    let u: f32 = (f32(i%16)+0.5+0.5*q.x)/16.0;
    let a: f32 = TURN*u;
    let order: f32 = f32(i/16);
    let age: f32 = max(h.t*1.31-0.15*order,0.0);
    // A flared lip retains its width when the cast axis is side-on.
    let radius: f32 = 0.36+0.49*age*(2.0-age)-0.07*order-0.044*q.y;
    let lead: f32 = 2.12*age-0.16+0.084*q.y;
    let p: vec3f = h.forward*lead+Y_AXIS*0.89+radius*(h.side*cosine(a)+Y_AXIS*wave(a));
    let pulse: f32 = smoothstep(0.0,0.11,age)*(1.0-smoothstep(0.37,0.95,age));
    return Stroke(p,vec2f(u,q.y),15.0,pulse,order);
}

fn afterimage(h: Contact, i: i32, q: vec2f) -> Stroke {
    if i == 0 {
        let p: vec3f = h.across*q.x*0.51+Y_AXIS*(0.884+q.y*0.87+0.20*h.t);
        if h.kind == 8 {
            return Stroke(p+h.forward*0.22*h.t,q,6.0,1.0-smoothstep(0.32,0.76,h.t),0.0);
        }
        return Stroke(p,q,1.0,1.0-smoothstep(0.04,0.44,h.t),0.0);
    }
    if i > 40 { return empty_stroke(); }
    let u: f32 = (f32((i-1)%20)+0.5+0.5*q.x)/20.0;
    let y: f32 = 0.1+1.28*h.t+0.57*f32((i-1)/20)+0.028*q.y;
    let p: vec3f = Y_AXIS*y+around(u*TURN)*(0.5-0.26*h.t);
    return Stroke(p,vec2f(u,q.y),2.0,0.86,0.0);
}

fn main_stroke(h: Contact, i: i32, q: vec2f) -> Stroke {
    if h.kind == 4 { return helix(h,i,q); }
    if h.kind == 5 || h.kind == 8 { return afterimage(h,i,q); }
    if h.kind == 6 { return shock_rings(h,i,q); }
    if h.kind == 3 || h.kind == 9 { return empty_stroke(); }
    if h.kind >= 10 {
        if i >= 5 { return empty_stroke(); }
        let a: f32 = f32(i)*1.256637+0.8*h.t;
        let p: vec3f = around(a)*0.43+Y_AXIS*(0.39+0.22*h.t);
        let plane: vec3f = h.across*q.x*0.22+Y_AXIS*q.y*0.31;
        return Stroke(p+plane,q,12.0,1.0,a);
    }
    if h.dye == 1 { return sun_pillar(h,i,q); }
    if h.dye == 2 { return tide(h,i,q); }
    if h.dye == 3 { return gale(h,i,q); }
    if h.dye == 4 { return bramble(h,i,q); }
    if i == 0 && !h.heavy {
        let p: vec3f = Y_AXIS*0.85+h.forward*(0.37+h.t*0.46);
        return Stroke(p+h.across*q.x*0.53+h.up*q.y*0.41,q,9.0,1.0-h.t,0.0);
    }
    return empty_stroke();
}

// Ballistic pearls, buoyant sap and fine rising coals. The number of
// primitives and their trajectories are independent of frame rate.
fn motes(h: Contact, i: i32, q: vec2f) -> Stroke {
    let n: f32 = f32(i);
    let a: f32 = n*2.399963;
    let seed: f32 = fract(0.2739*n*n+0.131*n+0.39);
    let age: f32 = h.t*(0.89+0.56*seed);
    let r: f32 = 0.36+0.57*age+0.17*wave(4.0*n+age*7.0);
    var y: f32 = 0.093+1.16*seed+age*(2.08+1.25*wave(4.0*a));
    var p: vec3f = around(a+age*0.53)*r;
    var span: vec2f = vec2f(0.022,0.057);
    if h.dye == 2 {
        y = max(0.04,0.25+seed*0.27+age*(3.74+1.37*wave(a)-5.71*age));
        p = h.side*cosine(a)*(r+0.46)+h.forward*(age*1.41+0.37*wave(2.2*a));
        span = vec2f(0.029,0.045);
    } else if h.dye == 4 || h.dye == 9 {
        y *= 0.77;
        span = vec2f(0.036,0.043);
    } else if h.dye == 3 {
        p += h.forward*(age-0.18);
        span = vec2f(0.015,0.061);
    }
    if h.dye == 5 || h.dye == 6 { span = vec2f(0.054); }
    let size: vec2f = span*(0.59+0.76*seed);
    let quad: vec3f = h.across*(q.x*size.x+q.y*size.y*wave(3.0*a)*0.43)+h.up*(q.y*size.y);
    return Stroke(p+Y_AXIS*y+quad,q,7.0,1.0-smoothstep(0.48,1.0,age),seed);
}

// Peak is held through the first 55 ms of a 650 ms contact.
fn heavy_stroke(h: Contact, i: i32, q: vec2f) -> Stroke {
    let drive: f32 = h.t*(2.0-h.t);
    let peak: f32 = 1.0-smoothstep(0.085,0.53,h.t);
    if i == 0 {
        let p: vec3f = Y_AXIS*0.86+h.forward*(0.26+drive*0.22);
        let flash: vec3f = (h.across*q.x*1.43+h.up*q.y*1.05)*(0.71+0.66*drive);
        return Stroke(p+flash,q,9.0,peak,1.0);
    }
    if i < 4 {
        let offset: f32 = 0.04+drive*1.04+0.21*f32(i);
        let p: vec3f = Y_AXIS*0.15+h.forward*(offset+0.31*q.y)+h.side*q.x*0.69;
        return Stroke(p,q,10.0,peak*(1.1-0.17*f32(i)),0.0);
    }
    let n: f32 = f32(i);
    let a: f32 = n*2.39996;
    let seed: f32 = fract(n*0.317);
    let radial: vec3f = h.across*cosine(a)+h.up*wave(a);
    let radius: f32 = (0.53+1.93*drive)*(0.68+0.47*seed);
    let p: vec3f = Y_AXIS*(0.81-1.11*h.t*h.t)+h.forward*(0.23+drive*seed);
    let ember: vec3f = radial*(radius+q.x*(0.092+0.154*seed))+cross(radial,cross(h.up,h.across))*q.y*0.034;
    return Stroke(p+ember,q,8.0,1.0-smoothstep(0.24,0.85,h.t),seed);
}

// Longitude and latitude on a low-poly shell. The grid is drawn once
// across facet boundaries, with a separate travelling chime along the rim.
fn dome(h: Contact, i: i32, q: vec2f) -> Stroke {
    let u: f32 = (f32(i%14)+0.5+q.x*0.5)/14.0;
    let v: f32 = (f32(i/14)+0.5+q.y*0.5)/4.0;
    let a: f32 = v*2.39-0.82;
    let radius: f32 = 0.77+0.07*wave(h.t*7.4);
    let p: vec3f = around(u*TURN)*(cosine(a)*radius)+Y_AXIS*(0.86+wave(a)*1.09);
    return Stroke(p,vec2f(u,v),11.0,1.0,cosine((f32(i%14)+0.5)*0.448799));
}

// Each wake sample lies on the same arc as the head. Project its tangent
// onto the screen plane so a shot crossing the camera still points forward.
fn flight_stroke(h: Contact, i: i32, q: vec2f, delta: vec3f) -> Stroke {
    if i >= 9 { return empty_stroke(); }
    let n: f32 = f32(i);
    let span: f32 = length(delta);
    let lag: f32 = n*min(0.048,0.131/max(span,0.1));
    if h.t < lag { return empty_stroke(); }
    let u: f32 = h.t-lag;
    let lift: f32 = 1.52+0.28*span;
    let tangent: vec3f = delta+Y_AXIS*((1.0-2.0*u)*lift);
    var axis: vec2f = vec2f(dot(h.across,tangent),dot(h.up,tangent));
    if dot(axis,axis) < 0.0001 { axis = vec2f(1.0,0.0); }
    axis = normalize(axis);
    let along: vec3f = h.across*axis.x+h.up*axis.y;
    let across: vec3f = h.up*axis.x-h.across*axis.y;
    var p: vec3f = delta*u+Y_AXIS*(u*(1.0-u)*lift);
    let radius: f32 = 0.048+0.246/(1.0+1.38*n);
    var size: vec2f = vec2f(1.21,0.93);
    var brush: f32 = 13.0;
    if h.dye == 2 {
        size = vec2f(1.13,0.76);
        brush = 7.0;
        p += across*(0.024*n*wave(n*2.39));
    } else if h.dye == 3 {
        size = vec2f(0.91,1.46);
        if i > 0 {
            size = vec2f(1.71,0.62);
            p += across*(0.12*wave(n*1.04-6.0*h.t));
            brush = 7.0;
        }
    } else if h.dye == 4 {
        size = vec2f(1.19,0.72);
        p += across*(0.026*n*cosine(3.14*n));
    }
    let card: vec3f = along*(q.x*size.x)+across*(q.y*size.y);
    return Stroke(p+card*radius,q,brush,1.0-0.108*n,f32(h.reaction));
}

fn contact_stroke(h: Contact, i: i32, q: vec2f, delta: vec3f) -> Stroke {
    if h.kind == 14 {
        return flight_stroke(h,i,q,delta);
    }
    if i == 0 {
        var p: vec3f = vec3f(q.x*0.48,0.097,q.y*0.48);
        var badge: f32 = 0.0;
        // A ground arrow preserves the sign even when looking down the
        // axis. Reduced motion also folds absorption into this stroke.
        if h.calm && h.guard && h.kind != 3 { badge = 1.0; }
        if h.kind == 6 || (h.calm && h.heavy) {
            p = (h.side*q.x+h.forward*q.y)*0.48+Y_AXIS*0.097;
            badge += 2.0;
        }
        return Stroke(p,q,0.0,1.0,badge);
    }
    if h.kind == 9 { return empty_stroke(); }
    if i <= 48 { return main_stroke(h,i-1,q); }
    if h.heavy && i >= 53 && i <= 71 { return heavy_stroke(h,i-53,q); }
    if i <= 64 { return motes(h,i-49,q); }
    if i <= 71 && (h.reaction == 2 || h.reaction == 3 || h.reaction >= 6) {
        let a: f32 = f32(i-65)*1.047198;
        let p: vec3f = around(a)*0.43+h.across*(q.x*0.22)+Y_AXIS*(0.76+q.y*0.72);
        return Stroke(p,q,14.0,0.74-h.t,a);
    }
    if i >= 72 && h.guard { return dome(h,i-72,q); }
    return empty_stroke();
}

fn pigment(kind: i32, tint: i32) -> i32 {
    if kind == 3 { return 6; }
    if kind == 4 { return 5; }
    if kind == 5 || kind == 8 { return 7; }
    if kind == 6 { return 3; }
    if kind == 10 { return 8; }
    if kind == 11 { return 9; }
    if kind == 12 { return 4; }
    if kind == 13 { return 10; }
    return tint;
}

@vertex
fn spell_vs(@builtin(vertex_index) vertex: u32, @location(0) origin: vec4<f32>,
            @location(1) axis: vec4<f32>) -> SpellPixel {
    let tag = i32(axis.w);
    let kind = tag&15;
    let age = origin.w;
    let calm = (tag&4096) != 0;
    let t = select(age,0.25,calm);
    let dye = pigment(kind,(tag>>4)&7);
    let ray = vec3f(axis.x,0.0,axis.z);
    let forward = normalize(select(vec3f(1.0,0.0,0.0),ray,dot(ray,ray)>0.00001));
    let view = transpose(frame.view_proj);
    // Remove the off-axis framing shift before aligning upright cards.
    let aim = view[3].xyz;
    let across = normalize(view[0].xyz-aim*dot(view[0].xyz,aim));
    let hit = Contact(forward,cross(Y_AXIS,forward),across,cross(across,aim),
        t,kind,dye,(tag>>9)&7,(tag&128)!=0 || kind==2 || kind==7,(tag&256)!=0 || kind==3,calm);
    let k = array<u32,6>(0u,1u,2u,2u,1u,3u)[vertex%6u];
    let q = 2.0*vec2f(f32(k&1u),f32(k>>1u))-1.0;
    let piece = contact_stroke(hit,i32(vertex/6u),q,axis.xyz-origin.xyz);
    var fade = 1.0-smoothstep(0.29,1.0,age);
    if calm { fade *= 0.36+0.64*smoothstep(0.0,0.14,age); }
    if kind == 14 { fade = 1.0; }
    let surge = select(1.0,1.26,hit.reaction==3 || hit.reaction>=5);
    let ink = vec4f(piece.brush,f32(dye),t,piece.opacity*fade*surge);
    let clip = frame.view_proj*vec4f(origin.xyz+piece.p,1.0);
    return SpellPixel(clip,piece.uv,ink,vec2f(f32(kind),piece.facet));
}

// Scene-linear pigments. Narrow hot edges drive the same Kawase chain as
// sun glints. A broader, dimmer shoulder keeps the line visible on Low.
fn spell_dye(dye: i32) -> vec3f {
    if dye == 1 { return vec3f(3.14,1.22,0.027); }
    if dye == 2 { return vec3f(0.007,0.28,1.49); }
    if dye == 3 { return vec3f(0.022,1.34,1.80); }
    if dye == 4 { return vec3f(0.018,1.35,0.36); }
    if dye == 5 { return vec3f(0.022,1.87,0.41); }
    if dye == 6 { return vec3f(0.18,0.86,1.87); }
    if dye == 7 { return vec3f(0.69,0.37,2.24); }
    if dye == 8 { return vec3f(2.41,0.28,0.022); }
    if dye == 9 { return vec3f(0.83,1.64,0.035); }
    if dye == 10 { return vec3f(1.47,0.31,1.89); }
    return vec3f(1.73,0.31,0.12);
}

fn stroke_line(d: f32, width: f32, pixel: f32) -> f32 {
    return 1.0-smoothstep(width,width+pixel,abs(d));
}

fn status_mark(p: vec2f, dye: i32, t: f32, phase: f32) -> f32 {
    if dye == 8 {
        let x: f32 = p.x-0.21*wave(p.y*4.0+phase+7.0*t);
        return 1.0-smoothstep(0.31,0.75,abs(x)*(1.1+0.5*p.y)+abs(p.y)*0.78);
    }
    if dye == 9 {
        let r: f32 = length(p*vec2f(1.0,1.25));
        return 0.6*exp(-12.0*abs(r-0.56))+0.7*exp(-11.0*r*r);
    }
    if dye == 4 {
        return stroke_line(abs(p.x)+0.56*abs(p.y)-0.46,0.05,0.09);
    }
    return stroke_line(abs(p.x)-abs(p.y),0.09,0.07)*(1.0-smoothstep(0.29,0.86,length(p)));
}

fn sigil(p: vec2f, ink: vec3f, t: f32, dye: i32, kind: i32, pixel: f32, badge: i32) -> vec4f {
    let a: f32 = atan2(p.y,p.x+0.00001);
    let r: f32 = length(p);
    let turn: f32 = a-1.42*t;
    let sun: vec3f = vec3f(2.97,1.27,0.13);
    var rim: f32 = stroke_line(r-0.887,0.021,pixel);
    var core: f32 = stroke_line(r-0.52,0.015,pixel);
    var fill: vec3f = ink;
    if dye == 1 {
        let brass: f32 = abs(fract(3.81972*turn+0.5)-0.5);
        let rune: f32 = abs(r-0.735)+brass*0.52;
        core = max(stroke_line(r-0.565,0.014,pixel),stroke_line(rune-0.111,0.019,pixel));
        core += stroke_line(r-0.39-0.083*cosine(8.0*turn),0.024,pixel);
        rim += stroke_line(r-0.95,0.008,pixel)*step(0.04,cosine(12.0*turn));
        fill = mix(ink,sun,0.46+0.39*cosine(turn*3.0));
    } else if dye == 2 {
        let caustic: f32 = 0.035*wave(7.0*a+4.0*t)+0.029*wave(12.0*a-7.0*t);
        let wavefront: f32 = fract(r*2.52-1.63*t+caustic);
        rim = stroke_line(wavefront-0.52,0.045,pixel*2.1)*smoothstep(0.03,0.28,r);
        core = stroke_line(wavefront+caustic*2.4-0.37,0.015,pixel*1.6);
        fill = mix(ink,vec3f(0.06,1.53,1.92),0.5+0.46*wave(a*5.0+7.0*t));
    } else if dye == 3 {
        let wind: f32 = fract(0.477465*a+0.91*r-1.19*t);
        core = stroke_line(wind-0.5,0.049,pixel)*smoothstep(0.04,0.44,r);
        rim *= smoothstep(-0.74,0.25,cosine(3.0*turn));
    } else if dye == 4 {
        let fissure: f32 = abs(fract(1.114085*a+0.17*wave(18.0*r+3.0*a))-0.5);
        let soil: f32 = r+0.045*wave(9.0*a)+0.031*wave(17.0*a);
        rim = stroke_line(soil-0.78,0.044,pixel);
        core = stroke_line(fissure,0.028,pixel*0.8)*smoothstep(0.13,0.52,r);
        fill = mix(vec3f(0.46,0.18,0.031),ink,0.52+0.47*wave(13.0*a+9.0*r));
    } else if dye == 5 {
        core = stroke_line(r-0.57-0.16*cosine(6.0*a),0.023,pixel);
        fill = mix(ink,sun,0.72);
    } else if dye == 6 {
        let hex: f32 = max(abs(p.x),dot(abs(p),vec2f(0.5,0.866025)));
        rim = stroke_line(hex-0.77,0.028,pixel);
    } else {
        let gem: f32 = abs(p.x)+abs(p.y);
        core = stroke_line(gem-0.68,0.028,pixel);
        rim *= smoothstep(-0.78,0.08,wave(8.0*turn));
    }
    if kind == 9 {
        core += stroke_line(min(abs(p.x),abs(p.y)),0.052,pixel)*(1.0-smoothstep(0.32,0.45,r));
    }
    if kind >= 10 {
        core = max(0.44*core,status_mark(p*1.52,dye,t,0.0));
    }
    if (badge&1) != 0 {
        let hex: f32 = max(abs(p.x),dot(abs(p),vec2f(0.5,0.866025)));
        let guard: f32 = stroke_line(hex-0.64,0.032,pixel);
        rim = max(rim,guard);
        fill = mix(fill,vec3f(0.18,1.19,2.61),guard);
    }
    if (badge&2) != 0 {
        let arrow: f32 = stroke_line(p.y+0.71*abs(p.x)-0.21,0.058,pixel);
        let point: f32 = arrow*(1.0-smoothstep(0.31,0.44,abs(p.x)));
        core = max(core,point);
        fill = mix(fill,sun,point);
    }
    let light: f32 = 0.91*rim+0.83*core;
    let haze: f32 = (0.25+0.50*exp(-7.0*t))*(1.0-r*r);
    return vec4f(fill*(0.62+0.57*light)+ink*(0.47*core),(light+haze)*(1.0-smoothstep(0.935,1.0,r)));
}

fn shell(p: vec2f, t: f32, pixel: f32, facet: f32) -> vec4f {
    let cells: vec2f = vec2f(14.0,8.660254);
    let uv: vec2f = p*cells;
    let repeat: vec2f = vec2f(1.0,1.732051);
    let a: vec2f = (fract(uv/repeat+0.5)-0.5)*repeat;
    let b: vec2f = (fract(uv/repeat)-0.5)*repeat;
    let q: vec2f = abs(select(b,a,dot(a,a)<dot(b,b)));
    let edge: f32 = max(q.x,dot(q,vec2f(0.5,0.866025)));
    let line: f32 = stroke_line(edge-0.5,0.011,min(0.18,pixel*9.0));
    let pulse: f32 = exp(-12.0*abs(p.y-1.41*t));
    let rim: f32 = stroke_line(p.y-0.035,0.013,pixel);
    let blue: vec3f = vec3f(0.074,0.42,1.28)*(0.81+0.25*facet);
    let light: f32 = line*(0.36+0.61*pulse)+rim;
    let brass: vec3f = vec3f(2.8,1.66,0.37);
    let tint: vec3f = mix(blue,vec3f(0.42,1.74,2.45),light+0.33*pulse);
    let alpha: f32 = (0.08+light+0.14*pulse)*(1.0-smoothstep(0.74,0.99,p.y));
    return vec4f(mix(tint,brass,min(1.0,rim+line*pulse)),alpha);
}

fn echo_shape(p: vec2f, ink: vec3f, pixel: f32) -> vec4f {
    // An anonymous traveller in greaves and a divided travelling coat.
    // The scarf and shoulder line lean away from the disappearing foot.
    let head: vec2f = p-vec2f(0.078,0.686);
    let hood: f32 = length(head*vec2f(0.8,1.0))-0.184;
    let twin: vec2f = vec2f(abs(p.x-0.09*p.y),p.y-0.057*p.x);
    let shoulder: f32 = length((twin-vec2f(0.45,0.355))*vec2f(0.72,1.0))-0.148;
    let arm: f32 = abs(twin.x-0.55+0.24*twin.y)-0.098;
    let glove: f32 = length((twin-vec2f(0.589,-0.109))*vec2f(1.1,0.69))-0.138;
    let sleeve: f32 = min(glove,max(arm,abs(twin.y-0.143)-0.216));
    let calf: f32 = abs(twin.x-0.15+0.17*twin.y)-0.112;
    let boot: f32 = max(calf,abs(twin.y+0.52)-0.38);
    let torso: f32 = max(twin.x-0.287-0.32*abs(twin.y),abs(twin.y-0.17)-0.39);
    let hem: f32 = max(twin.x-0.282+0.41*twin.y,abs(twin.y+0.193)-0.241-0.11*twin.x);
    let coat: f32 = max(hem,0.48*abs(twin.y)-twin.x);
    let scarf: f32 = max(abs(p.y-0.481-0.088*wave(5.4*p.x))-0.062,abs(p.x+0.29)-0.65);
    let body: f32 = min(min(shoulder,sleeve),min(coat,min(boot,torso)));
    let d: f32 = min(hood,min(body,scarf));
    let trim: f32 = stroke_line(d,0.014,pixel);
    let seam: f32 = min(abs(scarf),abs(twin.y+0.012+0.18*twin.x));
    let lining: f32 = 0.29*stroke_line(seam,0.011,pixel)+0.23*stroke_line(shoulder,0.009,pixel);
    let fill: f32 = 1.0-smoothstep(-0.01,0.02,d);
    let glow: f32 = fill*(0.39+lining)+0.73*trim;
    return vec4f(ink+vec3f(0.76,1.05,0.8)*(trim+lining),glow*smoothstep(-0.98,-0.38,p.y));
}

fn flare(p: vec2f, t: f32, heavy: f32) -> vec4f {
    let r: f32 = length(p);
    let a: f32 = atan2(p.y,p.x+0.00001);
    let spoke: f32 = fourth(abs(cosine(6.0*a+0.31)))*0.46+0.18*fourth(cosine(3.0*a));
    let ray: f32 = 1.0-smoothstep(0.04,0.11+spoke*0.88,r);
    let streak: f32 = exp(-69.0*abs(p.x*p.y))*(1.0-smoothstep(0.18,0.97,r));
    let shock: f32 = exp(-36.0*abs(r-0.19-1.48*t))*smoothstep(-0.3,0.28,wave(a*5.0));
    let heat: f32 = max(streak,ray);
    let gold: vec3f = vec3f(5.06,3.21,0.43);
    let red: vec3f = vec3f(2.22,0.016,0.038);
    let core: f32 = fourth(heat);
    let alpha: f32 = 0.93*heat+heavy*(0.69*shock+0.58*spoke*exp(-1.6*r));
    return vec4f(mix(red,gold,core),alpha*(1.0-smoothstep(0.71,1.0,r)));
}

fn blade_color(p: vec2f, brush: i32, dye: i32, t: f32, ink: vec3f, facet: f32) -> vec4f {
    let gold: vec3f = vec3f(3.21,1.56,0.22);
    let ivory: vec3f = vec3f(2.42,3.54,3.07);
    if brush == 1 {
        let r: f32 = abs(p.x);
        let edge: f32 = exp(-8.1*r);
        let core: f32 = exp(-23.0*r);
        let taper: f32 = (1.0-smoothstep(0.53,0.98,r))*smoothstep(-1.0,-0.91,p.y);
        let shaft: f32 = taper*(0.78*edge+0.21*exp(-3.7*r)+core+facet*exp(-2.51*r));
        let tint: vec3f = ink*0.82+vec3f(4.62,3.65,0.38)*edge+vec3f(2.11,1.71,0.82)*core;
        return vec4f(tint,shaft*(1.0-smoothstep(-0.49,1.0,p.y)));
    }
    if brush == 2 {
        let shine: f32 = 1.0-smoothstep(0.01,0.77,abs(p.y));
        let base: vec3f = mix(ink,gold,facet);
        return vec4f(base*(0.64+0.78*shine)+0.077*ivory*shine,0.29+0.69*shine);
    }
    if brush == 3 {
        let ridge: f32 = exp(-4.17*abs(p.y-0.64));
        let blade: f32 = smoothstep(-1.0,0.61,p.y);
        let sweep: f32 = exp(-21.0*abs(p.y+0.55+0.1*wave(p.x*11.0)));
        return vec4f(mix(ink,ivory,ridge),0.83*blade+0.76*ridge+0.72*sweep);
    }
    if brush == 4 {
        let ripple: f32 = wave(44.0*p.x+4.0*p.y-7.5*t);
        let line: f32 = p.y+0.058*ripple+0.023*wave(106.0*p.x-7.0*t);
        let foam: f32 = smoothstep(0.91,0.991,line)+0.42*exp(-49.0*abs(line-0.74));
        let froth: f32 = fourth(wave(112.0*p.x+38.0*p.y))*smoothstep(0.71,0.96,line);
        let surf: vec3f = mix(ink*0.55,vec3f(0.022,0.72,1.37),p.y*p.y);
        let caustic: f32 = wave(14.1*line+22.0*p.x)+wave(15.7*line-29.0*p.x);
        let lace: f32 = 0.29*exp(-14.0*abs(caustic-0.1));
        return vec4f(mix(surf,ivory,foam+0.31*froth)+lace*vec3f(0.35,1.29,1.38),
            0.23+0.25*p.y+0.39*foam+lace+0.15*froth);
    }
    let wood: vec3f = vec3f(0.238,0.068,0.022);
    let striation: f32 = p.x+0.41*wave(8.7*p.y+facet*3.1);
    let vein: f32 = exp(-19.0*abs(striation))+0.18*fourth(cosine(6.4*striation));
    let edge: f32 = smoothstep(0.81,1.0,abs(p.x));
    let jade: f32 = smoothstep(0.38,0.77,p.y+0.08*facet+0.43*vein);
    let tip: f32 = smoothstep(0.76,1.0,p.y);
    let base: vec3f = mix(wood,ink,jade)*(0.47+0.32*facet+0.64*vein);
    return vec4f(base+edge*(0.27*ink+0.13*gold)+tip*vec3f(0.61,1.29,0.091),0.99);
}

fn paint_stroke(p: vec2f, data: vec4f, extra: vec2f, pixel: f32) -> vec4f {
    let brush: i32 = i32(data.x);
    let dye: i32 = i32(data.y);
    let t: f32 = data.z;
    let facet: f32 = extra.y;
    let ink: vec3f = spell_dye(dye);
    if brush == 0 { return sigil(p,ink,t,dye,i32(extra.x),pixel,i32(facet)); }
    if brush <= 5 { return blade_color(p,brush,dye,t,ink,facet); }
    if brush == 6 { return echo_shape(p,ink,pixel); }
    if brush == 7 {
        let r: f32 = length(p);
        if dye == 2 || dye == 4 || dye == 9 {
            let shine: f32 = exp(-13.0*dot(p+vec2f(0.21,-0.23),p+vec2f(0.21,-0.23)));
            let pearl: f32 = shine+0.52*stroke_line(r-0.63,0.03,pixel);
            return vec4f(ink*(1.0-r*0.67)+vec3f(2.36)*pearl,(0.68+pearl)*(1.0-smoothstep(0.49,0.96,r)));
        }
        if dye == 5 || dye == 6 {
            let shine: f32 = exp(-24.0*abs(p.x*p.y))*(1.0-smoothstep(0.03,0.98,r));
            return vec4f(vec3f(3.21,2.77,0.82),shine+0.47*exp(-4.3*r*r));
        }
        let point: f32 = 1.0-smoothstep(0.11,0.85,abs(p.x)+abs(p.y));
        return vec4f(ink*(1.18+facet)+vec3f(1.0,0.84,0.31)*point,point+0.56*exp(-4.2*r*r)*(1.0-smoothstep(0.46,0.97,r)));
    }
    if brush == 8 {
        let hot: f32 = 1.0-smoothstep(-0.74,0.87,p.x);
        return vec4f(vec3f(4.06,0.31+1.91*hot,0.07),1.0-smoothstep(0.0,1.0,abs(p.x)+abs(p.y)));
    }
    if brush == 9 { return flare(p,t,facet); }
    if brush == 10 {
        let d: f32 = p.y+1.12*abs(p.x)-0.58;
        let edge: f32 = stroke_line(d,0.03,pixel);
        let a: f32 = (edge+0.41*exp(-4.7*abs(d)))*(1.0-smoothstep(0.62,0.97,abs(p.x)));
        return vec4f(vec3f(3.48,0.19+1.48*edge,0.042),a);
    }
    if brush == 11 { return shell(p,t,pixel,facet); }
    if brush == 12 { return vec4f(ink*1.41,status_mark(p,dye,t,facet)); }
    if brush == 13 {
        let center: f32 = exp(-21.0*dot(p,p));
        let star: f32 = exp(-31.0*abs(p.x*p.y))*(1.0-smoothstep(0.18,0.97,length(p)));
        let tint: vec3f = mix(ink,vec3f(1.98,0.17,0.21),facet*0.45);
        if dye == 3 {
            let d: f32 = p.x-0.43+0.96*p.y*p.y;
            let cut: f32 = stroke_line(d,0.048,pixel);
            let gust: f32 = exp(-4.3*abs(d+0.11))*(1.0-smoothstep(0.71,0.99,abs(p.x)));
            return vec4f(tint+vec3f(2.12)*cut,(cut+gust)*(1.0-smoothstep(0.53,0.97,abs(p.y))));
        }
        if dye == 4 {
            let hull: f32 = abs(p.y)+0.91*p.x*p.x;
            let vein: f32 = stroke_line(abs(p.y)+0.015*wave(16.0*p.x),0.032,pixel);
            let rim: f32 = stroke_line(hull-0.62,0.028,pixel);
            let leaf: vec3f = tint*(0.55+rim)+vec3f(3.1,2.1,0.09)*vein;
            return vec4f(leaf,(0.85+rim)*(1.0-smoothstep(0.62,0.84,hull)));
        }
        return vec4f(tint+vec3f(2.46)*center,1.43*exp(-4.6*dot(p,p))+star*0.52);
    }
    if brush == 15 {
        let edge: f32 = exp(-7.3*abs(p.y-0.31));
        let foam: f32 = 1.0-smoothstep(0.13,0.96,abs(p.y));
        let gleam: f32 = fourth(wave(12.56637*p.x-6.0*t+facet));
        let line: vec3f = mix(ink,vec3f(2.56,3.54,3.24),edge+0.18*gleam);
        return vec4f(line,(edge+foam*(0.46+0.42*gleam))*(1.12-0.17*facet));
    }
    let x: f32 = p.x-0.46*wave(11.0*p.y+facet+4.0*t)-0.27*wave(23.0*p.y-4.1*t);
    let bolt: f32 = stroke_line(x,0.027,pixel);
    return vec4f(ink+vec3f(2.11)*bolt,bolt+0.58*exp(-4.2*abs(x)));
}

fn spell_color(input: SpellPixel, front: bool) -> vec4f {
    let pixel = clamp(0.63*length(fwidth(input.uv)),0.004,0.21);
    let c = paint_stroke(input.uv,input.ink,input.detail,pixel);
    // Thorn triangles wind inward. Cull only the back shell so the
    // translucent pass never needs to write depth to hide a far facet.
    let near = input.ink.x != 5.0 || !front;
    return vec4f(c.rgb,select(0.0,saturate(c.a*input.ink.w),near));
}

// @part classic_spells
@fragment
fn spell_fs(input: SpellPixel, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    let c = spell_color(input,front);
    return vec4f(film_aces(c.rgb*0.79),c.a);
}
