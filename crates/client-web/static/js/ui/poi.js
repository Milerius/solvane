import { actQuests, itemsById, residents, storySteps } from '../api.js?v=32';
import { fighting, get, inWorld, node, regionNames } from '../state.js?v=32';
import { available, humanize, residentPin } from './island.js?v=32';
import { finitePoint, readPin, spaces } from './cartography.js?v=32';
import { portrait } from './bestiary.js?v=32';
import { places } from './continent.js?v=32';
import { atlasIcon } from './items.js?v=32';
import { withMark } from './gilded.js?v=32';
import { blockingDialog } from './atelier_wm.js?v=32';

export const layers={quest:'Quests',way:'Waystones',work:'Workshops',npc:'NPCs',monster:'Monster Territories',dungeon:'Dungeons',place:'Landmarks'};
const guides=[
  ['span_map_talk','bellkeeper','Bridge Keeper'],['tide_ferry_met','ferrymaster','Ferrymaster'],
  ['tide_cantor_met','tide_cantor','Tide Cantor'],['root_archivist_met','grove_archivist','Grove Archivist'],
  ['root_warden_met','root_warden','Root Warden']
];
const title=(rows,id)=>rows?.find(r=>r.id===id)?.name;
const band=d=>d?.level_range?'Lv '+d.level_range.join(' to '):'';
const at=(p,chart)=>({x:p.x,z:p.z,chart:chart ?? spaces[p.space],zone:p.zone_id});
const mm=s=>({x:s.x_mm/1000,z:s.z_mm/1000});
const itemName=id=>itemsById.get(id)?.name ?? humanize(id);

export function buildPoints(meta,book,hero,objective,mainland) {
  const active=hero?.milestones ? actQuests.filter(q=>available(q,hero)) : [];
  const points=[];
  function add(layer,id,name,p,detail={},chart) {
    if(finitePoint(p) && (chart || spaces[p.space])) {
      points.push({layer,id:layer+'-'+id,name,...at(p,chart),...detail});
    }
  }
  for(const q of active) {
    if(q.id===objective?.quest && spaces[q.target_coords?.space]===objective.chart) continue;
    add('quest',q.id,q.title,q.target_coords,{summary:q.summary,quest:q.id,q});
  }
  if(objective) points.unshift(objective);
  const next=key=>active.find(q=>q.npc_id===key)?.title;
  for(const n of meta?.npcs ?? []) {
    const name=residents.find(r=>r.key===n.key)?.name ?? humanize(n.key);
    add('npc',n.key,name,n.stand,{resident:n.key,summary:next(n.key) ?? 'District '+n.district+' · Resident'},'dawnbreak');
  }
  for(const [step,key,name] of guides) {
    const s=storySteps.find(s=>s.key===step);
    if(s?.space_id===0) add('npc',key,name,mm(s),{summary:next(key) ?? 'Act I · Guide'},'continent');
  }
  for(const w of book?.workshops ?? meta?.workshops ?? []) {
    const recipes=book?.workshop_recipes?.filter(r=>r.station_id===w.station_id) ?? [];
    const recipe=recipes[0],job=book?.professions?.[recipe?.profession_id] ?? 'Crafting';
    const summary=job+(recipe?' · Lv '+recipe.minimum_level:'')+' · Use at station';
    add('work',w.station_id ?? w.id,humanize(w.key),w.stand ?? w,{station:w,summary,recipes},spaces[w.space] ?? 'dawnbreak');
  }
  for(const w of book?.waystones ?? mainland?.waystones ?? []) {
    const stone=w.region_id ?? w.region;
    if(!Number.isInteger(stone) || !regionNames[stone]) continue;
    add('way',stone,regionNames[stone]+' Waystone',w,{stone},'continent');
  }
  territories(book,meta,add);
  for(const [id,qid,kind] of [[14,'Q0.C',11],[16,'Q3.1',12]]) {
    const q=actQuests.find(r=>r.id===qid), d=book?.dungeons?.find(r=>r.id===id);
    const p=id===14?meta?.silent_crypt?.entrance?.stand ?? q?.target_coords:q?.target_coords;
    const boss=book?.monsters?.find(m=>m.id===kind);
    const gate=q?.prereq && !hero?.milestones?.['quest_done:'+q.prereq];
    const summary=[band(d),gate?'Requires '+q.prereq:'Check entry at the gate',id===14?'Solo or party':'Gather your party'].filter(Boolean).join(' · ');
    add('dungeon',id,d?.name ?? q?.title,p,{summary,portraits:boss?[boss]:[]},id===14?'dawnbreak':'continent');
  }
  for(const {id,name,at,summary} of mainland?places(mainland):[]) add('place',id,name,at,{summary},'continent');
  return points;
}

function territories(book,meta,add) {
  const packs=new Map();
  for(const t of book?.family_territories ?? meta?.family_territories ?? []) {
    const list=packs.get(t.pack_id) ?? [];
    list.push(t);
    packs.set(t.pack_id,list);
  }
  for(const [id,rows] of packs) {
    const pack=book?.packs?.find(p=>p.id===id);
    const family=rows.map(t=>title(book?.families,t.family_id) ?? humanize(t.family_id)).join(' · ');
    const members=pack?.members ?? [];
    const portraits=members.map(n=>book.monsters?.find(m=>m.kind===n.kind && !m.is_archmonster)).filter(Boolean);
    const band=members.map(m=>m.level);
    const levels=band.length?'Lv '+Math.min(...band)+' to '+Math.max(...band)+' · ':'';
    add('monster',id,family,rows[0],{pack:id,home:at(rows[0]),portraits,
      summary:levels+(pack?pack.recommended_seats+' recommended · ':'')+'Pack '+id});
  }
}

// Never retain a position from a different space or infer a patrol from a kill.
export function refreshPositions(points,game,chart) {
  let moved=false;
  for(const p of points) {
    const {x:oldX,z:oldZ}=p;
    if(p.chart!==chart) continue;
    if(p.resident) {
      const current=readPin(chart,residentPin(p.resident));
      if(current) Object.assign(p,current);
    } else if(p.pack!=null) {
      const [x,z]=game.patrol_position?.(p.pack) ?? [];
      p.live=finitePoint({x,z});
      Object.assign(p,p.live?{x,z}:p.home);
    }
    if(p.x!==oldX || p.z!==oldZ) moved=true;
  }
  // Follow the same public transform as the associated POI, even when
  // its layer is hidden. A lost patrol falls back to its known habitat.
  const goal=points.find(p=>p.tracked && p.chart===chart);
  if(!goal) return moved;
  const target=points.find(p=>p.id===goal.follow && p.chart===chart);
  if(target && (goal.x!==target.x || goal.z!==target.z)) {
    goal.x=target.x;
    goal.z=target.z;
    moved=true;
  }
  return moved;
}

export function travelState(game,id,local) {
  const warp=get('warp'+id);
  if(get('stone'+id)?.getAttribute('class')!=='lit') return 'Discover this stone to attune it.';
  if(local!=='continent') return local==='shrine'?'Leave the shrine first.':'Board at Sky-Pier first.';
  if(game.region?.()===id || get('row'+id).classList.contains('here')) return 'Current region';
  if(!inWorld() || !game.online()) return 'Reconnect to travel.';
  if(!warp || warp.hidden || warp.disabled || fighting() || blockingDialog() ||
    !get('combat-result').hidden || document.body.matches('.fitting,.walking,.arriving')) return 'Travel unavailable right now.';
  return '';
}

function button(label,icon,fn) {
  const b=withMark(node('button',label),icon);
  b.onclick=fn;
  return b;
}
export function placeDetails(p,{pin,travel,recipes,hide}) {
  const head=node('header',''), close=button('','close',()=>hide(true));
  close.setAttribute('aria-label','Close place details');
  head.append(withMark(node('strong',p.name),p.layer),close);
  const tag=node('small',(layers[p.layer] ?? 'Personal marker')+(p.pack!=null?p.live?' · Patrol':' · Habitat':''));
  const detail=node('div','','place-detail');
  detail.append(head,tag);
  if(p.summary) detail.append(node('p',p.summary));
  if(p.q && (p.q.xp_reward || p.q.sunmarks_reward))
    detail.append(node('b',p.q.xp_reward+' XP · '+p.q.sunmarks_reward+' Sunmarks','poi-reward'));
  if(p.portraits?.length) {
    const strip=node('div','','poi-portraits');
    for(const m of p.portraits.slice(0,4)) {
      const figure=node('figure','');
      figure.append(portrait(m),node('figcaption',m.name));
      strip.append(figure);
    }
    detail.append(strip);
  }
  if(p.recipes?.length) {
    const row=node('div','','poi-recipes');
    for(const r of p.recipes.slice(0,3)) {
      const label=node('span',itemName(r.output));
      const art=atlasIcon(r.output);
      if(art) label.prepend(art);
      row.append(label);
    }
    detail.append(row);
  }
  const actions=node('div','','poi-actions');
  if(p.station && p.recipes.length) actions.append(button('Recipes','book',()=>recipes(p.station)));
  if(p.stone!=null) {
    const warp=button('Fast Travel','way',()=>travel(p));
    warp.dataset.warp=String(p.stone);
    warp.className='fast-travel';
    detail.append(node('p','','poi-route'));
    actions.append(warp);
  }
  actions.append(button('Set Waypoint','pin',()=>pin(p)));
  detail.append(actions);
  return detail;
}
