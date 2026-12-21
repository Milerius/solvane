import { equipmentSets, itemsById } from '../api.js?v=32';
import { node, tr } from '../state.js?v=32';
import { ui, words } from './catalog.js?v=32';
import { tacticalCopy } from './tactics.js?v=32';

const thresholds=set=>set.thresholds?.slice(0,Math.min(4,set.required_count-1 || set.pieces.length-1)) ??
  [set.two_piece,set.three_piece].filter(Boolean);
const worn=(set,gear)=>set.pieces.filter(id=>gear.includes(id)).length;

export function describe(stats={}) {
  const names={max_hp:tr('hud_hp'),mastery:tacticalCopy().mastery,ap:tr('combat_ap'),
    mp:tr('combat_mp'),lock:words()[10],dodge:words()[11]};
  const values=Object.entries(names).filter(([k])=>stats[k])
    .map(([k,name])=>'+'+stats[k]+(k==='mastery'?'% ':' ')+name);
  for(const [i,way] of ['Solar','Tide','Gale','Root'].entries()) {
    const n=stats.elements?.[i] ?? stats[way.toLowerCase()+'_pct'];
    if(n) values.push('+'+n+'% '+way);
    if(stats.resist?.[i]) values.push('+'+stats.resist[i]+'% '+way+' resist');
  }
  ['Unrung','Stillness','Backwash','Barkskin','Ember','Dew'].forEach((name,i)=>{
    if(stats.riders & (1<<i)) values.push(name);
  });
  return values.join(' · ');
}

export function setBadge(parent,item,hero,compact=false,set=equipmentSets.find(s=>s.pieces.includes(item.id))) {
  if(!set) return;
  const count=worn(set,hero.worn ?? hero.slots ?? hero.equipment_items);
  const fraction=count+'/'+(set.required_count ?? set.pieces.length), name=set.name+' · '+fraction;
  const lines=thresholds(set).map((stats,i)=>(i+2)+'pc  '+describe(stats));
  if(compact) {
    parent.title+=['',name,...lines].join('\n');
    const badge=node('small',fraction,'piece-count');
    badge.dataset.active=String(count>=2);
    parent.append(badge);
    return name;
  }
  const box=node('div','','set-bonus');
  box.append(node('strong',name));
  lines.forEach((text,i)=>{
    const line=node('span',(count>=i+2?'✓ ':'◇ ')+text);
    line.dataset.active=String(count>=i+2);
    box.append(line);
  });
  parent.append(box);
}

// Local fallback for unversioned, four-socket saves.
export function setChanges(gear,slot,id) {
  const next=gear.slice(), delta={};
  next[slot]=id;
  for(const set of equipmentSets) {
    const before=worn(set,gear), after=worn(set,next);
    thresholds(set).forEach((stats,i)=>{
      const sign=Number(after>=i+2)-Number(before>=i+2);
      if(!sign) return;
      for(const [field,n] of Object.entries(stats)) {
        if(typeof n==='number') delta[field]=(delta[field] || 0)+sign*n;
      }
    });
  }
  return delta;
}

export function panoplyPicker(hero,item,projection,icon,select,placed) {
  const panel=document.getElementById('set-picker'), browse=document.getElementById('compare-sets');
  const gear=hero.worn ?? hero.slots ?? hero.equipment_items;
  const count=set=>worn(set,gear);
  const target=set=>set.required_count ?? Math.min(set.pieces.length,5);
  browse.hidden=!equipmentSets.length;
  panel.replaceChildren();
  if(!equipmentSets.length) return;
  function show(set) {
    const n=count(set), after=worn(set,projection), cap=target(set);
    const header=node('div','','line setName'), name=node('button',set.name+' ▾','plain');
    name.title='Browse panoplies';
    name.onclick=list;
    header.append(name,node('b',n+(after===n?'':' → '+after)+'/'+cap));
    const pieces=node('div','','setCheck');
    for(const id of set.pieces) {
      const owned=hero.inventory[id]>0, current=gear.includes(id), next=projection.includes(id);
      const button=node('button','',current!==next?'next':current?'yes':owned?'':'missing');
      const piece=itemsById.get(id);
      button.dataset.item=id;
      button.dataset.check=current!==next?next?'+':'−':current?'✓':owned?'·':'?';
      button.title=(piece?.name ?? id)+' · '+(current?'Equipped':owned?'In bag':'Uncollected');
      button.setAttribute('aria-label',button.title);
      if(piece) button.append(icon(piece));
      button.disabled=!piece;
      button.onclick=()=>select(piece);
      pieces.append(button);
    }
    const tiers=thresholds(set), i=Math.max(0,Math.min(tiers.length-1,after===n?n-1:Math.max(n,after)-2));
    const label=node('div','','bonus');
    label.append(node('b',i+2+' pieces','gold'),' · '+describe(tiers[i]));
    label.title=tiers.map((t,j)=>j+2+'pc · '+describe(t)).join('\n');
    panel.replaceChildren(header,pieces,label);
    browse.textContent=ui('panoplies');
    browse.onclick=list;
    placed();
  }
  function list() {
    const sets=node('div','');
    sets.id='sets-list';
    for(const set of equipmentSets) {
      const button=node('button',set.name);
      button.append(node('b',count(set)+'/'+target(set)));
      button.onclick=()=>show(set);
      sets.append(button);
    }
    panel.replaceChildren(sets);
    browse.textContent='Back';
    browse.onclick=()=>show(start);
    placed();
  }
  const start=equipmentSets.find(s=>s.pieces.includes(item.id)) ?? equipmentSets.find(count) ?? equipmentSets[0];
  show(start);
}
