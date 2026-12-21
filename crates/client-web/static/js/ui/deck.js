import { loadSpellArt } from './spell_art.js?v=32';
import { publicData } from '../api.js?v=32';
import { attr, bus, fighting, get, prop, text, toggle, visible, inWorld, sessionState, set } from '../state.js?v=32';
import { spellbook } from './spellbook.js?v=32';
import { spellArt } from './widgets.js?v=32';

let pending, book;
const spells=new Map();
export function loadBook() {
  return pending ??= publicData('spells').then(data=>{
    for(const spell of data.spells) spells.set(spell.id,spell);
    book=data;
    void loadSpellArt(data.spells);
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
const details=new WeakMap();
export function detail(s) {
  const cached=details.get(s);
  if(cached) return cached;
  const effects=s.effects ?? [s.summary];
  const combo=effects.flatMap(op=>op.match(/ConsumeState\((\w+)\)/)?.[1] ?? []);
  const damaging=effects.some(op=>op.startsWith('Damage'));
  const info={
    summary:join([cost(s),reach(s),s.area,s.aim,centers[s.center],s.los?'Line of sight':'Ignores sight']),
    power:effects.join(' · '),
    special:join(['Cooldown '+s.cooldown,s.casts_per_turn+'/turn',combo.length &&
      (damaging?'+25% per consumed state':'Cleanse')+' · '+combo.join(' + ')])
  };
  details.set(s,info);
  return info;
}
export function paintSpell(card,slot,s,{disabled=false,selected=false,cooldown=0,note='',power='',casts,shortage=[]}={}) {
  if(!card.children.length) {
    card.innerHTML='<span class="medallion" aria-hidden="true"></span><strong></strong><span class="cost"><b></b><b class="move"></b><b class="ley"></b></span><kbd></kbd><em hidden></em>';
  }
  const [art,title,pips,hotkey,badge]=card.children;
  text(hotkey,key(slot));
  const info=s?.effects?{...detail(s)}:{summary:s?cost(s)+' · '+reach(s):'',power:'',special:''};
  info.power=join([info.power,power]);
  info.special=join([info.special,note]);
  text(title,s?.name ?? 'Empty slot');
  visible(badge,cooldown);
  text(badge,cooldown);
  visible(pips,s);
  visible(art,s);
  toggle(card,'cooling',cooldown);
  let count=art.firstElementChild;
  if(casts!=null && s?.casts_per_turn) {
    if(!count) {
      count=document.createElement('span');
      count.className='casts-left';
      count.setAttribute('aria-hidden','true');
      art.append(count);
    }
    const left=Math.max(0,s.casts_per_turn-casts);
    text(count,'●'.repeat(left)+'○'.repeat(s.casts_per_turn-left));
    visible(count,true);
    info.special=join([info.special,left+' casts left']);
  } else if(count) visible(count,false);
  if(s) {
    spellArt(art,s.id);
    [s.ap,s.mp,s.lp].forEach((value,i)=>{
      const kind=['AP','MP','LP'][i];
      const pip=pips.children[i];
      toggle(pip,'short',shortage.some(part=>part.endsWith(kind)));
      prop(pip,'title',kind);
      text(pip,value);
      visible(pip,value);
    });
  }
  for(const key in info) prop(card.dataset,key,info[key]);
  prop(card.dataset,'element',s?.branch ?? '');
  prop(card.dataset,'spell',s?.id ?? 255);
  attr(card,'aria-disabled',disabled);
  attr(card,'aria-pressed',selected);
  attr(card,'aria-label',join([String(key(slot)),title.textContent,s && way(s),...Object.values(info)]));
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
export function deckBuilder(requests,atelier,game) {
  const panel=get('spells-modal');
  const message=text=>set('deck-note',text);
  let busy;
  const studio=spellbook({atelier,paintSpell,orderTabs,replaceSlot,commit});
  function lock(value) {
    for(const id of ['kit-head','show-kit','way-tabs','book-build','deck-slots','spell-cards','aim-well','power-well']) {
      get(id).inert=value;
    }
    panel.setAttribute('aria-busy',String(value));
  }
  async function commit(next) {
    if(busy || fighting() || !inWorld()) return false;
    if(document.body.classList.contains('walking')) return message('Finish the dungeon before changing your deck.');
    if(!game.online()) return message('Reconnect before saving a deck.');
    const visit=requests.visit(),stamp={visit};
    busy=stamp;
    lock(true);
    message('Saving…');
    try {
      const updated=await requests.post('deck',next);
      if(!updated || busy!==stamp || visit!==requests.visit()) return false;
      if(updated.deck?.passive_id!==next.passive_id || !next.slots.every((id,i)=>updated.deck.slots[i]===id)) {
        message('Your deck changed. Review the saved slots.');
        return false;
      }
      bus.emit('AudioCue','ui_bell_confirm');
      return true;
    } catch(error) {
      if(visit!==requests.visit() || !inWorld()) return false;
      message(error.status===400?'Keep a starter attack for bell strikes.':
        error.status===409?'Finish your encounter before changing spells.':'Save failed. Try again.');
      bus.emit('AudioCue','ui_wood_deny');
      return false;
    } finally {
      if(busy===stamp) {
        busy=null;
        lock(false);
      }
    }
  }
  async function render() {
    const visit=requests.visit();
    if(busy && busy.visit!==visit) {busy=null;lock(false);}
    if(!sessionState.character?.deck) return;
    if(!book) {
      lock(true);
      message('Loading spells…');
      try { await loadBook(); }
      catch {
        if(visit===requests.visit()) {
          panel.setAttribute('aria-busy','false');
          message('Spells unavailable. Reopen to retry.');
        }
        return;
      }
      if(visit!==requests.visit() || !inWorld()) return;
      bus.emit('SpellsLoaded');
    }
    if(!busy && get('spell-cards').inert) lock(false);
    const hero=sessionState.character;
    if(!hero?.deck || fighting()) return;
    hero.deck.slots.forEach((id,i)=>paintSpell(get('spells').children[i],i,spells.get(id)));
    studio.render(book,hero,visit);
  }
  return Object.assign(render,{frame:studio.frame,keyboard:studio.keyboard});
}
