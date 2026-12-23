import { attr, get, prop, set, toggle } from '../state.js?v=32';

export const charts = {
  dawnbreak: ['island-chart',0,0,1680,1480],
  continent: ['diamond',-130,-145,1940,1330],
  shrine: ['shrine-chart',465,-415,1590,1325]
};
const grids = {dawnbreak:[840,740,10],continent:[540,1040,30],shrine:[1260,300,53]};
// The land area is 1440 by 1260 units around (840, 740). `zone_view::fit` places
// the live pins in the same frame.
export function fitChart({grid_width,grid_depth,cell_size,origin_x,origin_z}) {
  const w=grid_width*cell_size, d=grid_depth*cell_size, k=Math.min(1440/w,1260/d);
  grids.continent=[840-k*(origin_x+w/2),740-k*(origin_z+d/2),k];
}
/** Chart units per meter. */
export const chartScale=chart=>grids[chart][2];
export const spaces = {Dawnbreak:'dawnbreak',Exterior:'continent',ShrineInterior:'shrine'};
export const finitePoint = p=>Number.isFinite(p?.x) && Number.isFinite(p?.z);
export const metres = (a,b)=>Math.hypot(a.x-b.x,a.z-b.z);
const clamp = (n,l,h)=>Math.max(l,Math.min(n,h));

export function project(chart,p,flat=false) {
  if(!finitePoint(p) || !Object.hasOwn(grids,chart)) return;
  const [x,y,k]=grids[chart], a=x+k*p.x, b=y+k*p.z;
  return chart==='continent' && !flat ? [841+.51*a-.58*b,-48+.32*a+.362*b] : [a,b];
}
export function unproject(chart,u,v,flat=false) {
  if(!Number.isFinite(u) || !Number.isFinite(v) || !Object.hasOwn(grids,chart)) return;
  const [x,y,k]=grids[chart];
  if(chart==='continent' && !flat) {
    const a=u-841,b=v+48;
    u=(.362*a+.58*b)/.37022;
    v=(-.32*a+.51*b)/.37022;
  }
  return {x:(u-x)/k,z:(v-y)/k};
}

// Only the large mainland map has an isometric projection. The minimap
// and Rust's live transforms are north-up, including the shrine interior.
const pins=new WeakMap();
export function readPin(chart,element) {
  const transform=element?.getAttribute('transform');
  if(!transform) return;
  const last=pins.get(element);
  if(last?.chart===chart && last.transform===transform) return last.point;
  const match=transform.match(/^translate\(([-.\d]+)[ ,]+([-.\d]+)\)(?: rotate\(([-.\d]+)\))?/);
  if(!match) return;
  const point=unproject(chart,+match[1],+match[2],true);
  if(point) {
    point.angle=Number(match[3]) || 0;
    pins.set(element,{chart,transform,point});
    return point;
  }
}

export function radial(dx,dz,radius,limit=89) {
  const distance=Math.hypot(dx,dz);
  if(!distance) return {x:0,y:0,angle:0,outside:false,distance:0};
  const r=Math.max(Math.abs(dx),Math.abs(dz),(Math.abs(dx)+Math.abs(dz))/Math.SQRT2);
  const k=limit/Math.max(radius,r);
  return {x:dx*k,y:dz*k,distance,outside:r>radius,angle:Math.atan2(dx,-dz)*180/Math.PI};
}
export function bearing(hero,goal) {
  if(!finitePoint(hero) || !finitePoint(goal)) return '';
  const {distance,angle}=radial(goal.x-hero.x,goal.z-hero.z,1);
  if(distance<.5) return 'Arrived';
  const point=['N','NE','E','SE','S','SW','W','NW'][Math.round((angle+360)/45)%8];
  return point+' · '+Math.round(distance)+' m';
}

export function toViewport(box,w,h) {
  const [x,y,bw,bh]=box, scale=Math.min(w/bw,h/bh);
  const left=(w-bw*scale)/2-x*scale, top=(h-bh*scale)/2-y*scale;
  return {scale, xy:([u,v])=>[left+u*scale,top+v*scale],
    uv:([px,py])=>[(px-left)/scale,(py-top)/scale]};
}
export function zoomBox(base,box,point,k) {
  const [x,y,w,h]=base;
  const width=clamp(box[2]/k,w/3.8,w), ratio=width/box[2], height=width*h/w;
  return [clamp(point[0]-(point[0]-box[0])*ratio,x,x+w-width),
    clamp(point[1]-(point[1]-box[1])*ratio,y,y+h-height),width,height];
}

export function chartLens(pin,hideCard) {
  const stage=get('chart-stage'), saved=new Map(), hands=new Map();
  let key, chart, base, box, zooming, gesture, locating=false;
  function show(next) {
    box=next;
    attr(chart,'viewBox',box.join(' '));
    if(!locating) saved.set(key,box);
    const zoom=base[2]/box[2];
    prop(get('chart-in'),'disabled',zoom>=3.79999);
    prop(get('chart-out'),'disabled',zoom<=1);
    set('chart-reset',Math.round(zoom*100)+'%');
  }
  function select(name,focus) {
    key=name;
    const [id,...bounds]=charts[name];
    chart=get(id);
    base=bounds;
    locating=!!focus;
    zooming=gesture=null;
    hands.clear();
    show(focus ?? saved.get(key) ?? base);
  }
  const screen=()=>toViewport(box,stage.clientWidth || 1,stage.clientHeight || 1);
  function frame(time) {
    if(!zooming) return;
    const {from,to,start}=zooming;
    const t=clamp((time-start)/190,0,1), k=t*t*(3-2*t);
    show(from.map((v,i)=>v+(to[i]-v)*k));
    if(t===1) zooming=null;
  }
  function zoom(k,p) {
    if(!chart) return;
    const at=zooming?.to ?? box;
    const focus=p ? toViewport(at,stage.clientWidth,stage.clientHeight).uv(p) : [at[0]+at[2]/2,at[1]+at[3]/2];
    const to=zoomBox(base,at,focus,k);
    if(globalThis.matchMedia?.('(prefers-reduced-motion: reduce)').matches) show(to);
    else zooming={from:box,to,start:performance.now()};
  }
  function reset() {
    zooming=null;
    if(chart) show(base);
  }
  function pan(from,dx,dy) {
    const [x,y,w,h]=base, [cx,cy,bw,bh]=from;
    show([clamp(cx-dx,x,x+w-bw),clamp(cy-dy,y,y+h-bh),bw,bh]);
  }
  function pointer(e) {
    const rect=stage.getBoundingClientRect();
    return [e.clientX-rect.left,e.clientY-rect.top];
  }
  function measure() {
    const [a,b=a]=hands.values();
    return {p:[(a[0]+b[0])/2,(a[1]+b[1])/2],span:Math.hypot(b[0]-a[0],b[1]-a[1])};
  }
  function start(moved) {
    gesture=hands.size?{...measure(),box,moved,viewport:screen()}:null;
  }
  function place(p) {
    const [u,v]=screen().uv(p);
    const [x,y,w,h]=base;
    if(u>=x && u<=x+w && v>=y && v<=y+h) pin(unproject(key,u,v));
  }
  stage.addEventListener('pointerdown',e=>{
    if(!chart || e.button!==0 || e.target.closest('button,select,a,.poi-card,.chart-control') || hands.size>=2) return;
    zooming=null;
    hands.set(e.pointerId,pointer(e));
    stage.setPointerCapture(e.pointerId);
    start(hands.size>1);
  });
  stage.addEventListener('pointermove',e=>{
    if(!hands.has(e.pointerId)) return;
    hands.set(e.pointerId,pointer(e));
    const {p,span}=measure(), from=gesture.box;
    const dx=p[0]-gesture.p[0], dy=p[1]-gesture.p[1];
    if(!gesture.moved && Math.hypot(dx,dy)<=5) return;
    gesture.moved=true;
    const scaled=gesture.span ? zoomBox(base,from,gesture.viewport.uv(gesture.p),span/gesture.span) : from;
    const k=gesture.viewport.scale*from[2]/scaled[2];
    pan(scaled,dx/k,dy/k);
    toggle(stage,'panning',true);
  });
  function release(e) {
    if(!hands.delete(e.pointerId)) return;
    if(e.type==='pointerup' && !gesture.moved) {
      const p=pointer(e);
      if(Math.hypot(p[0]-gesture.p[0],p[1]-gesture.p[1])<=5) place(p);
    }
    start(true);
    if(!hands.size) toggle(stage,'panning',false);
  }
  for(const name of ['pointerup','pointercancel','lostpointercapture']) stage.addEventListener(name,release);
  stage.addEventListener('wheel',e=>{
    if(!chart || e.target.closest('.poi-card')) return;
    e.preventDefault();
    zoom(e.deltaY>0?.8:1.25,pointer(e));
  },{passive:false});
  stage.addEventListener('keydown',e=>{
    if(!chart || e.target!==stage) return;
    const arrow={ArrowLeft:[1,0],ArrowRight:[-1,0],ArrowUp:[0,1],ArrowDown:[0,-1]}[e.key];
    if(arrow) {
      zooming=null;
      pan(box,arrow[0]*52/screen().scale,arrow[1]*52/screen().scale);
    } else if(e.key==='+' || e.key==='=') zoom(1.25);
    else if(e.key==='-') zoom(.8);
    else if(e.key==='Home' || e.key==='0') reset();
    else if(e.key==='Enter') place([stage.clientWidth/2,stage.clientHeight/2]);
    else return;
    e.preventDefault();
    e.stopPropagation();
  });
  get('chart-in').onclick=()=>zoom(1.25);
  get('chart-out').onclick=()=>zoom(.8);
  get('chart-reset').onclick=()=>{hideCard();reset();};
  return {select,frame,screen,clear:()=>saved.clear(),get key(){return key;},get box(){return box;}};
}
