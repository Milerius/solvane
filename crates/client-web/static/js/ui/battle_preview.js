import { angleBadge } from './tactics.js?v=32';
import { get, move, node, prop, tr, visible } from '../state.js?v=32';
import { combatCopy } from './catalog.js?v=32';
import { fighterStates } from './states.js?v=32';
import { elementBadge } from './widgets.js?v=32';

const FIGHTER=9, STOP=15<<8, GOAL=17<<8, COVER=18<<8;
const copy=()=>combatCopy[get('language').value] || combatCopy.en;

// `State::forecast` holds the room's own result. Only differences are taken here.
export function decode(game,data=[],armed=[]) {
  const [kind,total,ap,mp]=data;
  if(kind===1) return {kind,total,ap,mp,steps:total-mp};
  if(kind!==4 && kind!==6) return {kind};
  const caster=game.combat_stats()[8], hits=[];
  for(let i=1;i+FIGHTER<=data.length;i+=FIGHTER) {
    const [id,,angle,moved,collision,resist,hp,shield,states]=data.slice(i,i+FIGHTER);
    const unit=game.combat_unit(id), over=(a,b)=>Math.max(0,a-b), flags=states&255;
    hits.push({id,ally:!!unit[7],struck:!unit[7] && armed[5]>0,angle,collision,resist:resist-100,hp,
      push:id===caster?0:moved&255,pull:moved>255,moved:!!moved,part:hp/unit[1],
      loss:over(unit[19],hp),heal:over(hp,unit[19]),absorbed:over(unit[20],shield),ward:over(shield,unit[20]),
      gained:flags&~unit[22],lost:unit[22]&~flags,mp:states>>8});
  }
  return {kind,hits};
}

export const affinity=n=>tr(n<0?'fight_weak':'fight_resist')+' '+(n<0?'+':n?'−':'')+Math.abs(n)+'%';

// The first entry is the headline of the chip.
export function effects(hit) {
  return [(hit.loss || hit.struck && !hit.absorbed) && '−'+hit.loss,
    hit.absorbed && tr('shield')+' −'+hit.absorbed,
    hit.heal && '+'+hit.heal+' '+copy()[3],
    hit.ward && '+'+hit.ward+' '+tr('shield'),
    hit.push && (hit.pull?tr('fight_pull'):copy()[6])+' '+hit.push,
    hit.collision && tr('combat_collision')+' +'+hit.collision,
    hit.mp && '+'+hit.mp+' '+tr('combat_mp'),
    !hit.hp && tr('fight_ko')].filter(Boolean);
}
const states=flags=>{
  const unit=[];
  unit[22]=flags;
  return fighterStates(unit).map(state=>state.title.split(' · ')[0]);
};
const tax=({ap,mp})=>ap || mp?'⚠ '+tr('combat_tackled')+' −'+ap+' '+tr('combat_ap')+' / −'+mp+' '+tr('combat_mp'):'';

function verdict({kind,hits},armed) {
  const key={2:'combat_in_range',3:'combat_blocked',4:'combat_teleport_here',7:'fight_out_of_range'}[kind];
  if(key) return tr(key);
  if(!hits.length) return armed[5]?tr('combat_no_foes'):'+0 '+(armed[7]?copy()[3]:tr('shield'));
  const foes=hits.filter(hit=>hit.struck);
  if(foes.length>1) return tr('fight_targets').replace('{n}',foes.length);
  return foes.length?affinity(foes[0].resist):'';
}

// One sentence for the live region. The board shows the same facts in place.
export function sentence(game,result,armed) {
  const {kind,hits=[]}=result;
  if(!kind) return '';
  if(kind===1) return [tr('move'),result.total+' '+tr('combat_mp'),tax(result)].filter(Boolean).join(' · ');
  return [verdict(result,armed),...hits.map(hit=>[game.combat_name(hit.id+4),...effects(hit),
    ...states(hit.gained).map(name=>'+'+name),...states(hit.lost).map(name=>'−'+name)].join(' · '))].filter(Boolean).join(' · ');
}

// Rust projects each tile once per frame. The nodes are built only when the
// hovered tile changes, so a still board writes nothing.
export function tilePreview() {
  const layer=get('previews'), pins=new Map();
  function pin(key,style,...content) {
    const el=node('div','',style);
    el.append(...content);
    el.hidden=true;
    pins.set(key,el);
    layer.append(el);
  }
  function clear() {
    pins.clear();
    if(layer.firstElementChild) layer.replaceChildren();
  }
  function walk({total,ap,mp,steps}) {
    const taxed=ap || mp?' tackled':'', cost=[node('i',steps,'crumb'),node('b',total+' '+tr('combat_mp'),'cost')];
    if(taxed) cost.push(node('small',tax({ap,mp})));
    pin(GOAL,'goal walk'+taxed,...cost);
    for(let left=1;left<steps;left++) pin(GOAL+left,'step'+taxed,node('i',steps-left,'crumb'));
  }
  function show(result,armed) {
    clear();
    const {kind,hits=[]}=result;
    if(!kind) return;
    if(kind===1) return walk(result);
    const refused=kind===3 || kind===7, foes=hits.filter(hit=>hit.struck);
    const readout=node('div','','readout'), reason=verdict(result,armed);
    readout.append(elementBadge(node('span',''),armed[10]),
      node('b',[armed[0]+' '+tr('combat_ap'),armed[1] && armed[1]+' LP'].filter(Boolean).join(' · '),'cost'));
    if(reason) readout.append(node('span',reason,'reason'));
    const badge=foes.length===1 && angleBadge(foes[0].angle);
    if(badge) readout.append(badge);
    pin(GOAL,refused?'goal refused':'goal',readout);
    if(kind===3) pin(COVER,'cover',node('i',''));
    for(const {id,moved,collision} of hits) if(moved || collision) {
      pin(STOP+id,'stop',node('i','','landing'),...(collision?[node('span','+'+collision+' '+tr('combat_collision'),'stop-badge')]:[]));
    }
  }
  function frame(data) {
    if(!pins.size) return;
    const shown=new Set();
    for(let i=0;i<data.length;i+=5) {
      const key=(data[i+2]<<8)+data[i+3], el=data[i+2]>=15 && pins.get(key);
      if(!el) continue;
      move(el,'translate('+data[i]+'px,'+data[i+1]+'px)');
      shown.add(el);
    }
    for(const el of pins.values()) visible(el,shown.has(el));
  }
  return {show,frame,clear};
}

// The chip sits inside the plate of its fighter and moves with it.
export function chip(box,hit,element) {
  visible(box,!!hit);
  if(!hit) return;
  const [first='',...rest]=effects(hit), added=states(hit.gained);
  prop(box,'className','chip'+(hit.hp?hit.heal || hit.ward?' aid':'':' ko'));
  prop(box.dataset,'element',hit.struck?element:'');
  box.replaceChildren(node('b',first),node('span',rest.concat(added.map(name=>'+'+name)).map((part,i)=>(i || first?' · ':'')+part).join('')));
}
