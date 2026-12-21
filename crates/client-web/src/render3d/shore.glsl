// Signed metres from the shore, matching the exporter in Y-up coordinates.
float bank(vec2 p){
    if(p.y>26.)return -24.;
    float pond=7.24-length((p+vec2(63.,4.))*vec2(.86,1.));
    float race=p.y>-3.?1.94-length(vec2(p.x+56.16,max(0.,p.y-5.23))):-100.;
    float mid=4.+.85*sin(.41*(p.x+51.))+.44*sin(.87*(p.x+51.));
    float brook=2.43+1.26*smoothstep(70.,75.,-p.x)-length(vec2(max(0.,p.x+35.),p.y+mid));
    float outflow=2.14+1.32*smoothstep(12.,19.,p.y)-length(vec2(p.x+35.-.92*sin(.44*p.y),max(0.,-p.y-3.6)));
    return max(max(pond,race),max(brook,outflow));
}
