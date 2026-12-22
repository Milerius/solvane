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
in vec2 uv;
in float glow,leaf;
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

vec4 tileColor(float pulse,vec3 cyan){
    float box=max(abs(uv.x),abs(uv.y));
    float w=clamp(fwidth(box)*.66,.012,.05);
    float rim=smoothstep(.945-w,.945+w,box);
    vec3 ivory=vec3(1.,.959,.818);
    if(mode==14)return vec4(mix(vec3(.12,.22,.27),ivory,rim),.42+.24*rim);
    if(mode==48){
        // In range without a clear line. Bars and a cross, not only a color.
        float bars=smoothstep(.55,.8,sin(16.*(uv.x+uv.y)));
        float cross=1.-smoothstep(.03,.09,abs(abs(uv.x)-abs(uv.y)));
        cross*=1.-step(.34,box);
        return vec4(mix(vec3(.15,.13,.19),ivory,max(max(rim,cross),.26*bars)),.60+.3*rim);
    }
    if(mode==43 || mode==44 || mode==47){
        float line=1.-smoothstep(.032,.032+w,abs(box-.84+.045*pulse));
        float light=max(line*(.61+.39*pulse),rim);
        if(mode==47)return vec4(mix(vec3(.77,.035,.075),vec3(1.,.61,.39),light),.83);
        vec3 blue=mode==44?vec3(.02,.72,1.):vec3(.045,.25,1.);
        return vec4(mix(blue,mix(cyan,ivory,pulse),light),mix(mode==44?.84:.58,1.,light));
    }

    bool blue=mode>=40||mode==16, emphasized=mode>=16 && mode<=19;
    vec3 hue=blue?vec3(.09,.26,1.):vec3(.02,.84,.40);
    vec3 trim=blue?vec3(.51,.89,1.):vec3(.45,1.,.73);
    float fill=blue?.58:.52;
    if(emphasized){
        if(mode==19)hue=vec3(.98,.13,.12);
        fill=(mode>=18?.69:.55)+.05*pulse;
        float inner=1.-smoothstep(.021,.021+w,abs(box-.79));
        rim=max(inner,smoothstep(.899-w,.899+w,box));
    }
    if(emphasized||mode==42)trim=vec3(1.,.922,.518);
    if(mode==42)rim=smoothstep(.905-w,.905+w,box);
    float halo=exp(-8.*(1.-box));
    float light=max(rim,halo*(emphasized?.82:.35));
    return vec4(mix(hue,trim,light),mix(fill,.99,light));
}

void drawTile(float pulse,vec3 cyan,vec3 gold,float r){
    vec2 cell=round(center.xz-endpoint.xy);
    float box=max(abs(uv.x),abs(uv.y));
    if(mode==45){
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
    }else if(mode==46){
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
        color=tileColor(pulse,cyan);
        if(endpoint.z>.5 && endpoint.z<1.5){
            // Semi-tactical keeps the real floor and draws every tile edge.
            color=mix(color,vec4(1.,.96,.82,1.),.78*smoothstep(.90,.96,box));
        }
        if(endpoint.z>1.5){
            vec3 slate=mod(cell.x+cell.y,2.)==0.?vec3(68,89,107):vec3(96,123,134);
            color=vec4(mix(slate/255.,color.rgb,mode==14?0.:color.a),1.);
            color.rgb*=1.-.55*smoothstep(.94,1.,box);
        }
        float threat=mod(progress,3.);
        if(mod(progress,6.)>=3.){
            float hatch=smoothstep(.57,.84,sin(11.*(uv.x-uv.y)-u_clock.x*2.));
            float glowLine=exp(-19.*abs(box-.66));
            color.rgb=mix(color.rgb,vec3(.99,.025,.11),.49+.32*hatch+.13*pulse);
            color.rgb+=glowLine*vec3(1.,.19,.25);
            color.a=max(color.a,.58+.23*hatch+.12*pulse);
        }
        if(progress>=6.){
            float halo=1.-smoothstep(.045,.14,abs(r-.55-.11*pulse));
            color=mix(color,vec4(.38,1.,.9,1.),halo);
        }
        if(threat>.5){
            float band=1.-smoothstep(.036,.086,abs(box-.84));
            if(threat>1.5)band*=.15+.65*step(-.35,cos(14.*(uv.x+uv.y)));
            color=mix(color,vec4(.98,.10,.26,1.),.88*band);
        }
        if(mode==19)color=mix(color,vec4(gold,1.),1.-smoothstep(.025,.075,abs(r-.61)));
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

// Single contact flash, then the outline and debris remain legible.
float polarAngle(){return atan(uv.y,uv.x+.00001);}
vec4 strike(float r,vec3 gold,vec3 cyan){
    bool ice=center.w==1., hot=center.w==4.||center.w==5.;
    bool surge=center.w==3.||center.w>=5.;
    vec3 hue=ice?vec3(.39,.75,1.):hot?vec3(1.,.32,.04):cyan;
    if(mode==32)hue=vec3(.04,1.,.55);
    float power=surge?1.38:1.;
    if(leaf>4.5){
        float facet=abs(uv.x)+abs(uv.y+.23)*.77;
        vec3 crystal=mix(hue,vec3(.94,1.,1.),step(.0,uv.x)*.56+.42*smoothstep(.6,.9,facet));
        return vec4(crystal,glow*(1.-smoothstep(.8,1.,facet)));
    }
    if(leaf>3.5){
        // Hold the jagged path for several frames and pin both ends.
        float y=uv.y,k=endpoint.y>0.?0.:floor(progress*10.);
        float x=uv.x-(1.-y*y)*(.22*sin(14.*y+k)+.11*sin(33.*y-k));
        float d=abs(x);
        if(surge)d=min(d,abs(abs(x)-.54*(.61-y))+.4*abs(y+.12));
        float core=1.-smoothstep(.012,.065,d);
        return vec4(mix(cyan,vec3(1.),core),power*glow*glow*(core+.72*exp(-9.*d)));
    }
    if(leaf>.5){
        float ember=1.-smoothstep(.0,.83,abs(uv.x)+abs(uv.y));
        if(center.w>=6. && uv.y<0.)hue=gold;
        return vec4(mix(hue,hot||mode==32?gold:vec3(1.),ember),glow*power*ember);
    }
    float d=r-.78;
    if(hot)d+=.043*sin(11.*polarAngle()+progress*6.);
    float edge=exp(-19.*abs(d));
    float star=exp(-31.*abs(uv.x*uv.y));
    float flash=endpoint.y>0.?.15:exp(-progress*8.);
    float light=flash*exp(-3.*r*r);
    if(mode==32)light+=star*(1.-smoothstep(.42,.96,r));
    return vec4(mix(hue,hot||mode==32?gold:vec3(1.),edge*.78+light*.22),
        glow*power*(edge+light+.34*exp(-8.*abs(d+.13))));
}

void main(){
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
    vec3 cyan=vec3(.025,.96,.89), coral=vec3(1.,.24,.14);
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
    if(mode==58){
        // One Z of the sleeping cue.
        float bars=step(.58,abs(uv.y))*step(abs(uv.x),.82)*step(abs(uv.y),.88);
        float slash=(1.-smoothstep(.17,.27,abs(uv.x-uv.y)))*step(abs(uv.y),.88);
        color=vec4(.84,.95,1.,.88*glow*max(bars,slash));
        return;
    }
    if(mode==54){
        if(leaf<0.){
            vec2 block=fract(vec2(uv.x*.5,uv.y*3.)+vec2(.5,0.));
            float mortar=step(.024,block.x)*step(.065,block.y);
            float trim=exp(-92.*abs(uv.y-.89));
            color=vec4(mix(vec3(.012,.024,.044),vec3(.11,.24,.25),mortar*smoothstep(-.85,1.,uv.y))
                +trim*vec3(.83,.56,.27),1.);
            return;
        }
        float border=max(abs(uv.x),abs(uv.y));
        float vein=.018*sin(dot(shaft.xz,vec2(4.,8.))+sin(shaft.z*13.));
        vec3 slate=vec3(.105,.205,.24)+.027*leaf+vein;
        float bevel=smoothstep(.86,.95,border)-smoothstep(.95,.995,border);
        color=vec4(mix(slate,vec3(.04,.07,.10),smoothstep(.93,.99,border))+.09*bevel,1.-.84*center.w);
        return;
    }
    if(mode==55){
        float open=center.w;
        vec3 heat=mix(vec3(1.,.04,.13),gold,open);
        vec2 q=vec2(uv.x,1.26*max(uv.y-.16,0.));
        float arch=length(q);
        float rim=exp(-19.*abs(arch-.78));
        float cut=abs(uv.x)+abs(uv.y)*1.1;
        float glyph=exp(-42.*abs(cut-.45))+exp(-50.*abs(r-.55));
        float bars=.5+.5*cos(uv.x*31.);
        bars*=bars*bars;
        bars*=bars;
        float seal=(.25+glyph+.46*bars)*(1.-smoothstep(.72,.79,arch))*step(open, .5+.5*uv.y);
        float sill=exp(-7.*abs(uv.y))+.5*exp(-20.*abs(r-.71));
        float light=leaf>.5?sill:rim+seal+.22*exp(-5.*abs(arch-.78));
        color=vec4(mix(heat,vec3(1.,.95,.69),.46*rim),min(1.,light*(.87+.13*pulse)));
        return;
    }
    if(mode==56){
        float frame=max(abs(uv.x),abs(uv.y));
        float trim=max(step(.83,frame),1.-step(.072,abs(abs(uv.x)-.58)));
        vec3 oak=vec3(.30,.105,.065)+.032*sin(uv.y*23.);
        vec3 c=mix(oak,gold,trim)*(.65+.09*leaf);
        if(leaf<.5 && abs(uv.x)+abs(uv.y)*.45<.29)c=mix(vec3(.86,.39,1.),gold,step(.17,r));
        color=vec4(c+.09*glow+.12*pulse*trim,1.);
        return;
    }
    if((mode>=14 && mode<20)||(mode>=40 && mode<50)){
        drawTile(pulse,cyan,gold,r);
        return;
    }
    if(mode==29){
        int order=int(center.w);
        vec3 core=vec3(1.,.722,.2),trail=gold;
        if(order<0){core=vec3(1.,.282,.376);trail=vec3(.361,.933,1.);}
        if(order==1){core=vec3(.608,.427,1.);trail=vec3(.333,.933,1.);}
        if(order==2){core=vec3(1.,.482,.161);trail=vec3(.278,.902,.545);}
        if(order==3)core=vec3(1.,.60,.133);
        if(order==4){core=vec3(.231,.910,.51);trail=vec3(.91,.337,.722);}
        if(order==6){core=vec3(.361,.933,1.);trail=vec3(.76,.97,1.);}
        float star=exp(-34.*abs(uv.x*uv.y))*(1.-smoothstep(.12,.95,r));
        vec3 hue=mix(core,trail,leaf);
        color=vec4(mix(hue,vec3(1.),exp(-17.*r*r)),glow*(1.44*exp(-4.1*r*r)+.65*star));
        return;
    }
    if(mode>=30){
        vec3 hue=mode==33||mode==37?gold:mode==34?vec3(.15,1.,.48):
            mode==35||mode==38||mode==36?vec3(.27,.93,1.):mode==32?vec3(1.,.51,.13):coral;
        if(mode==50)hue=vec3(1.,.34,.04);
        if(mode==51)hue=vec3(.66,1.,.09);
        if(mode==52)hue=vec3(.25,.95,.50);
        if(mode==53)hue=vec3(.79,.48,1.);
        if(center.w>0. || mode==32){
            color=strike(r,gold,cyan);
            return;
        }
        if(leaf>1.5 && leaf<2.5){
            float shell=mode==33?.16*(1.-smoothstep(.84,1.,r))+.74*edge:
                exp(-5.*abs(uv.x))*(1.-smoothstep(.36,1.,uv.y));
            color=vec4(mix(hue,vec3(1.),.56*shell),glow*shell);
        }else if(leaf>2.5){
            color=vec4(mix(hue,vec3(1.),.48),glow*edge*(.66+.34*cos(3.*polarAngle()+u_clock.x*11.)));
        }else if(leaf>.5){
            float spark=1.-smoothstep(.04,.77,abs(uv.x)+abs(uv.y));
            color=vec4(mix(hue,mode==34?gold:vec3(1.,.97,.71),spark),glow*(spark+.42*exp(-5.*r*r)));
        }else{
            float theta=polarAngle();
            float petals=mode==34?.175*cos(8.*theta):.03*cos(12.*theta);
            float rune=1.-smoothstep(.0,.06,abs(r-.55-petals));
            float marks=step(.48,cos(theta*16.))*step(.6,r)*step(r,.8);
            float rays=exp(-19.*abs(uv.x*uv.y))*(1.-smoothstep(.42,.89,r));
            color=vec4(mix(hue,gold,.75*rune),glow*(edge+.86*rune+.45*rays+.68*marks));
        }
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
