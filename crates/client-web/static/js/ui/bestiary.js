import { bus, get, node } from '../state.js?v=32';
import { itemIcon } from './inventory.js?v=32';
import { chip, chips, dropIds, loreAbout, loreChips, rate } from './links.js?v=32';

let portraits={};
export function installPortraits(meta) { portraits=meta; }

const nameOf=(rows,id)=>rows.find(row=>row.id===id)?.name ?? id;
const band=m=>'Lv '+m.level_range.join('-');
const family=(g,m)=>nameOf(g.families,m.family_id);
const zone=(g,m)=>nameOf(g.zones,m.zone_id);
const dialog=()=>get('encyclopedia-modal');
const key=m=>m.id ?? m.name;
function action(text,fn,style) {
  const button=node('button',text,style);
  button.onclick=fn;
  return button;
}

export function portrait(m) {
  const art=node('span','','beast-art'), cell=portraits[m.id];
  art.setAttribute('aria-hidden','true');
  if(!cell) art.textContent=m.name[0];
  else {
    art.style.backgroundImage='url("/assets/textures/'+cell.atlas+'?v=32")';
    art.style.backgroundSize=cell.cols*100+'% '+cell.rows*100+'%';
    art.style.backgroundPosition=cell.col*100/(cell.cols-1)+'% '+cell.row*100/(cell.rows-1)+'%';
  }
  return art;
}

function entry(g,m,select) {
  const row=action('',select,'beast-row');
  row.dataset.monster=key(m);
  const title=node('span','','beast-label');
  title.append(node('strong',m.name));
  if(m.family_id) {
    title.append(node('small',band(m)),node('span',family(g,m),'beast-family'));
    row.append(portrait(m));
  } else title.append(node('small','Frontier family'));
  row.append(title);
  // The server says who is a boss. Kind numbers are not a hint.
  if(m.is_archmonster || m.is_boss) {
    const star=node('b',m.is_archmonster?'★':'♛',m.is_archmonster?'gold-star':'boss-star');
    star.setAttribute('role','img');
    star.setAttribute('aria-label',m.is_archmonster?'Archmonster':'Boss');
    row.append(star);
  }
  return row;
}

function showcase(g,m,{preview,go}) {
  const header=node('div','','beast-header');
  const boss=m.is_boss===true;
  const frame=node('div','','beast-frame'), canvas=node('canvas','');
  frame.dataset.rank=m.is_archmonster?'champion':boss?'boss':'wild';
  canvas.width=canvas.height=512;
  canvas.hidden=true;
  canvas.setAttribute('aria-label',m.name+' · Drag to rotate');
  frame.append(portrait(m),canvas);
  if(boss || m.is_archmonster) frame.append(node('b',boss?'♛':'★','beast-crest'));
  const detail=node('div','','beast-bio');
  const stats=node('div','','beast-stats');
  stats.append(node('b',m.ai_archetype),node('b',m.hp+' HP'),node('b',m.follower_hp+' follower HP'));
  const controls=node('div','','beast-controls');
  const cry=action('♪  Play cry',()=>bus.emit('MonsterSound',{kind:m.audio_kind_id,event:0}),'beast-cry');
  cry.setAttribute('aria-label','Play '+m.name+' cry');
  const reset=()=>{
    turntable.setAttribute('aria-pressed','false');
    turntable.textContent='3D preview';
    frame.classList.toggle('rotating',false);
  };
  const turntable=action('3D preview',()=>{
    if(!canvas.hidden) return preview.clear(dialog());
    if(!preview.monster(canvas,m.kind,reset)) {
      turntable.textContent='Retry 3D preview';
      return;
    }
    frame.classList.toggle('rotating',true);
    turntable.textContent='Show portrait';
    turntable.setAttribute('aria-pressed','true');
  },'beast-model');
  reset();
  controls.append(cry,turntable);
  detail.append(node('small',m.is_archmonster?'Archmonster':boss?'Boss':'Wild'),node('h3',m.name),
    chips('',[node('span',band(m)),chip(zone(g,m),()=>go('zones',m.zone_id),'zones',m.zone_id),
      chip(family(g,m),()=>go('bestiary',m.family_id),'bestiary',m.family_id)]),stats,controls);
  header.append(frame,detail);
  return header;
}

function resistanceBars(m) {
  const group=node('div','','beast-resists');
  for(const name of ['Solar','Tide','Gale','Root']) {
    const element=name.toLowerCase(), n=m.resists[element];
    const pill=node('div','','beast-resist'), meter=node('span','','resist-track');
    pill.dataset.sign=n<0?'weak':n>0?'strong':'neutral';
    pill.title=n<0?'Weakness':n>0?'Resistance':'Neutral';
    const fill=node('i','');
    fill.style.width=Math.min(50,Math.abs(n)*2)+'%';
    meter.append(fill);
    pill.append(node('b',name+' ',element),node('strong',(n>0?'+':'')+n+'%'),meter);
    group.append(pill);
  }
  return group;
}

function tactics(m) {
  const group=node('div','','beast-skills');
  for(const s of m.spells ?? []) {
    const card=node('div','','beast-skill'), top=node('div','','skill-line');
    card.classList.toggle('boss-skill',s.is_boss_mechanic);
    top.append(node('strong',s.name),node('b',s.element));
    card.append(top,node('small',s.ap_cost+' AP · Range '+s.range+' · Power '+s.power),
      node('p',s.effect_summary ?? s.effect));
    group.append(card);
  }
  return group;
}

const conditions={win:'Victory',tier3_unowned:'Tier 3 Unowned',final:'Final Chest'};
function rewards(g,m,inspect) {
  const group=node('div','','beast-drops');
  if(!m.drops.length) group.append(node('p','No listed drops.'));
  for(const d of m.drops) {
    const row=node('div','','beast-drop'), items=node('div','','drop-items');
    const condition=conditions[d.condition] ?? d.condition;
    const ids=d.encounter_ids ?? d.pack_ids;
    const where=ids?.length?'Pack '+ids.join(', '):d.region;
    const terms=node('div','','drop-terms');
    terms.append(node('b',rate(d),'drop-rate'),node('span',condition));
    if(where) terms.append(node('small',where));
    row.append(terms,items);
    function add(id,qty) {
      const item=g.items.find(i=>i.id===id);
      if(!item) return;
      const link=action('',()=>inspect(item),'drop-link');
      link.dataset.rarity=item.rarity;
      link.dataset.item=id;
      link.append(itemIcon(item),node('strong',item.name));
      if(qty) link.append(node('small','×'+qty));
      items.append(link);
    }
    if(d.item_id) add(d.item_id,d.qty);
    for(const i of d.items ?? []) add(i.id,i.count ?? i.base_count+' base');
    const pool=d.rotation ?? d.pick_one;
    if(pool?.length) {
      items.append(node('small','One of'));
      for(const id of pool) add(id);
    }
    if(d.fallback) {
      items.append(node('small','Fallback'));
      add(d.fallback);
    }
    if(d.rule) items.append(node('small',d.rule));
    group.append(row);
  }
  return group;
}

function packsFor(g,m) {
  return g.packs.filter(p=>p.members.some(u=>u.kind===m.kind && (!m.is_archmonster || !p.dungeon && u.leader)));
}

// Follow the spoils: drop, recipe, then the panoply that recipe belongs to.
function panoplies(g,m) {
  const spoils=new Set(m.drops.flatMap(dropIds)), sets=new Set();
  for(const r of g.workshop_recipes ?? []) {
    if(r.ingredients.some(([id])=>spoils.has(id))) spoils.add(r.output);
  }
  for(const set of g.panoplies ?? []) if(set.pieces.some(id=>spoils.has(id))) sets.add(set);
  return [...sets];
}

function spawns(g,m,{locate,go}) {
  const group=node('div','','beast-spawns'), packs=packsFor(g,m);
  for(const p of packs) {
    const row=node('div','','beast-pack'), detail=node('div','');
    const location=p.zone_id?zone(g,p):zone(g,m);
    const member=p.members.find(u=>u.kind===m.kind);
    const dungeon=g.dungeons.find(d=>d.id===p.id);
    const title=p.id===15?'Rehearsal':dungeon?.name;
    detail.append(node('b','Pack '+p.id+' · Lv '+(member.pack_level ?? p.level)+' · '+location));
    if(dungeon) detail.append(chips('',[chip(title+' · Room '+member.room,()=>go('zones',dungeon.id),'zones',dungeon.id)]));
    else if(title) detail.append(node('small',title));
    detail.append(node('small',p.base_xp+' XP · '+p.sunmarks+' Sunmarks'+(p.one_time?' · First clear':'')));
    if(dungeon) detail.append(node('small','Resonance · '+dungeon.base_xp+' base XP'));
    const button=action('Locate',()=>locate(p),'beast-locate');
    button.setAttribute('aria-label','Locate pack '+p.id+' on map · '+location);
    row.append(detail,button);
    group.append(row);
  }
  if(!packs.length) group.append(action('Locate on map',()=>locate(m),'beast-locate'));
  return group;
}

function dossier(g,m,pane,actions) {
  actions.preview.clear(dialog());
  pane.scrollTop=0;
  if(!m.family_id) {
    pane.replaceChildren(node('h3',m.name),node('p',m.lore),node('small','Frontier family · No recorded species yet'),
      chips('',[chip(zone(g,m),()=>actions.go('zones',m.zone_id),'zones',m.zone_id)]));
    return;
  }
  const sets=panoplies(g,m), lore=loreAbout(actions.store,m.name);
  const notes=[m.lore_blurb,m.behavior_note].filter(Boolean).map(text=>node('p',text,'beast-note'));
  pane.replaceChildren(showcase(g,m,actions),node('p',m.lore,'beast-lore'),...notes,
    node('h4','Elemental resistances'),resistanceBars(m),
    node('h4','Spells & tactics'),tactics(m),
    node('h4','Drops'),rewards(g,m,actions.inspect),
    ...sets.length?[chips('Panoplies',sets.map(s=>chip(s.name,()=>actions.go('items',s.id ?? s.name),'items',s.id ?? s.name)))]:[],
    ...lore.length?[chips(actions.store.t('grimoire'),loreChips(actions.store,lore,actions.go))]:[],
    node('h4','Spawn packs'),spawns(g,m,actions));
}

function searchable(g,m) {
  const text=[m.name,m.lore,m.lore_blurb,m.behavior_note,zone(g,m),m.ai_archetype];
  if(m.family_id) {
    text.push(family(g,m),band(m),m.is_archmonster?'Archmonster':m.is_boss?'Boss':'');
    for(const s of m.spells ?? []) text.push(s.name,s.element,s.effect_summary);
    for(const d of m.drops) {
      text.push(d.condition,rate(d),...dropIds(d).map(id=>nameOf(g.items,id)));
    }
    for(const pack of packsFor(g,m)) text.push('Pack '+pack.id);
  }
  return text.join(' ').toLowerCase();
}

export function bestiary(g,matches,search,results,actions) {
  const filtered=matches.filter(m=>!search || searchable(g,m).includes(search));
  if(!filtered.length) {
    results.replaceChildren(node('p','No matches. Try another name or clear the filters.'));
    return;
  }
  const list=node('nav','','beast-list'), pane=node('article','','beast-dossier');
  list.setAttribute('aria-label','Bestiary records');
  pane.setAttribute('aria-label','Monster dossier');
  pane.tabIndex=0;
  function select(m) {
    actions.choose(key(m));
    for(const [i,row] of Array.from(list.children).entries()) row.setAttribute('aria-pressed',String(filtered[i]===m));
    dossier(g,m,pane,actions);
  }
  for(const m of filtered) list.append(entry(g,m,()=>select(m)));
  results.replaceChildren(list,pane);
  const first=filtered.find(m=>key(m)===actions.chosen) ?? filtered[0];
  select(first);
  if(first!==filtered[0]) list.children[filtered.indexOf(first)].scrollIntoView?.({block:'nearest'});
}
