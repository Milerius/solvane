uniform vec3 u_hero_pos;
uniform float u_hero_speed;
vec3 wind(vec3 p,float h,float t,bool crown){
    float w=crown?smoothstep(.55,4.6,h):smoothstep(.028,.39,h);
    float phase=dot(p.xz,vec2(.73,.41))+1.64*t;
    float gust=.65+.35*sin(.81*t+dot(p.xz,vec2(.31,-.28)));
    vec2 sway=vec2(sin(phase)+.32*sin(2.37*phase),.62*cos(.87*phase));
    vec2 d=p.xz-u_hero_pos.xz;
    float r=length(d);
    float spring=1.-smoothstep(.08,1.4,r);
    float bend=crown?0.:spring*(.113+.034*min(5.,u_hero_speed));
    bend*=1.-smoothstep(.83,1.75,abs(p.y-u_hero_pos.y));
    p.xz+=w*((crown?.095:.061)*gust*sway+bend*d/max(.08,r));
    p.y-=w*bend*bend*1.63;
    return p;
}
