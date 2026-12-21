import { blockingDialog } from './atelier_wm.js?v=32';
import { bus, get, inWorld, node, sessionState, set, tr } from '../state.js?v=32';
import { craftItem, itemsById, loadCatalog, professionProgress, professions, stations, workshopRecipes, workshops } from '../api.js?v=32';
import { ui } from './catalog.js?v=32';
import { humanize } from './island.js?v=32';
import { bonuses, itemIcon } from './inventory.js?v=32';
import { setBadge } from './sets.js?v=32';

function jobBar({profession_id,level,xp}) {
  const box=node('div','','job'), bar=node('progress','');
  const name=professions[profession_id], cap=level===20;
  bar.max=level*100;
  bar.value=cap?bar.max:xp;
  bar.setAttribute('aria-label',name+' '+tr('combat_xp'));
  box.append(node('b',name),node('span',tr('chars_level_short')+' '+level),
    bar,node('small',cap?'MAX':xp+' / '+bar.max+' '+tr('combat_xp')));
  return box;
}

const sampleBits={mat_ley_herb:1,mat_tide_pearl:2,mat_amber_shard:4};
function recipeCard(hero,recipe,order,job,inspect) {
  const {output,ingredients,xp}=recipe, item=itemsById.get(output);
  const card=node('article','','order'), header=node('div','','row'), info=node('div','');
  const action=node('button',tr('altar_craft'),'primary');
  action.disabled=false;
  action.setAttribute('aria-label',tr('altar_craft')+' · '+item.name);
  action.onclick=()=>order(recipe);
  info.append(node('h3',item.name),node('small',professions[job.profession_id]+(job.level===20?'':' · +'+xp+' XP')));
  header.append(itemIcon(item),info,node('b','×'+(hero.inventory[output]??0)));
  card.dataset.rarity=item.rarity;
  card.append(header);
  if(item.kind==='gear') card.append(node('span',bonuses(item.stats),'output-stats'));
  setBadge(card,item,hero);
  const materials=node('div','','materials');
  for(const [id,needed] of ingredients) {
    const stack=itemsById.get(id), have=hero.inventory[id]??0, m=hero.milestones;
    const reserve=m['quest_done:Q0.4']!==1 && (m.dawnbreak_sample_mask & sampleBits[id])?1:0;
    const missing=have-reserve<needed;
    const row=node('div','',missing?'short':'ready');
    row.append(itemIcon(stack),node('span',stack.name),node('b',have+' / '+needed));
    if(reserve) row.append(node('small','1 '+ui('reserved')));
    if(missing) action.disabled=true;
    materials.append(row);
  }
  card.append(materials,action);
  if(item.kind==='gear') {
    card.tabIndex=0;
    card.onpointerenter=card.onfocusin=()=>inspect(item);
    card.onpointerleave=card.onfocusout=()=>inspect(null);
    card.onclick=e=>{if(e.target!==action) inspect(item)};
  }
  return card;
}

export function artisan(game,requests,record,preview) {
  const modal=get('workshop-modal'), list=get('station-recipes'), note=get('craft-toast');
  let revision=0, sheetRevision=0, pending;
  const active=visit=>inWorld() && requests.visit()===visit;
  async function jobs() {
    const id=sessionState.character.char_id;
    const [,data]=await Promise.all([loadCatalog(),professionProgress(id)]);
    if(data.character_id!==id) throw new Error('invalid_session');
    return data.professions;
  }
  async function sheet() {
    const visit=requests.visit(), current=++sheetRevision, strip=get('sheet-jobs');
    set('jobs-heading',ui('professions'));
    strip.textContent='…';
    try {
      const levels=await jobs();
      if(active(visit) && current===sheetRevision) strip.replaceChildren(...levels.map(jobBar));
    } catch {
      if(active(visit) && current===sheetRevision) strip.textContent=ui('unavailable');
    }
  }
  async function open(station) {
    if(!game.online() || document.body.matches('.combat,.fitting') || blockingDialog()) return;
    const current=++revision, visit=requests.visit();
    const live=()=>active(visit) && revision===current && modal.open;
    let recipes,levels,working=false;
    const draw=hero=>{
      preview.clear(modal);
      const ids=new Set(recipes.map(r=>r.profession_id));
      get('station-jobs').replaceChildren(...Array.from(ids,id=>jobBar(levels.get(id))));
      list.replaceChildren(...recipes.map(r=>recipeCard(hero,r,order,levels.get(r.profession_id),item=>preview.show(modal,item))));
    };
    async function refresh() {
      const [hero,progress]=await Promise.all([requests.refresh(),jobs()]);
      if(!live() || !hero) return;
      const stand=stations.find(s=>s.station_id===station);
      set('station-title',humanize(stand.key));
      recipes=workshopRecipes.filter(r=>r.station_id===station);
      levels=new Map(progress.map(job=>[job.profession_id,job]));
      draw(hero);
      return hero;
    }
    function toast(text,success=false) {
      note.classList.toggle('success',success);
      note.textContent=text;
    }
    async function order(recipe) {
      if(!live() || working) return;
      if(!game.online()) return toast(tr('network_error'));
      working=list.inert=true;
      toast('…');
      try {
        let job;
        pending=requests.sync(async id=>{
          const {character,inventory,profession}=await craftItem(id,recipe.recipe_id,station);
          job=profession;
          return {...character,inventory};
        }).finally(()=>{pending=undefined});
        const hero=await pending;
        if(!hero || !active(visit)) return;
        const before=levels.get(job.profession_id);
        const gain=(job.level-before.level)*(job.level+before.level-1)*50+job.xp-before.xp;
        const message=ui('crafted')+' '+itemsById.get(recipe.output).name+' · '+professions[job.profession_id]+
          (gain?' +'+gain+' XP':' MAX');
        record(message);
        bus.emit('AudioCue','ui_bell_confirm');
        if(get('char-modal').open) void sheet();
        if(!live()) return;
        levels.set(job.profession_id,job);
        draw(hero);
        toast(message,true);
      } catch(error) {
        if(!live()) return;
        bus.emit('AudioCue','ui_wood_deny');
        // A dropped reply might follow a commit. Never replay a spend.
        try {
          await refresh();
          if(live()) toast(ui(({insufficient_materials:'missing',harvest_too_far:'returnStation'})[error.message] || 'uncertain'));
        } catch {
          if(live()) { list.replaceChildren(); toast(ui('unavailable')); }
        }
      } finally {
        if(live()) working=list.inert=false;
      }
    }
    set('artisan-label',ui('workshop'));
    set('station-title','…');
    get('station-jobs').replaceChildren();
    list.replaceChildren();
    list.inert=false;
    toast('');
    modal.showModal();
    modal.scrollTop=0;
    bus.emit('AudioCue','ui_parchment');
    try {
      // Reopening during a spend must read both inventory and XP after its receipt.
      if(pending) await pending.catch(()=>{});
      if(!live()) return;
      const hero=await refresh(), lesson=workshops[station];
      if(hero && lesson && hero.milestones[lesson.milestone_id]) record(humanize(lesson.key)+' · '+tr('hud_quest_done'));
    } catch {
      if(live()) toast(ui('unavailable'));
    }
  }
  return {sheet,open};
}
