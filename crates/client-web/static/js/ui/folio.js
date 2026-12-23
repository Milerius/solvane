// Item, panoply, recipe and zone cards of the Encyclopedia, joined by links.
import { get, node, sessionState, tr } from '../state.js?v=32';
import { rarity } from './paperdoll.js?v=32';
import { setBadge, describe } from './sets.js?v=32';
import { itemIcon, bonuses } from './inventory.js?v=32';
import { humanize } from './island.js?v=32';
import { chip, chips, dropIds, loreAbout, loreChips, rate } from './links.js?v=32';
import { zoneDocs } from './grimoire.js?v=32';

const band=row=>'Lv '+row.level_range.join('-');
export const nameOf=(rows,id)=>rows.find(row=>row.id===id)?.name ?? id;
export const setKey=set=>set.id ?? set.name;
const stand=(guide,r)=>guide.workshops.find(w=>w.station_id===r.station_id);
const values=(stats={})=>stats.elements?describe(stats):Object.entries(stats).filter(([,n])=>n).map(([k,n])=>
  (n>0?'+':'')+n+(k.endsWith('_pct') || k==='mastery'?'% ':' ')+humanize(k.replace('_pct',''))).join(' · ');

function card(name,label,art) {
  const box=node('article','','folio-card'), head=node('div','','row');
  if(art) head.append(art);
  const title=node('div','');
  title.append(node('small',label),node('h3',name));
  head.append(title);
  box.append(head);
  return box;
}
// Two or more rows can lead to the same record. One chip each is enough.
function link(guide,go,tab,rows,id,text=nameOf(rows,id)) {
  return rows.some(r=>r.id===id)?chip(text,()=>go(tab,id),tab,id):node('span',text);
}
const locatable=w=>w && w.x_mm!==undefined && w.z_mm!==undefined;
function station(guide,r,locate) {
  const w=stand(guide,r), name=humanize(w?.key ?? 'workshop');
  if(!locate || !locatable(w)) return node('span',name);
  const place=chip(name,()=>locate({zone_id:w.zone_id ?? (w.station_id<7?'dawnbreak':'valdoria'),
    goal:{x:w.x_mm/1000,z:w.z_mm/1000,name}}));
  place.setAttribute('aria-label','Locate '+name+' on map');
  return place;
}

export function equipment(guide,item,{preview,go,store}) {
  const box=card(item.name,[item.rarity,item.slot ?? item.kind].join(' · '),itemIcon(item));
  box.dataset.item=item.id;
  rarity(box,item);
  if(item.kind==='gear') {
    const button=node('button','3D Preview','preview-gear');
    button.onclick=()=>preview.show(get('encyclopedia-modal'),item);
    box.append(button);
  }
  if(item.desc && item.desc!==item.name) box.append(node('p',item.desc));
  const stats=values(item.stats);
  if(stats) box.append(node('b',stats));
  if(item.drop_region) {
    const z=guide.zones.find(z=>z.id===item.drop_region.toLowerCase());
    box.append(z?chip('Drop · '+item.drop_region,()=>go('zones',z.id),'zones',z.id):node('span','Drop · '+item.drop_region));
  }
  const made=guide.workshop_recipes.filter(r=>r.output===item.id).map(r=>
    chip(guide.professions[r.profession_id]+' · '+humanize(stand(guide,r)?.key ?? 'workshop'),
      ()=>go('recipes',r.recipe_id ?? r.output),'recipes',r.recipe_id ?? r.output));
  if(made.length) box.append(chips('Crafted by',made));
  const sources=new Map();
  for(const m of guide.monsters.filter(m=>!m.is_archmonster)) for(const d of m.drops) {
    if(dropIds(d).includes(item.id)) sources.set([d.condition,rate(d),m.name].join(' · '),m.id ?? m.name);
  }
  if(sources.size) box.append(chips('Dropped by',[...sources].map(([text,id])=>chip(text,()=>go('bestiary',id),'bestiary',id))));
  const uses=guide.workshop_recipes.filter(r=>r.ingredients.some(([id])=>id===item.id));
  if(uses.length) box.append(chips('Used in',uses.map(r=>
    chip(nameOf(guide.items,r.output),()=>go('recipes',r.recipe_id ?? r.output),'recipes',r.recipe_id ?? r.output))));
  if(item.substitute_for) box.append(chips('Resonance chest · Replaces',[link(guide,go,'items',guide.items,item.substitute_for)]));
  const set=guide.panoplies.find(set=>set.pieces.includes(item.id));
  if(set) {
    setBadge(box,item,sessionState.character,false,set);
    box.append(chips('Panoply',[chip(set.name,()=>go('items',setKey(set)),'items',setKey(set))]));
  }
  const lore=loreAbout(store,item.name);
  if(lore.length) box.append(chips(store.t('grimoire'),loreChips(store,lore,go)));
  return box;
}

export function panoply(guide,set,{go}) {
  const box=card(set.name,'Panoply'), gear=sessionState.character;
  const worn=gear.worn ?? gear.slots ?? gear.equipment_items;
  box.dataset.panoply=setKey(set);
  box.append(chips('Pieces',set.pieces.map(id=>link(guide,go,'items',guide.items,id,(worn.includes(id)?'✓ ':'')+nameOf(guide.items,id)))));
  setBadge(box,{id:set.pieces[0]},gear,false,set);
  const families=guide.families.filter(f=>f.panoply_ids?.includes(set.id));
  if(families.length) box.append(chips('Family',families.map(f=>chip(f.name,()=>go('bestiary',f.id),'bestiary',f.id))));
  return box;
}

export function recipe(guide,r,{go,locate}) {
  if(!r.output) {
    const charm=card(tr(r.name_key) || r.id,'Tally Altar · '+r.region), z=guide.zones.find(z=>z.id===r.region?.toLowerCase());
    charm.dataset.recipe=r.id;
    charm.append(node('span',r.seal_cost+' Seals · '+r.kamas_cost+' Sunmarks'),node('b',bonuses(r.stat_bonuses)));
    if(z) charm.append(chips('Seals from',[chip(z.name,()=>go('zones',z.id),'zones',z.id)]));
    return charm;
  }
  const item=guide.items.find(i=>i.id===r.output);
  const box=card(item?.name ?? r.output,guide.professions[r.profession_id]+' · Lv '+r.minimum_level,item && itemIcon(item));
  box.dataset.recipe=r.recipe_id ?? r.output;
  if(item) rarity(box,item);
  box.append(chips('',[station(guide,r,locate),node('b','+'+r.xp+' XP')]),
    chips('Ingredients',r.ingredients.map(([id,n])=>link(guide,go,'items',guide.items,id,n+' × '+nameOf(guide.items,id)))));
  if(item) box.append(chips('Makes',[link(guide,go,'items',guide.items,item.id)]));
  return box;
}

function dungeon(guide,d,go) {
  const box=node('section','','dungeon-entry');
  box.dataset.dungeon=d.id ?? d.name;
  box.append(node('h3',d.name+' · '+band(d)),node('p',d.rooms.join(' · ')));
  const kinds=new Set(guide.packs?.find(p=>p.id===d.id)?.members.map(u=>u.kind));
  const foes=guide.monsters.filter(m=>!m.is_archmonster && kinds.has(m.kind));
  if(foes.length) box.append(chips('Inside',foes.map(m=>chip((m.is_boss?'♛ ':'')+m.name,()=>go('bestiary',m.id),'bestiary',m.id))));
  if(d.rare_pool?.length) box.append(chips('Rare pool',d.rare_pool.map(id=>link(guide,go,'items',guide.items,id))));
  for(const t of d.tiers) box.append(node('span','Resonance '+t.tier+' · Foes '+t.enemy_pct+
    '% · XP '+t.reward_pct+'% · Objective '+t.objective_pct+'% · '+t.tokens+' token'));
  return box;
}

export function zone(guide,z,{go,store}) {
  const locked=z.locked || z.quest_id && !sessionState.character.milestones['quest_done:'+z.quest_id];
  const box=card(z.name,band(z)+(locked?' · Locked':''));
  box.dataset.zone=z.id;
  if(z.unlock_quest) box.append(node('b',[z.quest_id,z.unlock_quest].filter(Boolean).join(' · ')));
  if(z.requires) box.append(node('span',z.requires));
  const districts=guide.districts.filter(d=>d.zone_id===z.id);
  if(districts.length) box.append(node('span',districts.map(d=>d.id+' '+(d.name?d.name+' ':'')+band(d)).join(' · ')));
  const families=guide.families.filter(f=>f.zone_id===z.id);
  if(families.length) box.append(chips('Resident families',families.map(f=>chip(f.name,()=>go('bestiary',f.id),'bestiary',f.id))));
  const sets=guide.panoplies.filter(s=>s.id && families.some(f=>f.panoply_ids?.includes(s.id)));
  if(sets.length) box.append(chips('Panoplies',sets.map(s=>chip(s.name,()=>go('items',s.id),'items',s.id))));
  for(const d of guide.dungeons.filter(d=>d.zone_id===z.id)) box.append(dungeon(guide,d,go));
  const lore=zoneDocs(store,z.id);
  if(lore.length) box.append(chips(store.t('grimoire'),loreChips(store,lore,go)));
  return box;
}
