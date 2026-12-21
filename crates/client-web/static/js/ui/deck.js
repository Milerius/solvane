import { api } from '../api.js?v=30';
import { bus, fighting, get, node, sessionState, set, tr } from '../state.js?v=30';
import { catalog, heroLook } from './catalog.js?v=30';
import { spellArt } from './widgets.js?v=30';

let pending, book;
const spells=new Map();
export function loadBook() {
  return pending ??= api('spells').then(data=>{
    for(const spell of data.spells) spells.set(spell.id,spell);
    book=data;
    return data;
  }).catch(error=>{pending=null;throw error});
}
export const spellById=id=>spells.get(id);
const way=s=>s.branch===4?'Utility':s.element;
const key=i=>(i+1)%10;
const join=parts=>parts.filter(Boolean).join(' · ');
const cost=s=>join([s.ap+' AP',s.mp && s.mp+' MP',s.lp && s.lp+' LP']);
const reach=s=>s.max_range?'Range '+s.min_range+'-'+s.max_range:'Self';
const centers={E:'Enemy',A:'Ally',S:'Self',V:'Vacant',G:'Ground'};
export function detail(s) {
  const effects=s.effects ?? [s.summary];
  const combo=effects.flatMap(op=>op.match(/ConsumeState\((\w+)\)/)?.[1] ?? []);
  const damaging=effects.some(op=>op.startsWith('Damage'));
  return {
    summary:join([cost(s),reach(s),s.area,s.aim,centers[s.center],s.los?'Line of sight':'Ignores sight']),
    power:effects.join(' · '),
    special:join(['Cooldown '+s.cooldown,s.casts_per_turn+'/turn',combo.length &&
      (damaging?'+25% per consumed state':'Cleanse')+' · '+combo.join(' + ')])
  };
}
export function paintSpell(card,slot,s,{disabled=false,selected=false,cooldown=0,note='',power=''}={}) {
  if(!card.children.length) {
    card.innerHTML='<span class="medallion" aria-hidden="true"></span><strong></strong><span class="cost"><b></b><b class="move"></b><b class="ley"></b></span><kbd></kbd><em hidden></em>';
  }
  const [art,title,pips,hotkey,badge]=card.children;
  hotkey.textContent=key(slot);
  const info=s?.effects?detail(s):{summary:s?cost(s)+' · '+reach(s):'',power:'',special:''};
  info.power=join([info.power,power]);
  info.special=join([info.special,note]);
  title.textContent=s?.name ?? 'Empty slot';
  badge.hidden=!cooldown;
  badge.textContent=cooldown;
  pips.hidden=art.hidden=!s;
  if(s) {
    spellArt(art,s.id);
    [s.ap,s.mp,s.lp].forEach((value,i)=>{
      pips.children[i].textContent=value;
      pips.children[i].hidden=!value;
    });
  }
  Object.assign(card.dataset,info,{element:s?.branch ?? '',spell:s?.id ?? 255});
  card.setAttribute('aria-disabled',String(disabled));
  card.setAttribute('aria-pressed',String(selected));
  card.setAttribute('aria-label',join([String(key(slot)),title.textContent,s && way(s),...Object.values(info)]));
}

export function orderTabs(data,id) {
  const rows=data.spells.filter(s=>s.order===id);
  const ways=[...new Set(rows.map(s=>s.branch))].filter(b=>b!==4);
  return [...ways,4].map(branch=>{
    const spells=rows.filter(s=>s.branch===branch);
    return {branch,spells,title:branch===4?'Utility & Passives':spells[0].element,
      passives:branch===4?data.passives.filter(p=>p.order===id):[]};
  });
}
export function replaceSlot(deck,id,to) {
  const slots=deck.slots.slice(), from=slots.indexOf(id);
  if(from>=0) slots[from]=slots[to];
  slots[to]=id;
  return {...deck,slots};
}
function entry(s,level,pressed,equipped,choose) {
  const locked=s.unlock_level>level, active=s.area!==undefined;
  const row=node('button','','way-entry');
  row.dataset.element=s.branch ?? 4;
  row.dataset.spell=s.id;
  row.setAttribute('aria-pressed',String(pressed));
  row.disabled=locked;
  const art=node('span',active?'':'✦',active?'medallion':'passive-mark');
  if(active) spellArt(art,s.id);
  const body=node('span','','way-body');
  body.append(node('strong',s.name),node('small',join([
    (locked?'Locked · ':'')+'Lv '+s.unlock_level,active?way(s):'Passive',equipped])));
  if(active) {
    const {summary,power,special}=detail(s);
    body.append(node('b',summary),node('span',power),node('small',special));
  } else body.append(node('span',s.summary));
  row.append(art,body);
  row.onclick=choose;
  return row;
}

export function deckBuilder(requests) {
  const tabs=get('way-tabs'), list=get('spell-cards'), bar=get('deck-slots'), modal=get('spells-modal');
  const message=text=>set('deck-note',text);
  let page=0, pick, owner, busy=false;
  async function save(next) {
    if(busy || fighting()) return;
    if(document.body.classList.contains('walking')) return message('Finish the dungeon before changing your deck.');
    const visit=requests.visit();
    busy=true;
    bar.inert=list.inert=true;
    message('Saving…');
    try {
      const updated=await requests.post('deck',next);
      if(!updated) return;
      pick=undefined;
      paint();
      message('Deck saved');
      bus.emit('AudioCue','ui_bell_confirm');
    } catch(error) {
      if(visit!==requests.visit()) return;
      message(error.status===400?'Keep a starter attack for bell strikes.':
        error.status===409?'Finish your encounter before changing spells.':'Save failed. Try again.');
      bus.emit('AudioCue','ui_wood_deny');
    } finally {
      busy=false;
      bar.inert=list.inert=false;
    }
  }
  function choose(id) {
    pick=pick===id?undefined:id;
    paint();
  }
  function paint() {
    const hero=sessionState.character;
    if(!hero?.deck || !book) return;
    const id=heroLook(hero)[0], order=catalog.get(id), deck=hero.deck;
    if(owner!==hero.char_id+'-'+id) {
      owner=hero.char_id+'-'+id;
      page=0;
      pick=undefined;
    }
    const ways=orderTabs(book,id);
    set('book-order',order.name());
    set('book-role',tr(order.role));
    set('book-lore',tr(order.lore));
    tabs.replaceChildren(...ways.map(({branch,title},i)=>{
      const tab=node('button',i===3?title:'Way '+(i+1)+' · '+title);
      tab.dataset.element=branch;
      tab.setAttribute('aria-pressed',String(page===i));
      tab.onclick=()=>{page=i;paint()};
      return tab;
    }));
    const group=ways[page];
    list.replaceChildren(...group.spells.map(s=>{
      const slot=deck.slots.indexOf(s.id);
      return entry(s,hero.level,pick===s.id,slot>=0?'Slot '+key(slot):'',()=>choose(s.id));
    }));
    if(group.passives.length) {
      list.append(node('small','Both earned passives apply. Select a preferred badge or click it again for Auto.','passive-help'));
      for(const p of group.passives) {
        const chosen=deck.passive_id===p.id;
        list.append(entry(p,hero.level,chosen,chosen?'Preferred':'',()=>save({...deck,passive_id:chosen?0:p.id})));
      }
    }
    bar.replaceChildren(...deck.slots.map((spell,i)=>{
      const slot=node('button','','spell'), s=spells.get(spell);
      paintSpell(slot,i,s,{selected:pick===spell});
      slot.title=slot.getAttribute('aria-label');
      slot.onclick=()=>{
        if(pick===undefined || pick===spell) return choose(s?.id);
        return save(replaceSlot(deck,pick,i));
      };
      if(!fighting()) paintSpell(get('spells').children[i],i,s);
      return slot;
    }));
    message(pick===undefined?'Select a spell, then a slot. Occupied spells swap places.':
      spells.get(pick).name+' · Choose a destination or click again to cancel.');
  }
  async function render() {
    if(!sessionState.character?.deck) return;
    if(!book) {
      message('Loading spells…');
      try { await loadBook(); }
      catch {message('Spells unavailable. Reopen to retry.');return}
      bus.emit('SpellsLoaded');
    }
    paint();
  }
  modal.addEventListener('close',()=>{pick=undefined});
  return render;
}
