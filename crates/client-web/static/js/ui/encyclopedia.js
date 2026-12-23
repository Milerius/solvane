import { bestiary } from './bestiary.js?v=32';
import { loadGuide } from '../api.js?v=32';
import { bus, get, node } from '../state.js?v=32';
import { humanize } from './island.js?v=32';
import { equipment, panoply, recipe, setKey, zone } from './folio.js?v=32';
import { grimoire, shelfOf, shelves } from './grimoire.js?v=32';
import { tabKeys } from './links.js?v=32';

const tabs=['Bestiary','Items & Panoplies','Professions & Recipes','Zones & Dungeons'];
const LORE=4;

function entries(guide,tab) {
  switch(tab) {
    case 0: return [...guide.monsters,...guide.families.filter(f=>f.id!=='archmonsters' &&
      !guide.monsters.some(m=>m.family_id===f.id))];
    case 1: return [...guide.items,...guide.panoplies];
    case 2: return [...guide.workshop_recipes,...guide.recipes];
    default: return guide.zones;
  }
}

function tags(row,tab) {
  switch(tab) {
    case 0: return [row.family_id ?? row.id,...row.is_archmonster?['archmonsters']:[]];
    case 1: return [row.pieces?'panoply':row.kind];
    case 2: return [row.profession_id ?? 'altar'];
    default: return [row.charted_only?'charted':'live'];
  }
}

function filters(g,tab,t) {
  switch(tab) {
    case 0:return g.families.map(f=>[f.id,f.name]);
    case 1:return [...[...new Set(g.items.map(i=>i.kind))].map(k=>[k,humanize(k)]),['panoply','Panoplies']];
    case 2:return [...g.professions.map((name,i)=>[i,name]),['altar','Tally Altar']];
    case LORE:return shelves.map(key=>[key,t(key)]);
    default:return [['live','Open world'],['charted','Charted islands']];
  }
}

export function encyclopedia(preview,atlas,store) {
  const dialog=get('encyclopedia-modal'), query=get('guide-query'), results=get('guide-results');
  const menu=get('guide-tabs'), sidebar=get('guide-filters'), back=get('guide-back');
  const selected=new Set(), trail=[], t=key=>store?.t(key) ?? 'Lore & Grimoire';
  let tab=0,guide,chosen,here,shelf;
  function locate(pack) {
    preview.clear(dialog);
    dialog.close();
    atlas.locate(pack);
  }
  // Where a link lands. Monsters live in their own list, so the caller has
  // already selected the dossier and only needs its row.
  function find(id) {
    const keys=['monster','item','panoply','recipe','dungeon','zone','lore'];
    return [...results.querySelectorAll('.beast-row'),...results.querySelectorAll('.dungeon-entry'),...results.children]
      .find(el=>keys.some(key=>String(el.dataset?.[key])===String(id)));
  }
  function pulse(target) {
    for(const old of results.querySelectorAll('.located')) old.classList.toggle('located',false);
    target.tabIndex=-1;
    target.classList.toggle('located',true);
    target.focus({preventScroll:true});
    const calm=globalThis.matchMedia?.('(prefers-reduced-motion: reduce)').matches;
    target.scrollIntoView?.({block:'center',behavior:calm?'auto':'smooth'});
  }
  /** Open the exact record: right tab, no conflicting filter, card in view. */
  function openEncyclopediaTarget(key,id,returning=false) {
    const index=typeof key==='number'?key:tabKeys.indexOf(key);
    if(index<0 || !tabKeys[index]) return false;
    if(!dialog.open || !guide) {
      if(!dialog.open) dialog.showModal();
      return open().then(()=>!!guide && openEncyclopediaTarget(index,id,returning));
    }
    if(!returning && here) trail.push(here);
    back.hidden=!trail.length;
    const family=index===0 && guide.families.some(f=>f.id===id) && guide.monsters.some(m=>m.family_id===id || id==='archmonsters');
    if(index===0) chosen=family?undefined:id;
    select(index,family?id:index===LORE?shelfOf(id):undefined);
    here=[index,id];
    const target=family?results.querySelector('.beast-row'):find(id);
    if(target) pulse(target);
    return !!target;
  }
  function paint() {
    if(!guide) return;
    preview.clear(dialog);
    const search=query.value.trim().toLowerCase(), context={preview,locate,store,go:openEncyclopediaTarget};
    results.classList.toggle('bestiary',tab===0);
    if(tab===LORE) {
      results.replaceChildren(...grimoire(store,guide,{...context,search,selected}));
      results.scrollTop=0;
      return;
    }
    const matches=entries(guide,tab).filter(row=>!selected.size || tags(row,tab).some(key=>selected.has(key)));
    if(tab===0) {
      return bestiary(guide,matches,search,results,{
        ...context,chosen,choose:id=>{chosen=id;here=[0,id]},inspect:item=>openEncyclopediaTarget('items',item.id)
      });
    }
    const cards=[];
    for(const row of matches) {
      const make=tab===1 && row.pieces?panoply:[null,equipment,recipe,zone][tab], box=make(guide,row,context);
      if(!search || box.textContent.toLowerCase().includes(search)) cards.push(box);
    }
    results.replaceChildren(...cards.length?cards:[node('p','No matches. Try another name or clear the filters.')]);
    results.scrollTop=0;
  }
  function select(index,only) {
    tab=index;
    here=[tab];
    query.value='';
    selected.clear();
    if(only!==undefined) selected.add(only);
    menu.replaceChildren(...[...tabs,t('grimoire')].map((name,i)=>{
      const button=node('button',name);
      button.setAttribute('aria-pressed',String(i===tab));
      button.onclick=()=>select(i);
      return button;
    }));
    sidebar.replaceChildren(node('strong',['Families','Types','Professions','Routes',t('shelves')][tab]));
    for(const [key,name] of filters(guide,tab,t)) {
      const row=node('label',''), check=node('input','');
      check.type='checkbox';
      check.checked=selected.has(key);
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
  async function open(monster,workshop) {
    results.textContent='Opening the archives…';
    trail.length=0;
    back.hidden=true;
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
    } catch(error) {
      console.warn('Encyclopedia unavailable',error);
      results.textContent='Archives unavailable. Reopen to retry.';
    }
  }
  query.oninput=paint;
  back.onclick=()=>{
    const last=trail.pop();
    back.hidden=!trail.length;
    if(!last) return;
    if(last[1]===undefined) select(last[0]);
    else openEncyclopediaTarget(...last,true);
  };
  // A page filed or translated while the shelves are open appears in place.
  bus.on('Prestige',()=>{
    const next=[store?.pack?.locale,store?.book?.discovered_lore_ids.length].join();
    if(next===shelf) return;
    shelf=next;
    if(dialog.open && guide && tab===LORE) select(LORE,[...selected][0]);
  });
  return Object.assign(open,{target:openEncyclopediaTarget});
}
