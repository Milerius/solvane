import { bestiary } from './bestiary.js?v=32';
import { rarity } from './paperdoll.js?v=32';
import { setBadge, describe } from './sets.js?v=32';
import { loadGuide } from '../api.js?v=32';
import { get, node, sessionState, tr } from '../state.js?v=32';
import { itemIcon, bonuses } from './inventory.js?v=32';
import { humanize } from './island.js?v=32';

const tabs=['Bestiary','Items & Panoplies','Professions & Recipes','Zones & Dungeons'];
const band=row=>'Lv '+row.level_range.join('-');
const nameOf=(rows,id)=>rows.find(row=>row.id===id)?.name ?? id;
const station=(guide,r)=>humanize(guide.workshops.find(w=>w.station_id===r.station_id)?.key ?? 'workshop');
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

function equipment(guide,item,preview) {
  const box=card(item.name,[item.rarity,item.slot ?? item.kind].join(' · '),itemIcon(item));
  box.dataset.item=item.id;
  rarity(box,item);
  if(item.desc && item.desc!==item.name) box.append(node('p',item.desc));
  const stats=values(item.stats);
  if(stats) box.append(node('b',stats));
  const sources=new Set();
  if(item.drop_region) sources.add('Drop · '+item.drop_region);
  for(const r of guide.workshop_recipes.filter(r=>r.output===item.id)) {
    sources.add(guide.professions[r.profession_id]+' · '+station(guide,r));
  }
  for(const m of guide.monsters.filter(m=>!m.is_archmonster)) {
    for(const d of m.drops) {
      if(d.item_id===item.id || d.items?.some(i=>i.id===item.id) || d.pick_one?.includes(item.id) ||
          d.rotation?.includes(item.id) || d.fallback===item.id)
        sources.add(d.condition+' · '+m.name);
    }
  }
  if(item.substitute_for) sources.add('Resonance chest · Replaces '+nameOf(guide.items,item.substitute_for));
  for(const text of sources) box.append(node('span',text));
  const set=guide.panoplies.find(set=>set.pieces.includes(item.id));
  if(set) setBadge(box,item,sessionState.character,false,set);
  if(item.kind==='gear') {
    const button=node('button','3D Preview');
    button.onclick=()=>preview.show(get('encyclopedia-modal'),item);
    box.append(button);
  }
  return box;
}

function recipe(guide,r) {
  if(!r.output) {
    const charm=card(tr(r.name_key) || r.id,'Tally Altar · '+r.region);
    charm.append(node('span',r.seal_cost+' Seals · '+r.kamas_cost+' Sunmarks'),node('b',bonuses(r.stat_bonuses)));
    return charm;
  }
  const item=guide.items.find(i=>i.id===r.output);
  const box=card(item.name,guide.professions[r.profession_id]+' · Lv '+r.minimum_level,itemIcon(item));
  rarity(box,item);
  box.append(node('b',station(guide,r)+' · +'+r.xp+' XP'));
  for(const [id,n] of r.ingredients) box.append(node('span',n+' × '+nameOf(guide.items,id)));
  return box;
}

function zone(guide,z) {
  const locked=z.locked || z.quest_id && !sessionState.character.milestones['quest_done:'+z.quest_id];
  const box=card(z.name,band(z)+(locked?' · Locked':''));
  if(z.unlock_quest) box.append(node('b',[z.quest_id,z.unlock_quest].filter(Boolean).join(' · ')));
  if(z.requires) box.append(node('span',z.requires));
  const districts=guide.districts.filter(d=>d.zone_id===z.id);
  if(districts.length) box.append(node('span',districts.map(d=>d.id+' '+band(d)).join(' · ')));
  for(const d of guide.dungeons.filter(d=>d.zone_id===z.id)) {
    box.append(node('h3',d.name+' · '+band(d)),node('p',d.rooms.join(' · ')));
    for(const t of d.tiers) box.append(node('span','Resonance '+t.tier+' · Foes '+t.enemy_pct+
      '% · XP '+t.reward_pct+'% · Objective '+t.objective_pct+'% · '+t.tokens+' token'));
  }
  return box;
}

function entries(guide,tab) {
  switch(tab) {
    case 0: return [...guide.monsters,...guide.families.filter(f=>f.id!=='archmonsters' &&
      !guide.monsters.some(m=>m.family_id===f.id))];
    case 1: return guide.items;
    case 2: return [...guide.workshop_recipes,...guide.recipes];
    default: return guide.zones;
  }
}

function tags(row,tab) {
  switch(tab) {
    case 0: return [row.family_id ?? row.id,...row.is_archmonster?['archmonsters']:[]];
    case 1: return [row.kind];
    case 2: return [row.profession_id ?? 'altar'];
    default: return [row.charted_only?'charted':'live'];
  }
}

function filters(g,tab) {
  switch(tab) {
    case 0:return g.families.map(f=>[f.id,f.name]);
    case 1:return [...new Set(g.items.map(i=>i.kind))].map(k=>[k,humanize(k)]);
    case 2:return [...g.professions.map((name,i)=>[i,name]),['altar','Tally Altar']];
    default:return [['live','Open world'],['charted','Charted islands']];
  }
}

export function encyclopedia(preview,atlas) {
  const dialog=get('encyclopedia-modal'), query=get('guide-query'), results=get('guide-results');
  const menu=get('guide-tabs'), sidebar=get('guide-filters');
  const selected=new Set();
  let tab=0,guide,chosen;
  function inspect(item) {
    select(1);
    const target=Array.from(results.children).find(row=>row.dataset.item===item.id);
    if(target) {
      target.tabIndex=-1;
      target.classList.toggle('located',true);
      target.focus();
      target.scrollIntoView?.({block:'center'});
    }
  }
  function paint() {
    if(!guide) return;
    preview.clear(dialog);
    const cards=[];
    const search=query.value.trim().toLowerCase();
    const matches=entries(guide,tab).filter(row=>!selected.size || tags(row,tab).some(key=>selected.has(key)));
    results.classList.toggle('bestiary',tab===0);
    if(tab===0) {
      return bestiary(guide,matches,search,results,{
        chosen,choose:id=>{chosen=id},preview,inspect,
        locate:pack=>{preview.clear(dialog);dialog.close();atlas.locate(pack)}
      });
    }
    for(const row of matches) {
      const box=[null,equipment,recipe,zone][tab](guide,row,preview);
      if(!search || box.textContent.toLowerCase().includes(search)) cards.push(box);
    }
    results.replaceChildren(...cards.length?cards:[node('p','No matches. Try another name or clear the filters.')]);
    results.scrollTop=0;
  }
  function select(index) {
    tab=index;
    query.value='';
    selected.clear();
    menu.replaceChildren(...tabs.map((name,i)=>{
      const button=node('button',name);
      button.setAttribute('aria-pressed',String(i===tab));
      button.onclick=()=>select(i);
      return button;
    }));
    sidebar.replaceChildren(node('strong',['Families','Types','Professions','Routes'][tab]));
    for(const [key,name] of filters(guide,tab)) {
      const row=node('label',''), check=node('input','');
      check.type='checkbox';
      check.onchange=()=>{
        if(check.checked) selected.add(key);
        else selected.delete(key);
        paint();
      };
      row.append(check,node('span',name));
      sidebar.append(row);
    }
    paint();
  }
  query.oninput=paint;
  return async (monster,workshop)=>{
    results.textContent='Opening the archives…';
    try {
      guide=await loadGuide();
      if(dialog.open) {
        if(monster) {tab=0;chosen=monster.id;}
        select(workshop?2:tab);
        if(workshop) {
          query.value=humanize(workshop.key);
          paint();
        }
      }
    } catch { results.textContent='Archives unavailable. Reopen to retry.'; }
  };
}
