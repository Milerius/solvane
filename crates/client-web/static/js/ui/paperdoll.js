import { icon as symbol } from './atelier_icons.js?v=32';
import { catalogRev, itemsById, request } from '../api.js?v=32';
import { get, node, tr } from '../state.js?v=32';
import { ui } from './catalog.js?v=32';
import { setBadge } from './sets.js?v=32';

// Model indices are independent of the twelve positions in a saved build.
export const slotKeys=['head','main_hand','offhand','cloak'];
export const socketNames=['helm','weapon','offhand','cloak'];
export const socketName=i=>tr('equip_'+socketNames[i]);
const keys=['head','cloak','main_hand','offhand','amulet','breastplate','belt','boots','ring1','ring2','charm','companion'];
const labels=['Head','Cloak','Main Hand','Offhand','Amulet','Breastplate','Belt','Boots','Ring 1','Ring 2','Charm','Companion'];
const positions=[0,4,5,6,7,10,1,2,3,8,9,11];
export const worn=hero=>hero.worn ?? hero.slots ?? hero.equipment_items;
export const full=hero=>worn(hero).length===12;
export const model=item=>slotKeys.indexOf(item.slot==='weapon'?'main_hand':item.slot);
export const label=(hero,i)=>full(hero)?labels[i]:socketName(i);
export function itemSlot(hero,item,filter=null) {
  if(!full(hero)) return model(item);
  const old=worn(hero).indexOf(item.id);
  if(old>=0) return old;
  const slot=item.slot_id ?? keys.indexOf(item.slot);
  if(slot===8) return filter===9 || filter!==8 && worn(hero)[8] && !worn(hero)[9]?9:8;
  return slot;
}
export function fits(item,i) {
  if(item?.kind!=='gear') return false;
  return item.slot_mask!==undefined?!!(item.slot_mask & (1<<i)):model(item)===i;
}
export function conflict(hero,item,slot) {
  if(!full(hero) || worn(hero)[slot]===item.id) return '';
  if(slot===3 && hero.offhand_locked) return 'Locked by 2H Weapon';
  if(item.item_level>hero.level && !hero.legacy_access?.includes(item.id)) return 'Requires Lv '+item.item_level;
  if(['relic','epic'].includes(item.rarity) &&
    worn(hero).some((id,i)=>i!==slot && itemsById.get(id)?.rarity===item.rarity)) {
    return 'Remove your current '+ui(item.rarity)+' first.';
  }
  return '';
}
export function equipFields(hero,slot,item_id) {
  return hero.version && catalogRev?{slot,item_id,expected_version:String(hero.version),catalog_rev:catalogRev}:
    {slot:full(hero)?slot:slotKeys[slot],item_id};
}

// Receipts are immutable for a particular observed build. Dropping that
// hero object on a server refresh also drops the cache and any in-flight keys.
const previews=new WeakMap();
function projection(hero,slot,item_id) {
  const fields=equipFields(hero,slot,item_id);
  const key=JSON.stringify([hero.char_id,fields.expected_version,fields.catalog_rev,slot,item_id]);
  if(!previews.has(hero)) previews.set(hero,new Map());
  const cache=previews.get(hero);
  if(!cache.has(key)) {
    const pending=request('character/equip/preview','POST',{character_id:hero.char_id,...fields}).then(result=>{
      const next=result?.character;
      if(next?.char_id!==hero.char_id || String(next.version)!==String(hero.version) || !next.stats) throw new Error();
      return result;
    }).catch(error=>{cache.delete(key);throw error});
    cache.set(key,pending);
  }
  return cache.get(key);
}
export function previewChanges(hero,slot,item_id,box,format) {
  box.textContent=ui('previewStats');
  // Results belong to this particular comparison node. A superseded response
  // can only update its own detached subtree, never a new pin or the roster.
  return projection(hero,slot,item_id).then(({character:next,auto_removed})=>{
    box.replaceChildren();
    const deltas=[];
    function delta(name,value) {
      if(!Number.isFinite(value) || !value) return;
      const text=format(name,value),tone=value>0?'gain':'loss';
      deltas.push({text,tone});
      box.append(node('span',text,tone));
    }
    for(const k of ['max_hp','ap','mp','lp','initiative','lock','dodge','damage_pct','solar_pct','tide_pct','gale_pct','root_pct']) {
      delta(k,next.stats[k]-hero.stats[k]);
    }
    next.stats.resist?.forEach((value,i)=>delta(['Solar','Tide','Gale','Root'][i]+' resist',value-hero.stats.resist[i]));
    if(auto_removed) box.append(node('span',ui('offhandReturn').replace('{item}',itemsById.get(auto_removed)?.name ?? auto_removed),'loss automatic'));
    box.classList.toggle('many',box.children.length>4);
    if(!box.children.length) box.textContent=ui('noDelta');
    return deltas;
  }).catch(()=>{box.textContent=ui('failedPreview')});
}
export function rarity(el,item) {
  el.dataset.rarity=item.rarity ?? 'common';
  if(item.rarity==='relic' || item.rarity==='epic') el.append(node('small',ui(item.rarity),'chase'));
}
function placeholder(i) {
  return symbol(['helm','cloak','sword','buckler','amulet','plate','belt','boots','ring','ring','gem','paw'][i],'empty-socket');
}
export function renderSockets(hero,select,commit,compare,icon,leave) {
  const group=get('gear-slots'), limits=get('chase-limits'), gear=worn(hero);
  group.replaceChildren();
  limits.replaceChildren(...['relic','epic'].map(grade=>{
    const count=gear.filter(id=>itemsById.get(id)?.rarity===grade).length;
    const badge=node('b','','limit row');
    badge.append(node('i','','jewel'),ui(grade)+' '+count+'/1');
    badge.dataset.rarity=grade;
    return badge;
  }));
  const slots=full(hero)?positions:gear.map((_,i)=>i);
  const walking=document.body.classList.contains('walking');
  slots.forEach((i,n)=>{
    const item=itemsById.get(gear[i]), name=label(hero,i);
    const row=node('div','','socket'), button=node('button','',item?'tile worn':'tile');
    const lock=full(hero) && i===3 && hero.offhand_locked;
    const reason=lock?'Locked by 2H Weapon':i===11?'Act I Reserved':'';
    row.style.gridArea=(n%6+1)+' / '+(1+Math.floor(n/6));
    button.dataset.slot=i;
    if(lock) button.append(symbol('lock'),node('b','2H','chain'));
    else button.append(item?icon(item):placeholder(i));
    button.append(node('span',name,'sr'));
    button.title=reason || name+' · '+(item?.name ?? tr('equip_none'));
    button.disabled=!!reason;
    if(reason) row.title=reason;
    if(item) {
      button.dataset.item=item.id;
      rarity(button,item);
      button.title+=' · '+ui(item.rarity);
      setBadge(button,item,hero,true);
    }
    button.setAttribute('aria-label',name+' · '+button.title);
    button.onclick=()=>select(i,item);
    row.append(button);
    if(item) {
      button.onpointerenter=button.onfocus=()=>compare(item);
      button.onpointerleave=button.onblur=leave;
      const remove=node('button','×','remove');
      remove.setAttribute('aria-label',ui('unequip')+' · '+item.name);
      remove.disabled=walking;
      remove.onclick=()=>commit(item,true,i);
      row.append(remove);
    }
    group.append(row);
  });
}
