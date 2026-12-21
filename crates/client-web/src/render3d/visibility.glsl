// Bias by a fraction of a world texel along the geometric normal. The
// orthographic projection changes scale between arena and exploration.
float visibility(vec3 geometric) {
    vec3 p=sunCoord;
    float edge=max(abs(p.x-.5),abs(p.y-.5));
    if(edge>=.5||p.z<0.||p.z>=1.)return 1.;
    float texel=1./float(textureSize(u_shadow,0).x);
    float cosine=clamp(dot(geometric,sun),0.,1.);
    float slope=sqrt(1.-cosine*cosine);
    float worldTexel=2.*texel/length(vec3(u_light[0].x,u_light[1].x,u_light[2].x));
    p+=.5*mat3(u_light)*geometric*(worldTexel*slope*.85);
    p.z-=worldTexel*(.32+min(2.4,slope/max(.26,cosine)))/49.9;
    // Rotated 3x3 tent kernel. Each tap is a bilinear depth comparison.
    float lit=0.;
    for(int i=0;i<9;i++){
        vec2 cell=vec2(i%3-1,i/3-1);
        vec2 offset=mat2(1.38,.52,-.52,1.38)*cell;
        float weight=(2.-abs(cell.x))*(2.-abs(cell.y));
        lit+=weight*texture(u_shadow,p+vec3(texel*offset,0.));
    }
    return mix(lit/16.,1.,smoothstep(.44,.5,edge));
}

