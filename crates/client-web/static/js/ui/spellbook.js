import { attr, fighting, get, node, prop, sessionState, set, text, toggle } from '../state.js?v=32';
import { heroLook } from './catalog.js?v=32';
import { deckValid, identity, orderIds, presetDeck, profiles } from './order_profile.js?v=32';
import { spellArt } from './spell_art.js?v=32';
import { costs, element, range, spellRole } from './spell_rules.js?v=32';
import { inspector } from './spell_inspector.js?v=32';
import { engraving } from './gilded.js?v=32';

const presets=['deck-balanced','deck-burst','deck-guardian'];
const key=i=>(i+1)%10;
const note=message=>set('deck-note',message);
function option(label,value) {
  const part=node('option',label);
  part.value=String(value);
  return part;
}
export function spellbook({atelier,orderTabs,paintSpell,replaceSlot,commit}) {
  const book=get('spells-modal'), bar=get('deck-slots'), cards=get('spell-cards');
  const orders=get('book-compare'),levels=get('book-level'),undo=get('deck-undo');
  const inspect=inspector(follow);
  const drafts=new Map(),history=new Map();
  let data,hero,session,order,kit,ways,preview,chosen,armed,carry,filter,master,trial;
  const byId=new Map();
  const spell=id=>byId.get(id);
  const level=()=>preview || hero.level;
  const live=()=>order===heroLook(hero)[0] && !preview;
  const draftKey=()=>live()?'live':order+'.'+level();
  function saved() {
    if(live()) return hero.deck;
    if(!drafts.has(draftKey())) drafts.set(draftKey(),presetDeck(kit,level(),0));
    return drafts.get(draftKey());
  }
  const showing=()=>trial?.deck ?? saved();
  const locked=s=>!s || s.unlock_level>level();
  const busy=()=>!hero || !kit?.length || cards.inert || fighting() || sessionState.character?.char_id!==hero.char_id;
  async function commitDeck(next,undoing=false) {
    if(busy()) return;
    if(!deckValid(kit,level(),next)) return note('Keep at least one starter attack for bell strikes.');
    const before=saved(),stamp=session,key=draftKey();
    if(live()) {
      if(!await commit(next) || stamp!==session) return;
    } else drafts.set(key,next);
    if(undoing) history.delete(key);
    else history.set(key,before);
    armed=trial=undefined;
    paint();
    note(live()?'Deck saved':'Local preview · Your active deck is unchanged.');
  }
  function preset(index) {
    if(busy()) return;
    if(trial?.index===index) return commitDeck(trial.deck);
    trial={index,deck:presetDeck(kit,level(),index,saved().passive_id)};
    armed=undefined;
    paint();
    note('Preset preview · Apply to confirm or cancel to keep your slots.');
  }
  function assign(id,index) {
    if(busy() || locked(spell(id)) || !Number.isInteger(index) || index<0 || index>9) return;
    if(trial) return note('Apply or cancel the preset before moving spells.');
    return commitDeck(replaceSlot(saved(),id,index));
  }
  function source(b) {
    b.ondragstart=e=>{
      const s=spell(+b.dataset.spell);
      if(!s || !b.draggable || busy()) return e.preventDefault();
      carry=s.id;
      e.dataTransfer.effectAllowed='move';
      e.dataTransfer.setData('text/plain',s.name);
    };
    b.ondragend=()=>{carry=undefined;};
  }
  function slot(index) {
    const b=node('button','','spell');
    source(b);
    b.onclick=()=>{
      const id=+b.dataset.spell,s=spell(id);
      if(armed===undefined || armed===id) return s && choose(s);
      return assign(armed,index);
    };
    b.ondragover=e=>{
      if(carry===undefined) return;
      e.preventDefault();
      toggle(b,'accepting',true);
    };
    b.ondragleave=()=>toggle(b,'accepting',false);
    b.ondrop=e=>{
      e.preventDefault();
      b.ondragleave();
      const id=carry;
      carry=undefined;
      return assign(id,index);
    };
    bar.append(b);
    return b;
  }
  function entry(s) {
    const b=node('button','','way-entry'),art=node('span','','medallion');
    const position=showing().slots.indexOf(s.id);
    art.setAttribute('aria-hidden','true');
    spellArt(art,s.id);
    b.dataset.spell=s.id;
    b.dataset.element=s.branch;
    b.dataset.locked=String(locked(s));
    b.setAttribute('aria-pressed',String(s.id===chosen));
    b.setAttribute('aria-label',[s.name,element(s),costs(s),range(s),locked(s)?'Locked until level '+s.unlock_level:
      position>=0?'Slot '+key(position):'Learned'].join(' · '));
    b.title=b.getAttribute('aria-label');
    const status=node('span',locked(s)?'Lv '+s.unlock_level:position>=0?key(position):'','slot-mark');
    if(locked(s)) status.prepend(engraving('lock'));
    b.append(art,node('strong',s.name),node('small',costs(s)),status);
    b.onclick=()=>choose(s);
    b.draggable=!locked(s) && !trial;
    source(b);
    return b;
  }
  function passive(p,i) {
    const chosen=showing().passive_id===p.id;
    const b=node('button','','passive-badge'),partner=spell(profiles[order].partners[i]);
    b.setAttribute('aria-pressed',String(chosen));
    b.dataset.spell=p.id;
    b.dataset.locked=String(locked(p));
    b.title=p.summary+' · '+(locked(p)?'Locked · ':'')+'Try '+partner.name;
    b.append(engraving(locked(p)?'lock':'sun'),node('strong',p.name),
      node('small','Lv '+p.unlock_level+' · '+(chosen?'Preferred':'Try '+partner.name)));
    const explain=()=>note(p.summary);
    b.onpointerenter=b.onfocus=explain;
    b.onclick=()=>{
      if(busy() || trial) return;
      follow(partner.id);
      if(locked(p)) return note('Lv '+p.unlock_level+' · '+p.summary);
      return commitDeck({...saved(),passive_id:chosen?0:p.id});
    };
    return b;
  }
  function choose(s) {
    if(!s || busy()) return;
    chosen=s.id;
    armed=locked(s) || trial || s.id===armed?undefined:s.id;
    refresh();
    if(locked(s)) note(s.name+' · Inspect now, assign at level '+s.unlock_level+'.');
    else if(armed!==undefined) note(s.name+' · Choose a slot or press 1 through 0.');
    else if(trial) note('Preset preview · Apply or cancel.');
    else note(spellRole(s)+' · '+s.name);
  }
  function follow(id) {
    if(!spell(id)) return;
    filter=armed=undefined;
    chosen=id;
    paint();
    atelier.open('spell-anatomy',true);
  }
  function refresh() {
    const s=spell(chosen);
    for(const card of cards.children) if(card.classList.contains('way-entry')) {
      attr(card,'aria-pressed',+card.dataset.spell===chosen);
    }
    showing().slots.forEach((id,index)=>{
      const b=bar.children[index] ?? slot(index);
      const item=spell(id);
      paintSpell(b,index,item,{selected:armed===id});
      prop(b,'title',b.getAttribute('aria-label'));
      prop(b,'draggable',!locked(item) && !trial);
    });
    toggle(bar,'draft',trial);
    prop(undo,'disabled',!trial && !history.has(draftKey()));
    text(undo,trial?'Cancel':'Undo');
    for(const [index,id] of presets.entries()) {
      const current=trial?.index===index,button=get(id);
      text(button,current?'Apply':button.dataset.labelText);
      attr(button,'aria-pressed',current);
    }
    inspect.show(s,hero,kit,level());
  }
  function paint() {
    const selections=ways.filter(w=>filter==null || w.branch===filter);
    toggle(cards,'filtered',filter!=null);
    const entries=[];
    for(let i=0;i<3;i++) {
      for(const lane of selections) if(lane.spells[i]) entries.push(entry(lane.spells[i]));
    }
    const label=node('div','Order passives · Both active when earned','book-rule overline');
    cards.replaceChildren(...entries,label,...ways[3].passives.map(passive));
    get('way-tabs').replaceChildren(...ways.map(({branch,title})=>{
      const button=node('button',branch===4?'Utility':title);
      button.dataset.element=branch;
      button.setAttribute('aria-pressed',String(filter===branch));
      button.onclick=()=>{
        filter=filter===branch?undefined:branch;
        paint();
      };
      return button;
    }));
    set('learned-count',kit.filter(s=>!locked(s)).length+'/12 · '+(live()?'Live deck':'Local preview'));
    refresh();
    note(live()?'Choose a spell and a slot, or drag to assign.':'Preview only · Switch to your Order and live level to save.');
  }
  function prepare() {
    kit=data.spells.filter(s=>s.order===order).sort((a,b)=>a.id-b.id);
    byId.clear();
    for(const s of kit) byId.set(s.id,s);
    ways=orderTabs(data,order);
    if(kit.length!==12 || ways.length!==4) return note('Incomplete Order. Reopen after refreshing the catalog.');
    prop(orders,'value',String(order));
    prop(levels,'value',String(preview || 0));
    if(!spell(chosen)) {
      const focus=spell(profiles[order].focus);
      chosen=focus && !locked(focus)?focus.id:kit[0].id;
    }
    const key=order+'-'+session;
    if(master!==key) {
      identity(order,kit,follow);
      master=key;
    }
    paint();
  }
  function render(catalog,current,visit) {
    data=catalog;
    const reset=visit!==session || hero?.char_id!==current.char_id || heroLook(hero)[0]!==heroLook(current)[0];
    hero=current;
    if(reset) {
      session=visit;
      order=heroLook(hero)[0];
      filter=carry=chosen=armed=trial=preview=master=undefined;
      history.clear();
      drafts.clear();
    }
    if(!book.open && !get('spell-anatomy').open && !get('book-mastery').open) {
      order=heroLook(hero)[0];
      preview=armed=carry=trial=undefined;
    }
    if(reset || !orders.firstElementChild) {
      const currentOrder=heroLook(hero)[0];
      orders.replaceChildren(...orderIds.map(id=>option(profiles[id].name+(id===currentOrder?' · You':''),id)));
    }
    if(!levels.firstElementChild) {
      levels.replaceChildren(option('',0),...Array.from({length:18},(_,i)=>option('Preview Lv '+(i+1),i+1)));
    }
    text(levels.firstElementChild,'Live Lv '+hero.level);
    prepare();
  }
  function keyboard(e) {
    if(!hero || !book.open && !get('spell-anatomy').open) return false;
    const escape=e.code==='Escape' || e.key==='Escape';
    const digit=/^(?:Digit|Numpad)(\d)$/.exec(e.code);
    if(escape) {
      if(!inspect.dismiss()) {
        if(!trial && armed===undefined) return false;
        trial=armed=undefined;
        paint();
      }
    } else if(digit && armed!==undefined && book.open && !book.classList.contains('shade') &&
      !e.altKey && !e.metaKey && !e.ctrlKey) {
      if(!e.repeat) void assign(armed,(Number(digit[1])+9)%10);
    } else return false;
    e.stopImmediatePropagation();
    e.preventDefault();
    return true;
  }
  for(const [i,id] of presets.entries()) {
    const button=get(id);
    button.dataset.labelText=['Balanced','Elemental Burst','Guardian / Control'][i];
    button.onclick=()=>preset(i);
  }
  undo.onclick=()=>{
    if(busy()) return;
    if(trial) {trial=undefined;paint();}
    else if(history.has(draftKey())) return commitDeck(history.get(draftKey()),true);
  };
  get('show-kit').onclick=()=>{if(!busy()) {filter=undefined;paint();}};
  for(const name of ['return-mastery','return-anatomy']) get(name).onclick=()=>atelier.open('spells-modal',true);
  get('open-profile').onclick=()=>atelier.open('book-mastery',true);
  get('open-anatomy').onclick=()=>atelier.open('spell-anatomy',true);
  orders.onchange=()=>{
    if(busy()) return;
    order=+orders.value;
    armed=filter=trial=carry=undefined;
    prepare();
  };
  levels.onchange=()=>{
    if(busy()) return;
    preview=+levels.value;
    armed=trial=carry=undefined;
    prepare();
  };
  book.addEventListener('close',()=>{armed=trial=carry=undefined;inspect.dismiss();});
  return {render,keyboard,frame:inspect.frame};
}
