import { fighting, get } from '../state.js?v=32';
import { readProgram, states } from './spell_rules.js?v=32';

// The view rotates the selected grid around the caster, then lays the aim
// direction across the stage. Its footprint is the inspector's actual mask.
const colors=[
 ['#ffb84d','#fff8a4','#fd5921','#9d1832','#270e25'],
 ['#4fd8ff','#acfff3','#048be6','#1552ab','#051335'],
 ['#b892ff','#7ef5d4','#9750ff','#4928a9','#100d32'],
 ['#6de27f','#eaffa0','#19be74','#0c6347','#041e24'],
 ['#f4d89e','#fffac5','#d28a43','#894c35','#191624']
];
const tau=Math.PI*2;
function poly(c,p,fill,line,w=1){
 c.beginPath();p.forEach(([x,y],i)=>i?c.lineTo(x,y):c.moveTo(x,y));c.closePath();
 if(fill){c.fillStyle=fill;c.fill()}if(line){c.strokeStyle=line;c.lineWidth=w;c.stroke()}
}
function orb(c,x,y,r,fill,line,w=1,h=r){
 c.beginPath();c.ellipse(x,y,r,h,0,0,tau);
 if(fill){c.fillStyle=fill;c.fill()}if(line){c.strokeStyle=line;c.lineWidth=w;c.stroke()}
}
function stops(g,a){a.forEach((v,i)=>g.addColorStop(i/(a.length-1),v));return g}
function metal(c,y,h,a){return stops(c.createLinearGradient(36,y,55,y+h),a)}
function halo(c,x,y,r,color){return stops(c.createRadialGradient(x,y,0,x,y,r),[color,color+'00'])}
function glint(c,x,y,r,color){
 poly(c,[[x,y-r],[x+1,y-1],[x+r*.75,y],[x+1,y+1],[x,y+r],[x-1,y+1],[x-r*.75,y],[x-1,y-1]],color);
}
const clamp=(x,a=0,b=1)=>Math.max(a,Math.min(x,b));
function trace(c,pts,color,w=1){
 c.beginPath();pts.forEach(([x,y],i)=>i?c.lineTo(x,y):c.moveTo(x,y));c.strokeStyle=color;c.lineWidth=w;c.stroke();
}
function textAt(c,t,x,y,color,size=12){
 c.font='bold '+size+'px Arial';c.textAlign='center';c.lineJoin='round';c.lineWidth=3.5;
 c.strokeStyle='#04121e';c.strokeText(t,x,y);c.fillStyle=color;c.fillText(t,x,y);
}
function pawn(c,x,y,foe,size,phase=0){
 c.save();c.translate(x,y);c.scale(size,size);
 const a=foe?'#ff8b67':'#73efd9',d=foe?'#9c3938':'#1b707c',gold='#ffd383',shadow='#06121d';
 orb(c,0,0,13,'#040f19ab',a,1.3,4);
 c.translate(0,-1+Math.sin(phase)*.7);
 const cloak=metal(c,-22,27,[gold,d,shadow]),cap=metal(c,-36,25,[a,d,shadow]);
 function armor(points,fill){poly(c,points,fill,shadow,1.25)}
 armor([[-7,-21],[6,-19],[12,-3],[3,-5],[-10,-2]],cloak);
 for(const dir of [-1,1]){
  c.save();c.scale(dir,1);
  armor([[2,-8],[6,-9],[8,-2],[2,-1]],'#754134');
  armor([[4,-20],[11,-19],[13,-13],[6,-12]],gold);
  armor([[7,-13],[12,-15],[13,-8],[9,-7]],d);
  if(foe)armor([[5,-29],[13,-36],[11,-25],[7,-22]],gold);
  c.restore();
 }
 armor([[-6,-19],[6,-19],[5,-9],[0,-6],[-5,-9]],d);
 poly(c,[[0,-19],[4,-15],[0,-10],[-4,-15]],gold);
 if(!foe){
  trace(c,[[12,-2],[17,-27]],'#552c25',3);trace(c,[[12,-2],[17,-27]],gold,1.5);
  orb(c,17,-28,3,a,gold,1);
 }
 armor([[-10,-23],[-7,-31],[0,foe?-34:-39],[8,-31],[10,-20],[0,-16],[-9,-19]],cap);
 armor([[-8,-24],[0,-28],[8,-24],[5,-19],[0,-17],[-6,-20]],'#0c1a25');
 trace(c,[[-9,-24],[0,-29],[9,-24]],gold,1.4);
 for(const dir of [-1,1])orb(c,dir*3,-22,1.3,'#fffada',a,.8,1.7);
 glint(c,0,-29,3.8,gold);c.restore();
}
function project(t,shape){
 const x=t[0],y=t[1],l=Math.hypot(x,y)||1,ux=x||y?x/l:1,uy=y/l;
 const rot=([a,b])=>[a*ux+b*uy,b*ux-a*uy];
 const ext=[[0,0],...shape,t].map(rot),lo=Math.min(...ext.map(p=>p[0])),hi=Math.max(...ext.map(p=>p[0]));
 const unit=Math.min(43,280/Math.max(hi-lo+1,1));
 return p=>{const [u,v]=rot(p);return [200+(u-(hi+lo)/2)*unit+v*unit*.34,90+v*unit*.36]};
}
export function castScene(s,{target:t,area:shape,wall},r) {
 const xy=project(t,shape), ops=readProgram(s);
 const find=key=>ops?.find(entry=>entry.op===key);
 const victim=s.area==='Ring1'?shape.filter(p=>p[0] || p[1]).sort((p,q)=>xy(q)[0]-xy(p)[0])[0] ?? t:t;
 const tiles=[];
 for(let x=-13;x<=13;x++)for(let y=-13;y<=13;y++){
   const [u,v]=xy([x,y]);
   if(u>-40 && u<440 && v>26 && v<161) tiles.push([x,y]);
 }
 return {s,t,shape,xy,tiles,wall,victim,r,blink:!!find('Teleport'),cairn:!!find('PlaceCairn'),
   hostile:!!find('Damage') || s.id===91,push:(find('Push')?.n ?? 0)-(find('Pull')?.n ?? 0),
   mark:find('ApplyState'),ownAid:r.aid.find(op=>op.self),aid:r.aid.find(op=>!op.self)};
}

export function castFrame(c,ms,scene) {
 const {s,t,shape,xy,tiles,wall,victim,r,blink,cairn,hostile,push,mark,ownAid,aid}=scene;
 const [a,b,d,,k]=colors[s.branch];
 const [cx,cy]=xy([0,0]),[tx,ty]=xy(t),[vx,vy]=xy(victim);
 const [auxX,auxY]=blink?[tx,ty]:[cx,cy];
 const launch=clamp((ms-300)/470),hit=ms-770,flow=clamp(hit/470),light=Math.sin(Math.PI*clamp(hit/440));
 c.setTransform(2,0,0,2,0,0);c.lineJoin='round';c.lineCap='round';
 c.fillStyle=metal(c,0,144,['#06131e','#103243','#081822']);c.fillRect(0,0,400,144);
 function tile([x,y],lit){
  const u=.47,pts=[[-u,-u],[u,-u],[u,u],[-u,u]].map(([i,j])=>xy([x+i,y+j]));
  poly(c,pts,lit?a+(hit<0?'32':'7a'):(x+y)%2?'#173442':'#16303b',lit?b:'#2c505a',lit?1.2:.55);
 }
 for(const cell of tiles)tile(cell,false);
 c.fillStyle=metal(c,14,65,['#031421','#03142100']);c.fillRect(0,0,400,72);
 if(wall){
  const [x,y]=xy([1,0]);poly(c,[[x-9,y],[x-8,y-24],[x+5,y-29],[x+10,y-4],[x,y+3]],'#292639','#c58d6f');
 }
 if(ms>110&&ms<2000)for(const p of shape)tile(p,true);
 if(ms<2000){
  c.save();c.translate(tx,ty);c.scale(1,.37);c.rotate(ms/900);
  const rad=24+flow*29;
  orb(c,0,0,rad,halo(c,0,0,rad,d),a,1.8);
  for(let i=0;i<8;i++){c.rotate(tau/8);poly(c,[[rad-9,0],[rad+1,-3],[rad+5,0],[rad+1,3]],b)}
  c.restore();
 }
 const move=(push)*Math.min(1,clamp(hit/260)*1.3);
 const step=43;
 const shift=move?Math.sign(move)*Math.min(59,Math.abs(move*step)||Math.abs(move)*23):0;
 const px=clamp(vx+shift,move<0?cx+36:28,370),py=vy;
 if(hostile||s.center==='A' && (t[0] || t[1]))pawn(c,px,py,hostile,1,ms/260);
 if(!blink||launch<.35||hit>=0)pawn(c,blink&&hit>=0?tx:cx,blink&&hit>=0?ty:cy,false,1.08,ms/330);
 if(cairn&&hit>=0)for(let i=0;i<3;i++)orb(c,tx,ty-4-i*8,13-i*3,metal(c,ty-15-i*8,15,[b,d,k]),a,1,5);
 if(ms<770){
  const start=[cx+18,cy-31],end=[tx,ty-(s.center==='V'?2:17)];
  const arc=u=>[start[0]+u*(end[0]-start[0]),start[1]+u*(end[1]-start[1])-Math.sin(u*Math.PI)*(s.branch===1?36:20)];
  for(let i=12;i>=0;i--){
   const [x,y]=arc(Math.max(0,launch-i*.025)),sz=(13-i)*.6;
   orb(c,x,y,sz+6,halo(c,x,y,sz+6,d));orb(c,x,y,sz*.65,i?b+'81':'#fffad9');
  }
  for(let i=0;i<8;i++){
   const h=i*tau/8+ms/180,z=18*(1-clamp(ms/320));
   glint(c,start[0]+Math.cos(h)*z,start[1]+Math.sin(h)*z,3,a);
  }
 }
 if(hit>=0&&hit<1270){
  if(s.branch===2&&hit<350){
   const pts=Array.from({length:11},(_,i)=>[vx+(i===10?0:Math.sin(i*31+s.id)*10),vy-72+i*6]);
   trace(c,pts,d,6);trace(c,pts,b,2);
  }
  if(s.branch===0&&hit<650)for(let i=0;i<6;i++){
   const h=clamp(hit/650),x=vx+(i-2.5)*11*(.3+h),y=vy+3;
   c.save();c.translate(x,y);c.scale(.14*(1-h),.47*(1-h)*(1+.3*Math.sin(i*12+h*7)));
   c.translate(-50,-80);c.fillStyle=metal(c,0,92,['#ffce5700','#ff6d2280','#fffca4']);poly(c,[[16,77],[29,34],[39,48],[55,10],[84,69],[61,82],[26,77]],c.fillStyle);c.restore();
  }
  if(s.branch===1)for(let i=0;i<2;i++){
   const age=clamp((hit-i*100)/450);if(age>0&&age<1)orb(c,vx,vy,9+38*age,null,b,2,4+10*age);
  }
  if(s.branch===3)for(const dir of [-1,1]){
   const stem=Array.from({length:1+Math.floor(flow*15)},(_,i)=>[vx+dir*(14+Math.sin(i*.57)*7),vy-i*3]);
   trace(c,stem,d,3);for(let i=3;i<stem.length;i+=4){const [x,y]=stem[i];poly(c,[[x,y],[x+dir*11,y-6],[x+dir*4,y+1]],b)}
  }
  if(aid||ownAid)orb(c,ownAid?auxX:vx,(ownAid?auxY:vy)-17,22,a+'25',a,1.6,27);
  if(light)orb(c,vx,vy-16,46*light,halo(c,vx,vy-16,46*light,b));
  for(let i=0;i<26;i++){
   const u=clamp(hit/(460+17*i)),v=i*2.39996+s.id;
   const x=vx+Math.sin(v)*u*59,y=vy-13+Math.cos(v)*u*20-104*u+(s.branch===0?36:119)*u*u;
   if(u<1)glint(c,x,y,(1-u)*7,i%3===0?a:b);
  }
  const fx=clamp(px,50,350);
  if(r.hit)textAt(c,'−'+r.hit,fx,py-39-11*flow,'#ffe6ad',21);
  if(aid)textAt(c,'+'+aid.value,fx,py-39-11*flow,'#9dffd6',21);
  if(ownAid)textAt(c,'+'+ownAid.value,auxX,auxY-41-10*flow,'#9dffd6',18);
  const label=mark?.mark ?? (cairn?'Cairn':blink?'Blink':(aid ?? ownAid)?.op==='Shield'?'Guarded':r.spent.length?'Reaction':'');
  if(label && hit>120){
   const here=mark?.self || !mark && ownAid;
   textAt(c,label,here?auxX:fx,(here?auxY:py)+17,states[label]?.color ?? b,11);
  }
 }
 c.fillStyle=metal(c,112,32,['#06182200','#04101af7']);c.fillRect(0,116,400,28);
}

// No independent animation loop. The isolated session callback samples the
// local clock, including after a modal, visibility change or combat break.
export function rehearsal() {
  const panel=get('spell-anatomy'),canvas=get('cast-stage'),pause=get('cast-pause');
  let scene,previous,last,elapsed=0,stopped=true,dirty=false,context;
  const reduced=()=>globalThis.matchMedia?.('(prefers-reduced-motion: reduce)').matches;
  function clock(frozen,time) {
    previous=last=undefined;
    stopped=frozen;
    elapsed=time;
    dirty=true;
    pause.textContent=stopped?'Play':'Pause';
  }
  function frame(now) {
    if(!scene || !panel.open || document.hidden || get('atelier').hidden || panel.classList.contains('shade') || panel.classList.contains('book-away') ||
      fighting() || document.body.classList.contains('fitting') || get('map').classList.contains('visible')) {
      previous=undefined;
      return;
    }
    if(!dirty && (stopped || now-last<32)) return;
    if(!stopped && previous!==undefined) elapsed=(elapsed+Math.min(96,now-previous))%2540;
    previous=last=now;
    dirty=false;
    try {
      context ??= canvas.getContext('2d');
      if(!context) throw Error('Canvas 2D unavailable');
      castFrame(context,elapsed,scene);
    } catch {
      scene=undefined;
      canvas.hidden=true;
      get('cast-status').textContent='Illustration unavailable';
    }
  }
  pause.onclick=()=>clock(!stopped,elapsed);
  get('cast-replay').onclick=()=>clock(false,0);
  return {frame,show(s,grid,power) {
    scene=power && grid.target ? castScene(s,grid,power):undefined;
    canvas.hidden=!scene;
    pause.disabled=get('cast-replay').disabled=!scene;
    get('cast-status').textContent=scene?'Cast rehearsal':'No estimate';
    clock(reduced(),reduced()?980:0);
  }};
}
