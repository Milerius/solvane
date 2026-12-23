import { attr, get, node, text, visible } from '../state.js?v=32';
import { bearing, chartScale, project, radial } from './cartography.js?v=32';
import { layers } from './poi.js?v=32';
import { engraving, svg, withMark } from './gilded.js?v=32';

const offset=(x,y)=>'translate('+x+' '+y+')';
function brass() {
  const rim=get('radar-rim');
  const octagon='78,5 182,5 255,78 255,182 182,255 78,255 5,182 5,78';
  for(const [scale,stroke,width] of [[1,'#36230f',9],[.996,'url(#dial-metal)',7],[.913,'#09222b',19],
    [.863,'#f4dea0',1],[.837,'url(#dial-metal)',4],[.817,'#654219',1]]) {
    rim.append(svg('polygon',{points:octagon,fill:'none',stroke,'stroke-width':width,
      transform:'translate(130 130) scale('+scale+') translate(-130 -130)'}));
  }
  for(let i=0;i<32;i++) {
    if(i%8) rim.append(svg('path',{transform:'rotate('+i*11.25+' 130 130)',d:'M130 27V'+(i%4?33:39),
      stroke:'#fff1ba','stroke-width':2,opacity:.8}));
  }
  [[130,22],[244,136],[130,249],[16,136]].forEach(([x,y],i)=>{
    rim.append(svg('text',{x,y,'text-anchor':'middle',stroke:'none',fill:i?'#ffe5a7':'#fff8cd'},'NESW'[i]));
    const jewel=svg('g',{transform:'rotate('+(45+i*90)+' 130 130)'});
    jewel.append(svg('path',{d:'M130 3L139 16 130 29 121 16Z',fill:'#165355',stroke:'#fddc98','stroke-width':2}),
      svg('path',{d:'M130 6L124 16H130L136 16Z',fill:'#6cffe0',stroke:'none'}));
    rim.append(jewel);
  });
  const rose=svg('svg',{viewBox:'-60 -60 120 120',stroke:'none'});
  rose.append(svg('circle',{r:43,fill:'#11353cc9',stroke:'#ffe3a2','stroke-width':2}),
    svg('circle',{r:38,fill:'none',stroke:'#ffde8e','stroke-width':5,'stroke-dasharray':'1 5'}));
  for(let i=0;i<8;i++) {
    const ray=svg('g',{transform:'rotate('+45*i+') scale('+(i%2?.63:1)+')'});
    ray.append(svg('path',{d:'M-8 -8L0 -49 8 -8 0 0Z',fill:'#fff1ba',stroke:'#774619'}),
      svg('path',{d:'M0 -49V0L8 -8Z',fill:'#a97135'}));
    rose.append(ray);
  }
  rose.append(svg('circle',{r:6,fill:'#0e807d',stroke:'#ffe3a2','stroke-width':2}));
  get('chart-rose').append(rose);
  get('radar-layers').append(engraving('filter'));
}

export function mapFilters(change) {
  const active=new Set(), buttons=[], quick=get('radar-filters'), toggle=get('radar-layers');
  let key;
  function paint() {
    for(const b of buttons) attr(b,'aria-pressed',active.has(b.dataset.layer));
  }
  function apply(name,enabled) {
    if(enabled) active.add(name);
    else active.delete(name);
    paint();
    try { localStorage.setItem(key,JSON.stringify([...active,...active.has('place')?[]:['-place']])); } catch {}
    change();
  }
  for(const id of ['chart-layers','radar-filters']) {
    for(const [name,label] of Object.entries(layers)) {
      const b=withMark(node('button',label),name);
      b.dataset.layer=name;
      b.onclick=()=>apply(name,!active.has(name));
      buttons.push(b);
      get(id).append(b);
    }
  }
  function enter(hero) {
    key='solvane.layers.'+hero.realm_id+'.'+hero.char_id;
    active.clear();
    let saved;
    try { saved=JSON.parse(localStorage.getItem(key)); } catch {}
    for(const name of Object.keys(layers)) {
      // Filters saved before landmarks existed say nothing about them.
      if(!Array.isArray(saved) || saved.includes(name) || name==='place' && !saved.includes('-place')) active.add(name);
    }
    paint();
  }
  function open(on) {
    visible(quick,on);
    attr(toggle,'aria-expanded',on);
  }
  toggle.onclick=()=>open(quick.hidden);
  function escape() {
    if(quick.hidden) return false;
    open(false);
    toggle.focus();
    return true;
  }
  return {enter,active,apply,escape,close:()=>open(false)};
}

const pipPaths={
  quest:'M0 -8L2 -2 8 -2 3 2 5 7 0 4 -5 7 -3 2 -8 -2 -2 -2Z',
  monster:'M0 -6L6 0 0 6 -6 0Z',work:'M-5 -5H5V5H-5Z',way:'M0 -8L5 -2 0 7 -5 -2Z',
  place:'M-4 7V-7L6 -3 -4 1Z',
  npc:'M-5 0A5 5 0 1 1 5 0A5 5 0 1 1-5 0Z',dungeon:'M-6 5V0A6 6 0 0 1 6 0V5H2V0A2 2 0 0 0-2 0V5Z'
};
const arrow='M0 -12L9 10 0 5 -9 10Z';
const hide=el=>attr(el,'visibility','hidden');
function position(el,p,angle=0) {
  attr(el,'visibility','visible');
  attr(el,'transform',offset(130+p.x,130+p.y)+' rotate('+angle+')');
}

export function compass(locate) {
  brass();
  const view=get('minimap'), pips=get('radar-pips'), goal=get('radar-goal'), mark=get('radar-waypoint');
  const label=get('radar-bearing'), hero=get('radar-hero'), plus=get('radar-in'), minus=get('radar-out');
  const shapes=new Map();
  const gold=svg('path',{stroke:'#512b12','stroke-width':2,fill:'#ffde5b'});
  goal.append(gold);
  mark.append(svg('path',{d:'M-6 -4A6 6 0 1 1 6 -4L0 8Z',stroke:'#002f40','stroke-width':2,fill:'#57ffff'}));
  let zoom=0,last;
  function scale(level) {
    zoom=Math.max(-2,Math.min(3,level));
    plus.disabled=zoom===3;
    minus.disabled=zoom===-2;
  }
  plus.onclick=()=>scale(zoom+1);
  minus.onclick=()=>scale(zoom-1);
  label.onclick=locate;
  function clear() {
    last=undefined;
    shapes.clear();
    pips.replaceChildren();
    hide(mark);
    hide(goal);
    visible(label,false);
  }
  function frame(chart,player,points,target,pin) {
    if(last && last.chart===chart && last.points===points && last.zoom===zoom && last.x===player.x &&
      last.z===player.z && last.angle===player.angle && last.target===target && last.pin===pin) return;
    // The first mainland was small enough for a 12 m dial.
    const reach={dawnbreak:22,continent:Math.min(22,360/chartScale('continent')),shrine:11}[chart];
    const radius=reach/(1.35**zoom);
    const [u,v]=project(chart,player,true);
    const half=radius*106/89*chartScale(chart);
    attr(view,'viewBox',[u-half,v-half,2*half,2*half].join(' '));
    attr(hero,'transform','translate(130 130) rotate('+player.angle+')');
    const delta=p=>radial(p.x-player.x,p.z-player.z,radius);
    for(const p of points) {
      if(p.tracked) continue;
      const d=delta(p);
      let pip=shapes.get(p.id);
      if(d.outside) { if(pip) hide(pip); continue; }
      if(!pip) {
        pip=svg('path',{d:pipPaths[p.layer],'data-layer':p.layer,stroke:'#06242b','stroke-width':2});
        shapes.set(p.id,pip);
        pips.append(pip);
      }
      position(pip,d);
    }
    let goldPos;
    if(target) {
      goldPos=delta(target);
      attr(gold,'d',goldPos.outside?arrow:pipPaths.quest);
      if(goldPos.distance<.5) hide(goal);
      else position(goal,goldPos,goldPos.outside?goldPos.angle:0);
    } else hide(goal);
    const d=pin && delta(pin);
    if(!d || d.distance<.5 || goldPos && Math.hypot(d.x-goldPos.x,d.y-goldPos.y)<17) hide(mark);
    else position(mark,d,d.outside?d.angle:0);
    const show=target || pin;
    visible(label,show);
    if(show) {
      const direction=(target?'★ ':'◆ ')+bearing(player,show);
      text(label,direction);
      const title=(target?target.name:'Waypoint')+' · Locate';
      if(label.title!==title) label.title=title;
      attr(label,'aria-label',title+' · '+direction);
      attr(label,'data-type',target?'quest':'pin');
    }
    last={chart,points,zoom,x:player.x,z:player.z,angle:player.angle,target,pin};
  }
  return {frame,clear};
}
