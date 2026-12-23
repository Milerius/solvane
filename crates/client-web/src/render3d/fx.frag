#version 300 es
precision highp float;
uniform highp int mode;
uniform vec4 center;
uniform vec3 endpoint;
uniform float progress;
uniform vec3 u_clock;
uniform highp sampler2D vfx_sprites;
uniform highp sampler2DShadow u_shadow;
in vec3 shaft,rayStep;
flat in vec2 spellDetail;
in vec2 uv;
in float glow,leaf;
flat in vec4 tileData;
out vec4 color;

vec4 butterflyColor(){
    vec2 p=vec2(abs(uv.x),uv.y);
    // Mirrored pairs of swept forewings and smaller rounded hindwings.
    float fore=length(vec2(p.x-.49,p.y-.72*p.x)/vec2(.46,.36));
    float hind=length(vec2(p.x-.34,p.y+.32)/vec2(.32,.33));
    float body=length(p/vec2(.085,.49));
    float edge=min(min(fore,hind),body);
    float aa=clamp(.5*fwidth(edge),.05,.43);
    vec3 ivory=vec3(1.,.98,.83);
    vec3 tint=leaf<4.5?vec3(1.,.69,.06):leaf<5.5?vec3(.11,.91,1.):ivory;
    tint=mix(tint,ivory,.52*smoothstep(.35,.91,p.x));
    tint=mix(tint,vec3(.31,.14,.08),.83*(1.-smoothstep(.48,1.,body)));
    return vec4(tint,(mode==5?1.:glow)*(1.-smoothstep(1.-aa,1.+aa,edge)));
}

vec4 livingSprite(){
    if(leaf>10.5){
        float ember=exp(-4.3*dot(uv,uv));
        return vec4(1.,.35+.59*ember,.06+.52*ember,glow*ember);
    }
    if(leaf>8.5){
        vec2 p=uv;
        p.x+=.21*(1.-p.y*p.y);
        float petal=length(p*vec2(1.52+.56*p.y,1.08));
        vec3 tint=leaf<9.5?vec3(1.,.32,.29):vec3(.79,.71,.12);
        return vec4(mix(tint,vec3(1.,.91,.65),.37+.31*p.y),
                    glow*(1.-smoothstep(.59,1.,petal)));
    }
    if(leaf>7.5){
        float dust=exp(-3.9*dot(uv,uv))*(.79+.2*sin(uv.x*6.+uv.y*4.+u_clock.x));
        return vec4(1.,.82,.57,glow*dust);
    }
    if(leaf>6.5){
        float h=.5+.5*uv.y;
        float fade=smoothstep(0.,.23,h)*(1.-smoothstep(.56,1.,h));
        float x=max(0.,1.-uv.x*uv.x);
        float scatter=x*x*sqrt(x);
        // Integrate light through the column. Roofs and tree crowns
        // interrupt the beam even when they are outside the camera view.
        float lit=.5*texture(u_shadow,shaft)+.25*texture(u_shadow,shaft-rayStep)
            +.25*texture(u_shadow,shaft+rayStep);
        return vec4(1.,.89,.57,glow*fade*scatter*lit);
    }
    if(leaf>3.5)return butterflyColor();
    if(leaf>2.5){
        float r=length(uv);
        float aa=clamp(fwidth(r),.018,.16);
        float band=1.-smoothstep(.014,.014+aa,abs(r-.78));
        float echo=1.-smoothstep(.012,.012+aa,abs(r-.55));
        return vec4(.76,1.,.97,glow*(band+.36*echo));
    }
    float spriteId=round(leaf);
    vec2 quadrant=vec2(mod(spriteId,2.),floor(spriteId*.5))*.5;
    // Keep even the coarsest filter footprint inside the 128 px cell.
    vec2 p=quadrant+.25+uv*vec2(.229,-.229);
    vec4 sprite=textureGrad(vfx_sprites,p,dFdx(uv)*.229,dFdy(uv)*.229);
    if(leaf>1.5){
        float billow=.86+.14*sin(uv.x*6.+u_clock.x*1.9+cos(uv.y*5.-u_clock.x));
        return vec4(mix(sprite.rgb,vec3(1.,.94,.79),.24),sprite.a*glow*billow);
    }
    return vec4(sprite.rgb,sprite.a*glow);
}

vec4 tileColor(float pulse,int brush){
    float box=max(abs(uv.x),abs(uv.y));
    float w=clamp(fwidth(box)*.66,.012,.05);
    float rim=smoothstep(.945-w,.945+w,box);
    vec3 ivory=vec3(1.,.959,.818);
    // A metre square in the world projects to a diamond in the isometric
    // view. Measure the bevel in pixels to keep it crisp at every zoom.
    float pixel=(1.-box)/max(length(vec2(dFdx(box),dFdy(box))),.0001);
    if(brush==14){
        float alpha=endpoint.z<.5?.22:.58;
        float bevel=1.-smoothstep(.6,1.6,pixel);
        float glint=1.-smoothstep(.04,.77,pixel);
        vec3 edge=mix(vec3(.075,.132,.18),ivory,glint);
        return vec4(edge,alpha*bevel);
    }
    if(brush==49){
        float stroke=1.-smoothstep(1.5,2.5,pixel);
        vec3 trim=mix(vec3(.06,.046,.09),vec3(1.,.86,.46),smoothstep(.26,1.2,pixel));
        return vec4(trim,stroke*(endpoint.z<.5?.22:1.));
    }
    if(brush==48){
        // In range without a clear line. Bars and a cross, not only a color.
        float bars=smoothstep(.55,.8,sin(16.*(uv.x+uv.y)));
        float cross=1.-smoothstep(.03,.09,abs(abs(uv.x)-abs(uv.y)));
        cross*=1.-step(.34,box);
        return vec4(mix(vec3(.15,.13,.19),ivory,max(max(rim,cross),.26*bars)),.60+.3*rim);
    }
    if(brush==43 || brush==44 || brush==47){
        vec3 hue=(brush==47?vec3(255,74,90):vec3(57,184,255))/255.;
        float halo=exp(-max(0.,pixel)*.45);
        float line=1.-smoothstep(.028,.028+w,abs(box-.83+.037*pulse));
        float hot=max(halo,line)*(.62+.38*pulse);
        float fill=brush==44?.84:.54+.065*pulse;
        return vec4(mix(hue,vec3(1.),.67*hot),mix(fill,1.,max(rim,hot)));
    }

    bool blue=brush>=40||brush==16, emphasized=brush>=16 && brush<=19;
    vec3 hue=blue?vec3(.09,.26,1.):vec3(.02,.84,.40);
    vec3 trim=blue?vec3(.51,.89,1.):vec3(.45,1.,.73);
    float fill=blue?.58:.52;
    if(emphasized){
        if(brush==19)hue=vec3(.98,.13,.12);
        fill=(brush>=18?.69:.55)+.05*pulse;
        float inner=1.-smoothstep(.021,.021+w,abs(box-.79));
        rim=max(inner,smoothstep(.899-w,.899+w,box));
    }
    if(emphasized||brush==42)trim=vec3(1.,.922,.518);
    if(brush==42)rim=smoothstep(.905-w,.905+w,box);
    float halo=exp(-8.*(1.-box));
    float light=max(rim,halo*(emphasized?.82:.35));
    return vec4(mix(hue,trim,light),mix(fill,.99,light));
}

void drawTile(float pulse,vec3 gold,float r){
    int brush=int(tileData.z);
    float flags=tileData.w;
    vec2 cell=round(tileData.xy-endpoint.xy);
    float box=max(abs(uv.x),abs(uv.y));
    if(brush==45){
        vec3 rock=leaf<2.?vec3(.09,.14,.21):vec3(.16,.23,.29);
        if(leaf>3.)rock=mix(vec3(.23,.32,.40),vec3(.79,.91,1.),smoothstep(.82,.94,box));
        float bevel=smoothstep(.86,.99,box);
        float cut=abs(abs(uv.x)+abs(uv.y)-.48);
        float glyph=1.-smoothstep(.02,.07,cut);
        rock*=1.-.52*bevel-.28*step(.91,fract(uv.y*1.5));
        // Every readable view gives cover a bright edge.
        if(endpoint.z>.5)rock=mix(rock,vec3(1.,.80,.42),smoothstep(.80,.90,box));
        // The pillar that hides the hovered target.
        if(mod(progress,3.)>.5)rock=mix(rock,vec3(.98,.07,.18),.62+.22*pulse);
        color=vec4(rock+vec3(.34,.26,.12)*glyph,1.);
    }else if(brush==46){
        // Four inward faces below the playing plane, a dark floor and a copper lip.
        if(leaf>4.5){
            if(box<.92)discard;
            color=vec4(mix(vec3(.91,.59,.30),vec3(.31,.18,.16),smoothstep(.93,.99,box)),1.);
        }else{
            float wall=leaf>3.5?0.:smoothstep(-.8,1.,uv.y);
            float seam=.65+.35*smoothstep(.03,.16,fract(uv.y*2.));
            color=vec4(vec3(.008,.009,.028)+vec3(.16,.12,.24)*seam*wall,1.);
        }
    }else{
        color=tileColor(pulse,brush);
        if(endpoint.z>1.5 && brush!=49){
            float checker=mod(cell.x+cell.y,2.)==0.?-.05:.05;
            float luma=.42+.28*leaf+checker;
            vec3 slate=vec3(.964,1.001,1.095)*luma;
            color=vec4(mix(slate,color.rgb,brush==14?0.:color.a),1.);
            color.rgb*=mix(1.,.65,smoothstep(.935,.995,box));
        }
        float threat=mod(flags,3.);
        if(mod(flags,6.)>=3.){
            float hatch=smoothstep(.57,.84,sin(11.*(uv.x-uv.y)-u_clock.x*2.));
            float glowLine=exp(-19.*abs(box-.66));
            color.rgb=mix(color.rgb,vec3(.99,.025,.11),.49+.32*hatch+.13*pulse);
            color.rgb+=glowLine*vec3(1.,.19,.25);
            color.a=max(color.a,.58+.23*hatch+.12*pulse);
        }
        if(flags>=6.){
            float halo=1.-smoothstep(.045,.14,abs(r-.55-.11*pulse));
            color=mix(color,vec4(.38,1.,.9,1.),halo);
        }
        if(threat>.5){
            float band=1.-smoothstep(.036,.086,abs(box-.84));
            if(threat>1.5)band*=.15+.65*step(-.35,cos(14.*(uv.x+uv.y)));
            color=mix(color,vec4(.98,.10,.26,1.),.88*band);
        }
        if(brush==19)color=mix(color,vec4(gold,1.),1.-smoothstep(.025,.075,abs(r-.61)));
    }

}

vec3 wildlife(){
    float x=abs(uv.x),y=uv.y;
    if(leaf>2.5){
        // Taper from the shoulder to a beating forked tail.
        x=abs(uv.x-glow*.31*smoothstep(.03,.93,-y));
        float body=length(vec2(x/(.42+.18*y),(y-.19)/.74));
        bool tail=y<-.44 && x<(-.44-y)*1.21 && y>-.82-.28*x;
        bool fin=abs(y+.14+.47*x)<.12 && x<.85;
        if(body>1. && !tail && !fin)discard;
        vec3 trout=mix(vec3(.18,.23,.17),vec3(.86,.74,.46),smoothstep(.08,.47,x));
        vec3 koi=mix(vec3(1.,.51,.06),vec3(1.,.93,.7),smoothstep(.46,.61,sin(11.*y+x*4.)));
        vec3 pigment=mix(trout,koi,shaft.y);
        if(length(vec2(x-.26,y-.55))<.083)pigment*=.1;
        return pigment*(tail||fin?.72:1.);
    }
    if(leaf>1.5){
        float wing=abs(y-.29*sin(4.*x)-glow*x);
        if(wing>.26*(1.-x*x) && length(vec2(x*7.,y*1.35))>1.)discard;
        return mix(vec3(.93,.88,.72),vec3(.15,.16,.21),smoothstep(.59,.87,x));
    }
    if(leaf>.5){
        if(length(vec2(x*10.,y*1.24))<1.)return vec3(.08,.41,.38);
        if(abs(abs(y-.08)-.26*x)>.14 || x>.91)discard;
        return vec3(.65,.94,.87);
    }
    vec4 wing=butterflyColor();
    if(wing.a<.45)discard;
    return wing.rgb;
}

// Generated by tools/wgsl/spell_glsl.py from spell_fx.wgsl and common_frame.wgsl.
float square(float x) { return x*x; }
float fourth(float x) { return square(square(x)); }
float wave(float a) {
    float x = fract(a * 0.159154943 + 0.5) * 2.0 - 1.0;
    float y = 4.0 * x * (1.0 - abs(x));
    return y * (0.775 + 0.225 * abs(y));
}
float cosine(float a) { return wave(a + 1.570796); }

// Scene-linear pigments. Narrow hot edges drive the same Kawase chain as
// sun glints. A broader, dimmer shoulder keeps the line visible on Low.
vec3 spell_dye(int dye) {
    if (dye == 1) { return vec3(3.14,1.22,0.027); }
    if (dye == 2) { return vec3(0.007,0.28,1.49); }
    if (dye == 3) { return vec3(0.022,1.34,1.80); }
    if (dye == 4) { return vec3(0.018,1.35,0.36); }
    if (dye == 5) { return vec3(0.022,1.87,0.41); }
    if (dye == 6) { return vec3(0.18,0.86,1.87); }
    if (dye == 7) { return vec3(0.69,0.37,2.24); }
    if (dye == 8) { return vec3(2.41,0.28,0.022); }
    if (dye == 9) { return vec3(0.83,1.64,0.035); }
    if (dye == 10) { return vec3(1.47,0.31,1.89); }
    return vec3(1.73,0.31,0.12);
}

float stroke_line(float d, float width, float pixel) {
    return 1.0-smoothstep(width,width+pixel,abs(d));
}

float status_mark(vec2 p, int dye, float t, float phase) {
    if (dye == 8) {
        float x = p.x-0.21*wave(p.y*4.0+phase+7.0*t);
        return 1.0-smoothstep(0.31,0.75,abs(x)*(1.1+0.5*p.y)+abs(p.y)*0.78);
    }
    if (dye == 9) {
        float r = length(p*vec2(1.0,1.25));
        return 0.6*exp(-12.0*abs(r-0.56))+0.7*exp(-11.0*r*r);
    }
    if (dye == 4) {
        return stroke_line(abs(p.x)+0.56*abs(p.y)-0.46,0.05,0.09);
    }
    return stroke_line(abs(p.x)-abs(p.y),0.09,0.07)*(1.0-smoothstep(0.29,0.86,length(p)));
}

vec4 sigil(vec2 p, vec3 ink, float t, int dye, int kind, float pixel, int badge) {
    float a = atan(p.y,p.x+0.00001);
    float r = length(p);
    float turn = a-1.42*t;
    vec3 sun = vec3(2.97,1.27,0.13);
    float rim = stroke_line(r-0.887,0.021,pixel);
    float core = stroke_line(r-0.52,0.015,pixel);
    vec3 fill = ink;
    if (dye == 1) {
        float brass = abs(fract(3.81972*turn+0.5)-0.5);
        float rune = abs(r-0.735)+brass*0.52;
        core = max(stroke_line(r-0.565,0.014,pixel),stroke_line(rune-0.111,0.019,pixel));
        core += stroke_line(r-0.39-0.083*cosine(8.0*turn),0.024,pixel);
        rim += stroke_line(r-0.95,0.008,pixel)*step(0.04,cosine(12.0*turn));
        fill = mix(ink,sun,0.46+0.39*cosine(turn*3.0));
    } else if (dye == 2) {
        float caustic = 0.035*wave(7.0*a+4.0*t)+0.029*wave(12.0*a-7.0*t);
        float wavefront = fract(r*2.52-1.63*t+caustic);
        rim = stroke_line(wavefront-0.52,0.045,pixel*2.1)*smoothstep(0.03,0.28,r);
        core = stroke_line(wavefront+caustic*2.4-0.37,0.015,pixel*1.6);
        fill = mix(ink,vec3(0.06,1.53,1.92),0.5+0.46*wave(a*5.0+7.0*t));
    } else if (dye == 3) {
        float wind = fract(0.477465*a+0.91*r-1.19*t);
        core = stroke_line(wind-0.5,0.049,pixel)*smoothstep(0.04,0.44,r);
        rim *= smoothstep(-0.74,0.25,cosine(3.0*turn));
    } else if (dye == 4) {
        float fissure = abs(fract(1.114085*a+0.17*wave(18.0*r+3.0*a))-0.5);
        float soil = r+0.045*wave(9.0*a)+0.031*wave(17.0*a);
        rim = stroke_line(soil-0.78,0.044,pixel);
        core = stroke_line(fissure,0.028,pixel*0.8)*smoothstep(0.13,0.52,r);
        fill = mix(vec3(0.46,0.18,0.031),ink,0.52+0.47*wave(13.0*a+9.0*r));
    } else if (dye == 5) {
        core = stroke_line(r-0.57-0.16*cosine(6.0*a),0.023,pixel);
        fill = mix(ink,sun,0.72);
    } else if (dye == 6) {
        float hex = max(abs(p.x),dot(abs(p),vec2(0.5,0.866025)));
        rim = stroke_line(hex-0.77,0.028,pixel);
    } else {
        float gem = abs(p.x)+abs(p.y);
        core = stroke_line(gem-0.68,0.028,pixel);
        rim *= smoothstep(-0.78,0.08,wave(8.0*turn));
    }
    if (kind == 9) {
        core += stroke_line(min(abs(p.x),abs(p.y)),0.052,pixel)*(1.0-smoothstep(0.32,0.45,r));
    }
    if (kind >= 10) {
        core = max(0.44*core,status_mark(p*1.52,dye,t,0.0));
    }
    if ((badge&1) != 0) {
        float hex = max(abs(p.x),dot(abs(p),vec2(0.5,0.866025)));
        float guard = stroke_line(hex-0.64,0.032,pixel);
        rim = max(rim,guard);
        fill = mix(fill,vec3(0.18,1.19,2.61),guard);
    }
    if ((badge&2) != 0) {
        float arrow = stroke_line(p.y+0.71*abs(p.x)-0.21,0.058,pixel);
        float point = arrow*(1.0-smoothstep(0.31,0.44,abs(p.x)));
        core = max(core,point);
        fill = mix(fill,sun,point);
    }
    float light = 0.91*rim+0.83*core;
    float haze = (0.25+0.50*exp(-7.0*t))*(1.0-r*r);
    return vec4(fill*(0.62+0.57*light)+ink*(0.47*core),(light+haze)*(1.0-smoothstep(0.935,1.0,r)));
}

vec4 shell(vec2 p, float t, float pixel, float facet) {
    vec2 cells = vec2(14.0,8.660254);
    vec2 uv = p*cells;
    vec2 repeat = vec2(1.0,1.732051);
    vec2 a = (fract(uv/repeat+0.5)-0.5)*repeat;
    vec2 b = (fract(uv/repeat)-0.5)*repeat;
    vec2 q = abs(dot(a,a)<dot(b,b) ? a : b);
    float edge = max(q.x,dot(q,vec2(0.5,0.866025)));
    float line = stroke_line(edge-0.5,0.011,min(0.18,pixel*9.0));
    float pulse = exp(-12.0*abs(p.y-1.41*t));
    float rim = stroke_line(p.y-0.035,0.013,pixel);
    vec3 blue = vec3(0.074,0.42,1.28)*(0.81+0.25*facet);
    float light = line*(0.36+0.61*pulse)+rim;
    vec3 brass = vec3(2.8,1.66,0.37);
    vec3 tint = mix(blue,vec3(0.42,1.74,2.45),light+0.33*pulse);
    float alpha = (0.08+light+0.14*pulse)*(1.0-smoothstep(0.74,0.99,p.y));
    return vec4(mix(tint,brass,min(1.0,rim+line*pulse)),alpha);
}

vec4 echo_shape(vec2 p, vec3 ink, float pixel) {
    // An anonymous traveller in greaves and a divided travelling coat.
    // The scarf and shoulder line lean away from the disappearing foot.
    vec2 head = p-vec2(0.078,0.686);
    float hood = length(head*vec2(0.8,1.0))-0.184;
    vec2 twin = vec2(abs(p.x-0.09*p.y),p.y-0.057*p.x);
    float shoulder = length((twin-vec2(0.45,0.355))*vec2(0.72,1.0))-0.148;
    float arm = abs(twin.x-0.55+0.24*twin.y)-0.098;
    float glove = length((twin-vec2(0.589,-0.109))*vec2(1.1,0.69))-0.138;
    float sleeve = min(glove,max(arm,abs(twin.y-0.143)-0.216));
    float calf = abs(twin.x-0.15+0.17*twin.y)-0.112;
    float boot = max(calf,abs(twin.y+0.52)-0.38);
    float torso = max(twin.x-0.287-0.32*abs(twin.y),abs(twin.y-0.17)-0.39);
    float hem = max(twin.x-0.282+0.41*twin.y,abs(twin.y+0.193)-0.241-0.11*twin.x);
    float coat = max(hem,0.48*abs(twin.y)-twin.x);
    float scarf = max(abs(p.y-0.481-0.088*wave(5.4*p.x))-0.062,abs(p.x+0.29)-0.65);
    float body = min(min(shoulder,sleeve),min(coat,min(boot,torso)));
    float d = min(hood,min(body,scarf));
    float trim = stroke_line(d,0.014,pixel);
    float seam = min(abs(scarf),abs(twin.y+0.012+0.18*twin.x));
    float lining = 0.29*stroke_line(seam,0.011,pixel)+0.23*stroke_line(shoulder,0.009,pixel);
    float fill = 1.0-smoothstep(-0.01,0.02,d);
    float glow = fill*(0.39+lining)+0.73*trim;
    return vec4(ink+vec3(0.76,1.05,0.8)*(trim+lining),glow*smoothstep(-0.98,-0.38,p.y));
}

vec4 flare(vec2 p, float t, float heavy) {
    float r = length(p);
    float a = atan(p.y,p.x+0.00001);
    float spoke = fourth(abs(cosine(6.0*a+0.31)))*0.46+0.18*fourth(cosine(3.0*a));
    float ray = 1.0-smoothstep(0.04,0.11+spoke*0.88,r);
    float streak = exp(-69.0*abs(p.x*p.y))*(1.0-smoothstep(0.18,0.97,r));
    float shock = exp(-36.0*abs(r-0.19-1.48*t))*smoothstep(-0.3,0.28,wave(a*5.0));
    float heat = max(streak,ray);
    vec3 gold = vec3(5.06,3.21,0.43);
    vec3 red = vec3(2.22,0.016,0.038);
    float core = fourth(heat);
    float alpha = 0.93*heat+heavy*(0.69*shock+0.58*spoke*exp(-1.6*r));
    return vec4(mix(red,gold,core),alpha*(1.0-smoothstep(0.71,1.0,r)));
}

vec4 blade_color(vec2 p, int brush, int dye, float t, vec3 ink, float facet) {
    vec3 gold = vec3(3.21,1.56,0.22);
    vec3 ivory = vec3(2.42,3.54,3.07);
    if (brush == 1) {
        float r = abs(p.x);
        float edge = exp(-8.1*r);
        float core = exp(-23.0*r);
        float taper = (1.0-smoothstep(0.53,0.98,r))*smoothstep(-1.0,-0.91,p.y);
        float shaft = taper*(0.78*edge+0.21*exp(-3.7*r)+core+facet*exp(-2.51*r));
        vec3 tint = ink*0.82+vec3(4.62,3.65,0.38)*edge+vec3(2.11,1.71,0.82)*core;
        return vec4(tint,shaft*(1.0-smoothstep(-0.49,1.0,p.y)));
    }
    if (brush == 2) {
        float shine = 1.0-smoothstep(0.01,0.77,abs(p.y));
        vec3 base = mix(ink,gold,facet);
        return vec4(base*(0.64+0.78*shine)+0.077*ivory*shine,0.29+0.69*shine);
    }
    if (brush == 3) {
        float ridge = exp(-4.17*abs(p.y-0.64));
        float blade = smoothstep(-1.0,0.61,p.y);
        float sweep = exp(-21.0*abs(p.y+0.55+0.1*wave(p.x*11.0)));
        return vec4(mix(ink,ivory,ridge),0.83*blade+0.76*ridge+0.72*sweep);
    }
    if (brush == 4) {
        float ripple = wave(44.0*p.x+4.0*p.y-7.5*t);
        float line = p.y+0.058*ripple+0.023*wave(106.0*p.x-7.0*t);
        float foam = smoothstep(0.91,0.991,line)+0.42*exp(-49.0*abs(line-0.74));
        float froth = fourth(wave(112.0*p.x+38.0*p.y))*smoothstep(0.71,0.96,line);
        vec3 surf = mix(ink*0.55,vec3(0.022,0.72,1.37),p.y*p.y);
        float caustic = wave(14.1*line+22.0*p.x)+wave(15.7*line-29.0*p.x);
        float lace = 0.29*exp(-14.0*abs(caustic-0.1));
        return vec4(mix(surf,ivory,foam+0.31*froth)+lace*vec3(0.35,1.29,1.38),
            0.23+0.25*p.y+0.39*foam+lace+0.15*froth);
    }
    vec3 wood = vec3(0.238,0.068,0.022);
    float striation = p.x+0.41*wave(8.7*p.y+facet*3.1);
    float vein = exp(-19.0*abs(striation))+0.18*fourth(cosine(6.4*striation));
    float edge = smoothstep(0.81,1.0,abs(p.x));
    float jade = smoothstep(0.38,0.77,p.y+0.08*facet+0.43*vein);
    float tip = smoothstep(0.76,1.0,p.y);
    vec3 base = mix(wood,ink,jade)*(0.47+0.32*facet+0.64*vein);
    return vec4(base+edge*(0.27*ink+0.13*gold)+tip*vec3(0.61,1.29,0.091),0.99);
}

vec4 paint_stroke(vec2 p, vec4 data, vec2 extra, float pixel) {
    int brush = int(data.x);
    int dye = int(data.y);
    float t = data.z;
    float facet = extra.y;
    vec3 ink = spell_dye(dye);
    if (brush == 0) { return sigil(p,ink,t,dye,int(extra.x),pixel,int(facet)); }
    if (brush <= 5) { return blade_color(p,brush,dye,t,ink,facet); }
    if (brush == 6) { return echo_shape(p,ink,pixel); }
    if (brush == 7) {
        float r = length(p);
        if (dye == 2 || dye == 4 || dye == 9) {
            float shine = exp(-13.0*dot(p+vec2(0.21,-0.23),p+vec2(0.21,-0.23)));
            float pearl = shine+0.52*stroke_line(r-0.63,0.03,pixel);
            return vec4(ink*(1.0-r*0.67)+vec3(2.36)*pearl,(0.68+pearl)*(1.0-smoothstep(0.49,0.96,r)));
        }
        if (dye == 5 || dye == 6) {
            float shine = exp(-24.0*abs(p.x*p.y))*(1.0-smoothstep(0.03,0.98,r));
            return vec4(vec3(3.21,2.77,0.82),shine+0.47*exp(-4.3*r*r));
        }
        float point = 1.0-smoothstep(0.11,0.85,abs(p.x)+abs(p.y));
        return vec4(ink*(1.18+facet)+vec3(1.0,0.84,0.31)*point,point+0.56*exp(-4.2*r*r)*(1.0-smoothstep(0.46,0.97,r)));
    }
    if (brush == 8) {
        float hot = 1.0-smoothstep(-0.74,0.87,p.x);
        return vec4(vec3(4.06,0.31+1.91*hot,0.07),1.0-smoothstep(0.0,1.0,abs(p.x)+abs(p.y)));
    }
    if (brush == 9) { return flare(p,t,facet); }
    if (brush == 10) {
        float d = p.y+1.12*abs(p.x)-0.58;
        float edge = stroke_line(d,0.03,pixel);
        float a = (edge+0.41*exp(-4.7*abs(d)))*(1.0-smoothstep(0.62,0.97,abs(p.x)));
        return vec4(vec3(3.48,0.19+1.48*edge,0.042),a);
    }
    if (brush == 11) { return shell(p,t,pixel,facet); }
    if (brush == 12) { return vec4(ink*1.41,status_mark(p,dye,t,facet)); }
    if (brush == 13) {
        float center = exp(-21.0*dot(p,p));
        float star = exp(-31.0*abs(p.x*p.y))*(1.0-smoothstep(0.18,0.97,length(p)));
        vec3 tint = mix(ink,vec3(1.98,0.17,0.21),facet*0.45);
        if (dye == 3) {
            float d = p.x-0.43+0.96*p.y*p.y;
            float cut = stroke_line(d,0.048,pixel);
            float gust = exp(-4.3*abs(d+0.11))*(1.0-smoothstep(0.71,0.99,abs(p.x)));
            return vec4(tint+vec3(2.12)*cut,(cut+gust)*(1.0-smoothstep(0.53,0.97,abs(p.y))));
        }
        if (dye == 4) {
            float hull = abs(p.y)+0.91*p.x*p.x;
            float vein = stroke_line(abs(p.y)+0.015*wave(16.0*p.x),0.032,pixel);
            float rim = stroke_line(hull-0.62,0.028,pixel);
            vec3 leaf = tint*(0.55+rim)+vec3(3.1,2.1,0.09)*vein;
            return vec4(leaf,(0.85+rim)*(1.0-smoothstep(0.62,0.84,hull)));
        }
        return vec4(tint+vec3(2.46)*center,1.43*exp(-4.6*dot(p,p))+star*0.52);
    }
    if (brush == 15) {
        float edge = exp(-7.3*abs(p.y-0.31));
        float foam = 1.0-smoothstep(0.13,0.96,abs(p.y));
        float gleam = fourth(wave(12.56637*p.x-6.0*t+facet));
        vec3 line = mix(ink,vec3(2.56,3.54,3.24),edge+0.18*gleam);
        return vec4(line,(edge+foam*(0.46+0.42*gleam))*(1.12-0.17*facet));
    }
    float x = p.x-0.46*wave(11.0*p.y+facet+4.0*t)-0.27*wave(23.0*p.y-4.1*t);
    float bolt = stroke_line(x,0.027,pixel);
    return vec4(ink+vec3(2.11)*bolt,bolt+0.58*exp(-4.2*abs(x)));
}
// End of shared spell helpers.

vec4 spellColor() {
    float pixel=clamp(0.63*length(fwidth(uv)),0.004,0.21);
    if(tileData.x==5.0 && gl_FrontFacing)discard;
    vec4 c=paint_stroke(uv,tileData,spellDetail,pixel);
    vec3 x=max(c.rgb*0.79,vec3(0.));
    vec3 y=clamp(x*(2.51*x+0.03)/(x*(2.43*x+0.59)+0.14),0.,1.);
    vec3 q=sqrt(sqrt(y));
    vec3 film=q*(q*(q*(0.13035729*q-0.39724849)+1.23228633)+0.03460488);
    return vec4(clamp(film,0.,1.),clamp(c.a*tileData.w,0.,1.));
}

void main(){
    if(mode==60){color=spellColor();return;}
    if(mode==5){
        // The overlay has no refraction. Let the water tint its fish instead.
        color=vec4(wildlife(),mix(clamp(.6-shaft.x*.1,0.,1.),leaf>2.5?.42:1.,progress));
        return;
    }
    if(mode==4){color=livingSprite();return;}
    float radius=dot(uv,uv);
    if(mode==0){
        float occlusion=.41*exp(-3.4*radius)+.47*exp(-13.*radius);
        color=vec4(.043,.029,.085,occlusion*(1.-smoothstep(.61,1.,radius)));
        return;
    }
    float r=sqrt(radius),pulse=u_clock.y;
    float edge=1.-smoothstep(.0,.11,abs(r-.78));
    vec3 gold=vec3(1.,.84,.27);
    vec3 cyan=vec3(.025,.96,.89);
    if(mode==57){
        if(leaf>1.5){
            vec2 p=uv*vec2(1.19+.45*uv.y,1.);
            p.y+=.19*exp(-abs(p.x)*9.);
            color=vec4(mix(vec3(.99,.31,.52),vec3(1.,.94,.83),.54+.43*uv.y),
                glow*(1.-smoothstep(.72,1.,length(p))));
        }else if(leaf>.5){
            color=vec4(mix(vec3(1.,1.,.66),vec3(1.,.55,.085),smoothstep(.04,.44,r)),
                glow*(exp(-4.6*r*r)*.73+exp(-67.*r*r)*.68));
        }else{
            float fall=(1.-uv.x*uv.x)*(1.-uv.y*uv.y);
            color=vec4(.71,.86,1.,glow*fall*.54);
        }
        return;
    }
    if(mode==59){
        // One Z of the sleeping cue.
        float bars=step(.59,abs(uv.y))*step(abs(uv.x),.82)*step(abs(uv.y),.88);
        float slash=(1.-smoothstep(.17,.27,abs(uv.x-uv.y)))*step(abs(uv.y),.88);
        color=vec4(.84,.95,1.,.88*glow*max(bars,slash));
        return;
    }
    if(mode==58 || (mode>=14 && mode<20)||(mode>=40 && mode<50)){
        drawTile(pulse,gold,r);
        return;
    }
    if(mode>=20){
        float ring=1.-smoothstep(.035,.082,abs(r-.67));
        float d=abs(uv.y+.73*abs(uv.x)-.868);
        float arrow=(1.-smoothstep(.075,.12,d))*(1.-smoothstep(.28,.36,abs(uv.x)));
        vec3 team=mode<24?cyan:vec3(1.,.15,.095);
        vec3 ink=mix(team,vec3(.1,.07,.08),.94*smoothstep(.59,.77,uv.y));
        color=vec4(mix(ink,gold,arrow),max(.88*ring,arrow)+.15*edge);
        return;
    }
    if(mode==7) color=vec4(.55,.65,.56,.52*exp(-5.*r*r));
    if(mode>=8){
        int kind=(mode-8)%3;
        vec3 dye=kind==0?vec3(.035,.94,.46):(kind==1?vec3(.18,.92,1.):vec3(1.,.51,.045));
        if(mode<=10){
            vec3 tip=kind==1?vec3(1.):vec3(1.,.94,.39);
            color=vec4(mix(dye*glow,tip,smoothstep(.35,1.,leaf)*glow)*(.94+.2*pulse),1.);
        }else{
            float sparkle=exp(-6.*r*r)+.65*exp(-35.*abs(uv.x*uv.y))*(1.-smoothstep(.2,.95,r));
            color=vec4(mix(dye,vec3(1.,1.,.74),leaf),glow*mix(.56*exp(-3.9*r*r),sparkle,leaf));
        }
    }
    if(mode==1)color=vec4(.83,1.,.77,edge*.72);
    if(mode==2)color=vec4(mix(vec3(1.,1.,.76),cyan,smoothstep(.33,.73,r)),1.-smoothstep(.39,1.,r));
    if(mode==3){
        float band=1.-smoothstep(.0,.29,abs(r-.64-.1*pulse));
        color=vec4(mix(vec3(.01,.89,.52),gold,edge),max(edge,band*.8));
    }
}
