import { characteristics } from './characteristics.js?v=32';
import { icon as symbol, tip } from './atelier_icons.js?v=32';
import { atlasIcon } from './items.js?v=32';
import { itemSlot, model, full, worn as loadout, label, fits, conflict, previewChanges, rarity, renderSockets,
  slotKeys, socketNames, socketName } from './paperdoll.js?v=32';
import { setBadge, setChanges, describe, panoplyPicker } from './sets.js?v=32';
import { fighting, get, node, regionLabel, regionNames, sessionState, set, tr } from '../state.js?v=32';
import { catalog, elements, heroLook, ui, words } from './catalog.js?v=32';
import { gauge, levelOf, marksOf, pressed, resources, sigil, vitality } from './widgets.js?v=32';
import { equipmentSets, itemsById, recipes } from '../api.js?v=32';

const charmFields=['max_hp','damage_pct','lock','dodge'];
const statFields=[...charmFields,'solar_pct','tide_pct','gale_pct','root_pct'];
function statBonus(field,value) {
  if(field==='initiative' || field.endsWith('resist')) return (value>0?'+':'')+value+(field==='initiative'?' ':'% ')+field;
  const index=statFields.indexOf(field);
  const label=index<0?tr('combat_'+field):index===0?tr('hud_hp'):index<4?words()[8+index]:tr(elements[index-4]);
  return (value>0?'+':'')+value+(field.endsWith('_pct')?'% ':' ')+label;
}
function bonuses(stats={}) {
  if(stats.elements) return describe(stats);
  return statFields.filter(field=>stats[field]).map(field=>statBonus(field,stats[field])).join(' · ');
}
function heroSheet(hero,allocate,busy) {
  const id=heroLook(hero)[0], order=catalog.get(id);
  const {max_hp:max,ap,mp,lp}=hero.stats;
  const owned=displayCharms(hero).filter(r=>hero.unlocked_charms.includes(r.id));
  for(const seal of ['hero-crest','sheet-crest']) get(seal).replaceChildren(sigil(id));
  set('hero-level',levelOf(hero));
  set('hero-name',hero.name);
  for(const key of ['hero-title','sheet-title']) {
    set(key,hero.active_title || '');
    get(key).hidden=!hero.active_title;
    get(key).title=hero.active_title || '';
  }
  get('hero-name').title=[hero.name,hero.active_title,tr('hud_character')+' [C]'].filter(Boolean).join(' · ');
  set('sheet-name',hero.name);
  set('sheet-order',order.name()+' · '+levelOf(hero));
  if(!fighting()) {
    if(!document.body.classList.contains('walking')) vitality(max,max);
    resources(ap,mp,lp);
  }
  for(const bar of ['hero-xp','sheet-xp']) {
    gauge(bar,hero.xp,hero.level*100);
    get(bar).lastElementChild.append(' · '+levelOf(hero));
  }
  get('hero-xp').setAttribute('aria-valuenow',hero.xp);
  get('hero-xp').setAttribute('aria-valuemax',hero.level*100);
  characteristics(hero,allocate,busy);
  const wallet=get('inv-wallet');
  wallet.replaceChildren(node('b',marksOf(hero)));
  const total=Object.values(hero.inventory).reduce((n,count)=>n+Math.max(count,0),0);
  const pods=get('pods');
  pods.replaceChildren(symbol('scales'),total+' Pods');
  pods.title='Item units carried, including equipped gear';
  regionNames.forEach((name,i)=>{
    const seal=node('b',regionLabel(name)+' ','sr');
    seal.title=tr('combat_seal');
    seal.append(node('span',hero.seals[i]));
    wallet.append(seal);
  });
  const list=get('sheet-charms');
  list.replaceChildren();
  if(!owned.length) list.append(node('small',hero.unlocked_charms?.length?'…':tr('equip_none')));
  for(const recipe of owned) {
    const chip=node('b',charmName(recipe));
    chip.append(node('small',bonuses(recipe.stat_bonuses)));
    list.append(chip);
  }
}
const designs=[['helm','crown','hood'],['hammer','staff','blade'],['shield','astrolabe','pot'],['cloak','mantle','pack']];
const itemForPiece=(slot,value)=>Array.from(itemsById.values()).find(item=>
  model(item)===slot && item.piece_index===value);
const pieceName=(slot,value)=>itemForPiece(slot,value)?.name ?? tr('equip_none');
const gearOf=hero=>hero.equipment ?? hero.equipment_bytes;
function itemIcon(item) {
  const tile=atlasIcon(item.id);
  if(tile) return tile;
  if(item.kind==='gear') {
    if(model(item)>=0 && item.piece_index) return pieceIcon(model(item),item.piece_index);
    if(item.slot==='mount') return symbol(item.id,'mount-art');
    const glyph={amulet:'moon',breastplate:'shield',belt:'rune',boots:'wings',ring1:'sun',charm:'crystal'};
    return illustration('art-'+(glyph[item.slot] ?? 'lotus'),'var(--quality)');
  }
  const materials={tonic_sundew:'art-lotus',tonic_saltleaf:'art-pot',key_silent_crypt:'art-moon',
    key_bell_belfry:'art-rune',mat_meadow_down:'art-wings',mat_bridge_bell:'art-hammer',mat_dew_filament:'art-moon',
    mat_echo_shell:'art-crystal',mat_tally_brass:'art-rune',mat_muted_bronze:'art-shield',
    mat_reef_thread:'art-astrolabe',mat_sap_braid:'art-lotus',token_boss_relic:'sun'};
  const id=item.substitute_for ?? item.id;
  return illustration(materials[id] ?? id);
}
function illustration(symbol,color) {
  const svg=document.createElementNS('http://www.w3.org/2000/svg','svg');
  const use=document.createElementNS(svg.namespaceURI,'use');
  svg.setAttribute('class','tile-art');
  svg.setAttribute('aria-hidden','true');
  use.setAttribute('href','#'+symbol);
  svg.style.color=color;
  svg.append(use);
  return svg;
}
function pieceIcon(slot,value) {
  const symbol=designs[slot][Math.max(0,value-1)];
  return illustration(symbol==='pack'?symbol:'art-'+symbol,['#526777','#46d7c5','#a4a8ff','#75db89'][value]);
}
const charmName=recipe=>recipe.id==='initiate_charm'?'Initiate Charm':tr(recipe.name_key);
function displayCharms(hero) {
  if(!hero.unlocked_charms.includes('initiate_charm') || recipes.some(r=>r.id==='initiate_charm')) return recipes;
  return [{id:'initiate_charm',region:'Valdoria',stat_bonuses:{max_hp:5}},...recipes];
}
function charmIcon(recipe) {
  if(recipe.id==='initiate_charm') return illustration('sun','#ffda86');
  const shapes={sun_charm:'sun',tide_charm:'moon',amber_charm:'crystal',bell_crest_upgrade:'wings',
    astral_lens_upgrade:'rune',thorn_crown_upgrade:'lotus'};
  return illustration('art-'+shapes[recipe.id],['#ffb74e','#64cfff','#9ade78'][regionNames.indexOf(recipe.region)]);
}
function prices(hero,recipe) {
  const line=node('div','','prices'), index=regionNames.indexOf(recipe.region);
  line.append(node('small',recipe.kamas_cost+' '+tr('combat_kamas'),hero.kamas<recipe.kamas_cost?'short':''),
    node('small',recipe.seal_cost+' '+regionLabel(recipe.region)+' · '+tr('combat_seal'),hero.seals[index]<recipe.seal_cost?'short':''));
  return line;
}
function charmComparison(recipe,stats) {
  const lines=[];
  charmFields.forEach((key,i)=>{
    const extra=recipe.stat_bonuses[key];
    if(!extra) return;
    const label=words()[8+i], format=n=>i===1?'+'+n+'%':n;
    lines.push(label+' '+format(stats[key])+' → '+format(stats[key]+extra));
  });
  return lines.join(' · ');
}
function gridNavigation(grid) {
  const buttons=()=>Array.from(grid.querySelectorAll('button:not([hidden])'));
  grid.onfocusin=e=>buttons().forEach(b=>b.tabIndex=b===e.target?0:-1);
  grid.onkeydown=e=>{
    const items=buttons(), index=items.indexOf(e.target);
    const columns=getComputedStyle(grid).gridTemplateColumns.split(' ').length;
    const start=index-index%columns;
    const next={ArrowDown:index+columns,ArrowUp:index-columns,ArrowLeft:index-1,ArrowRight:index+1,
      Home:start,End:Math.min(items.length,start+columns)-1}[e.key];
    if(next===undefined) return;
    e.preventDefault();
    items[next]?.focus();
  };
}
function inspectCharm(body,action,hero,recipe,atelier) {
  const owned=hero.unlocked_charms.includes(recipe.id);
  body.append(charmIcon(recipe),node('h3',charmName(recipe)),node('b',owned?words()[12]:ui('locked')),
    node('p',bonuses(recipe.stat_bonuses)));
  if(!owned) {
    body.append(node('b',charmComparison(recipe,hero.stats)),prices(hero,recipe));
    const remaining=hero.seals[regionNames.indexOf(recipe.region)]-recipe.seal_cost;
    body.append(node('p',remaining<0 || hero.kamas<recipe.kamas_cost?tr('altar_need_funds'):
      ui('preview')+' · '+(hero.kamas-recipe.kamas_cost)+' '+tr('combat_kamas')+' · '+remaining+' '+tr('combat_seal')));
  }
  if(recipe.id==='initiate_charm') {
    action.hidden=true;
    return;
  }
  action.textContent=tr('altar_title');
  action.onclick=()=>{atelier.hide('char-modal');window.openWorldSite(3)};
}

function legacyDelta(hero,item,current,index,changes) {
  const extra=setChanges(loadout(hero),index,item?.id);
  for(const field of [...statFields,'ap','mp']) {
    const mastery=statFields.indexOf(field)>=4?extra.mastery || 0:0;
    const delta=(item?.stats[field] || 0)-(current?.stats[field] || 0)+(extra[field] || 0)+mastery;
    if(delta) changes.append(node('span',statBonus(field,delta),delta>0?'gain':'loss'));
  }
}
function inspectItem(body,action,hero,item,commit,slot,pin,placed,report) {
  const owned=hero.inventory[item.id]>0, gear=item.kind==='gear';
  const index=itemSlot(hero,item,slot), current=itemsById.get(loadout(hero)[index]), worn=current===item;
  const source=item.drop_region?regionLabel(item.drop_region):'';
  const title=node('div','','row compareTitle'), art=node('span','','loot'), info=node('div','','fill');
  body.dataset.rarity=art.dataset.rarity=item.rarity ?? 'common';
  const detail=[ui(item.rarity),gear && label(hero,index),item.two_handed && '2H',item.item_level && 'Lv '+item.item_level];
  info.append(node('h3',item.name),node('small',detail.filter(Boolean).join(' · ')));
  art.append(itemIcon(item));
  title.append(art,info);
  body.append(title);
  if(!gear) {
    body.append(node('b',[source,'x'+hero.inventory[item.id]].filter(Boolean).join(' · ')),node('p',item.desc ?? '','desc'));
    return;
  }
  const problem=!owned?'Uncollected · View sources in the Encyclopedia [B]':
    document.body.classList.contains('walking')?'Finish the dungeon to change gear.':conflict(hero,item,index);
  const against=node('div',worn?'Remove · ':ui('current')+' · ','against');
  against.append(node('b',current?.name ?? tr('equip_none')));
  const changes=node('div','','changes deltas');
  const more=node('details','','item-notes');
  more.append(node('summary',ui('details')),node('p',[source,item.desc].filter(Boolean).join(' · ')),node('b',bonuses(item.stats)));
  setBadge(more,item,hero);
  more.ontoggle=placed;
  body.append(against,changes,more);
  const projection=loadout(hero).slice();
  if(problem) {
    changes.append(node('span',problem,'loss automatic'));
    action.disabled=true;
  } else {
    projection[index]=worn?null:item.id;
    if(!worn && item.two_handed && full(hero)) projection[3]=null;
    if(hero.version) {
      if(!worn && item.two_handed && loadout(hero)[3]) {
        const name=itemsById.get(loadout(hero)[3])?.name ?? 'offhand';
        against.replaceChildren(node('b','2H · '+ui('offhandReturn').replace('{item}',name),'loss'));
      }
      void previewChanges(hero,index,projection[index],changes,statBonus).then(report);
    } else legacyDelta(hero,worn?null:item,current,index,changes);
  }
  panoplyPicker(hero,item,projection,itemIcon,pin,placed);
  action.textContent=ui(worn?'unequip':'equip');
  action.onclick=()=>commit(item,worn,index);
}

function itemInspector(commit,preview,filter,atelier) {
  const body=get('compare-body'), action=get('apply-item'), card=get('comparison'), sheet=get('char-modal');
  const group=get('gear-slots'), grids=[get('gear-grid'),get('satchel'),get('inv-charms')];
  let pinned=null, shown=null, version, timer,revision=0;
  function strip(deltas) {
    const row=get('gear-delta');
    row.hidden=!deltas?.length;
    get('sheet-order').hidden=!row.hidden;
    row.title=deltas?.map(d=>d.text).join(' · ') ?? '';
    row.replaceChildren(...(deltas ?? []).slice(0,2).map(d=>node('span',d.text,d.tone)));
    if(deltas?.length>2) row.append(' +'+(deltas.length-2));
  }
  function compare(item=pinned,live=true,force=false) {
    clearTimeout(timer);
    const hero=sessionState.character;
    if(!hero) return;
    const visible=sheet.open && !get('atelier').hidden && !fighting() && sheet.dataset.shaded!=='true';
    card.hidden=!item || !visible;
    if(visible) preview.show(sheet,live?item:pinned);
    if(!force && item===shown && hero===version) return;
    const ticket=++revision;
    strip();
    function report(deltas) {
      if(ticket!==revision || card.hidden || !sheet.open || sheet.dataset.shaded==='true' ||
        hero!==sessionState.character || fighting()) return;
      strip(deltas);
      atelier.placeCard();
    }
    shown=item;
    version=hero;
    body.replaceChildren();
    get('set-picker').replaceChildren();
    get('compare-sets').hidden=true;
    action.hidden=!item || (!item.stat_bonuses && item.kind!=='gear') || item.kind==='gear' && !hero.inventory[item.id];
    action.onclick=null;
    action.disabled=false;
    delete body.dataset.rarity;
    if(item?.stat_bonuses) inspectCharm(body,action,hero,item,atelier);
    else if(item && visible) inspectItem(body,action,hero,item,commit,filter(),pin,atelier.placeCard,report);
    for(const el of group.children) el.classList.toggle('linked',fits(item,+el.firstElementChild.dataset.slot));
    for(const el of grids) {
      for(const tile of el.children) tile.setAttribute('aria-pressed',String(tile.dataset.item===pinned?.id));
    }
    atelier.placeCard();
  }
  function pin(item) {
    const previous=pinned;
    pinned=item;
    compare();
    if(item && previous!==item) {
      for(const el of grids) for(const tile of el.children) tile.setAttribute('aria-pressed',String(tile.dataset.item===item.id));
    }
    return true;
  }
  function leave() {
    clearTimeout(timer);
    timer=setTimeout(()=>compare(),160);
  }
  function bind(tile,item) {
    tile.dataset.item=item.id;
    tile.onclick=()=>pin(item);
    if(item.kind==='gear') tile.ondblclick=()=>commit(item,false,itemSlot(sessionState.character,item,filter()));
    tile.onpointerenter=tile.onfocus=()=>compare(item);
    tile.onpointerleave=leave;
    tile.onblur=e=>{if(!card.contains?.(e?.relatedTarget)) leave()};
  }
  card.onpointerenter=card.onfocusin=()=>clearTimeout(timer);
  card.onpointerleave=leave;
  get('clear-pin').onclick=()=>pin(null);
  return {pin,bind,compare,leave,selected:()=>pinned,resume:()=>compare(pinned,true,true)};
}

function renderBag(hero,bind) {
  const grid=get('gear-grid'), materials=get('satchel'), charms=get('inv-charms');
  grid.replaceChildren();
  materials.replaceChildren();
  for(const item of itemsById.values()) {
    const qty=hero.inventory[item.id];
    if(!(qty>0)) continue;
    const index=itemSlot(hero,item), worn=loadout(hero)[index]===item.id;
    const tile=node('button','',worn?'tile worn':'tile');
    rarity(tile,item);
    tile.title=item.name+' · '+ui(item.rarity);
    tile.append(itemIcon(item),node('span',item.name,'sr'));
    if(item.kind!=='gear') {
      tile.append(node('b','x'+qty,'qty'));
      materials.append(tile);
    } else {
      tile.dataset.slot=index;
      tile.dataset.piece=item.piece_index;
      const membership=setBadge(tile,item,hero,true);
      tile.setAttribute('aria-label',[item.name,label(hero,index),ui(item.rarity),membership,worn && ui('equipped')].filter(Boolean).join(' · '));
      if(worn) tile.append(node('b',ui('equipped'),'sr'));
      grid.append(tile);
    }
    bind(tile,item);
  }
  charms.replaceChildren();
  for(const recipe of displayCharms(hero)) {
    const owned=hero.unlocked_charms.includes(recipe.id), tile=node('button','',owned?'worn':'');
    tile.dataset.recipe=recipe.id;
    tile.append(charmIcon(recipe),node('span',charmName(recipe)),node('span',bonuses(recipe.stat_bonuses)),
      node('b',owned?words()[12]:recipe.kamas_cost+' '+tr('combat_kamas')+' · '+recipe.seal_cost+' ◆ '+regionLabel(recipe.region)));
    bind(tile,recipe);
    charms.append(tile);
  }
}
const grades=['common','uncommon','rare','mythic','legendary','epic','relic'];
const categories={gear:1,tonic:2,consumable:2,material:3,key:4,token:4,quest:4};
function equipmentSlots(commit,preview,atelier,stables=()=>{}) {
  const group=get('gear-slots'), filter=get('slot-filter'), search=get('bag-search'), dots=get('rarity-filter');
  const sheet=get('char-modal'), tabs=get('bag-tabs'), bag=get('bag-grid');
  let slot=null, category=0, grade='';
  const inspector=itemInspector(commit,preview,()=>slot,atelier), pin=inspector.pin;
  gridNavigation(bag);
  function filterBag(reset=true) {
    if(reset) pin(null);
    const query=(search.value || '').trim().toLocaleLowerCase();
    pressed(tabs,category);
    pressed(dots,grades.indexOf(grade));
    filter.hidden=slot===null;
    if(slot!==null) filter.textContent=label(sessionState.character,slot)+' · '+ui('clear')+' ×';
    for(const row of group.children) {
      const button=row.firstElementChild;
      button.setAttribute('aria-pressed',String(slot===+button.dataset.slot));
    }
    let count=0;
    for(const tile of bag.querySelectorAll('button')) {
      const item=itemsById.get(tile.dataset.item);
      tile.hidden=!!(category && category!==categories[item.kind] || grade && item.rarity!==grade ||
        slot!==null && !fits(item,slot) || query && ![item.name,item.desc,item.slot].join(' ').toLocaleLowerCase().includes(query));
      tile.tabIndex=!tile.hidden && count++===0?0:-1;
    }
    get('bag-empty').hidden=!!count;
    if(!count) set('bag-empty',ui('emptyBag'));
    if(reset) bag.scrollTop=0;
  }
  function reset() {
    category=0;
    slot=null;
    search.value=grade='';
    collections(false);
    filterBag();
  }
  function collections(open) {
    get('collections').hidden=!open;
    get('collection-toggle').setAttribute('aria-expanded',String(open));
    pin(null);
  }
  function choose(i,item) {
    // Slot 11 has its own drawer with locked stalls and the ride button.
    if(i===11) return stables();
    slot=slot===i?null:i;
    category=1;
    search.value=grade='';
    filterBag();
    if(item) pin(item);
    else bag.querySelector('button:not([hidden])')?.focus();
  }
  function render(hero) {
    renderSockets(hero,choose,commit,inspector.compare,itemIcon,inspector.leave);
    const tiers=get('panoply-tiers');
    tiers.replaceChildren();
    for(const set of equipmentSets) setBadge(tiers,null,hero,false,set);
    renderBag(hero,inspector.bind);
    filterBag(false);
    if(sheet.open) inspector.resume();
  }
  function focus(bag) { atelier.open(bag?'char-modal':'characteristics',true); }
  Array.from(tabs.children).forEach((button,i)=>button.onclick=()=>{category=i;slot=null;filterBag()});
  for(const name of grades) {
    const dot=tip(node('button',''),ui(name));
    dot.dataset.rarity=name;
    dot.append(node('i','','jewel'));
    dot.onclick=()=>{grade=grade===name?'':name;filterBag()};
    dots.append(dot);
  }
  filter.onclick=()=>{slot=null;filterBag()};
  search.oninput=()=>filterBag();
  get('clear-filters').onclick=reset;
  get('collection-toggle').onclick=()=>collections(get('collections').hidden);
  get('collection-close').onclick=()=>collections(false);
  get('customize-look').onclick=()=>get('hero').click();
  return {render,focus,reset,cancel:()=>pin(null),resume:inspector.resume};
}

export { bonuses, charmIcon, equipmentSlots, gearOf, heroSheet, itemIcon, pieceName, prices, slotKeys, socketName, socketNames };
