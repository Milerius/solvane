// [U] pages two and three: the points ladder with the whole road, and the wardrobe.
import { attr, bus, get, node, sessionState, text, visible } from '../state.js?v=32';
import { nameplate, ornament, trivet } from './ornaments.js?v=32';
import { settle } from './success_chest.js?v=32';

const slots=[['title','titles','titles'],['ornament','ornaments','ornaments'],['trivet_hat','trivet_hats','hats']];
const active={title:'active_title_id',ornament:'active_ornament_id',trivet_hat:'active_trivet_hat_id'};

export function prestigePages(store,openRegister) {
  const nav=get('success-pages'), ladder=get('success-ladder'), wardrobe=get('success-wardrobe');
  const pages=[get('success-register'),ladder,wardrobe], opened=new Set();
  let page=0, stale=false, note='', trial={}, owner;
  const {t}=store;
  function button(label,fn,disabled=false) {
    const el=node('button',label);
    el.onclick=fn;
    el.disabled=disabled || store.busy;
    return el;
  }
  function say(message) {
    note=message;
    const line=get(page===1?'ladder-note':'wardrobe-note');
    if(line) text(line,message);
  }
  const status=()=>{
    const line=node('div',note);
    line.id=page===1?'ladder-note':'wardrobe-note';
    line.className='prestige-note';
    line.setAttribute('role','status');
    return line;
  };
  async function claim(id) {
    stale=true;
    await settle(store,id,say);
    const next=ladder.querySelector('.claimable') ?? ladder;
    if(page===1) next.focus({preventScroll:true});
  }
  function state(row,reached) {
    if(row.claimed) return node('span',t('claimed'),'road-state');
    if(!reached) return node('span',t(row.live===false?'later':'locked'),'road-state');
    const pay=button(t('claim'),()=>claim(row.id));
    pay.className='claimable';
    pay.setAttribute('aria-label',t('claim_one',{name:store.name('success',row.id)}));
    return pay;
  }
  function rung(row) {
    const card=node('li','','rung');
    card.dataset.state=row.claimed?'claimed':row.reached?'ready':'locked';
    const detail=node('div','');
    detail.append(node('strong',t('points',{n:row.points})),...store.rewards(row.id).map(line=>node('small',line)));
    const [frame]=row.ornaments, [hat]=row.trivet_hats;
    if(frame) card.append(ornament(frame) ?? '');
    else if(hat) card.append(trivet(hat));
    card.append(detail,state(row,row.reached));
    return card;
  }
  // The whole road, including rows whose chapter has not shipped yet.
  function road(category,book) {
    const rows=book.successes.filter(s=>s.category===category), box=node('details','','road');
    const head=node('summary',store.pack?.categories?.[category] ?? category);
    head.append(node('small',rows.filter(s=>s.claimed).length+'/'+rows.length));
    box.open=opened.has(category);
    box.ontoggle=()=>{if(box.open) opened.add(category);else opened.delete(category)};
    box.append(head,...rows.map(s=>{
      const row=node('div','','road-row'), detail=node('div','');
      row.dataset.success=s.id;
      row.dataset.state=s.claimed?'claimed':s.complete?'ready':s.live?'locked':'later';
      detail.append(node('strong',store.name('success',s.id)),
        node('p',store.pack?.successes?.[s.id]?.description ?? ''),node('small',store.rewards(s.id).join(' · ')));
      row.append(detail,state(s,s.complete));
      return row;
    }));
    return box;
  }
  function paintLadder(book) {
    const {points,next,max,rungs}=book.ladder;
    const head=node('div','','ladder-head'), bar=node('div','','ladder-bar'), fill=node('i','');
    // Rungs are evenly spaced on the rail, so fill by rungs and not by points.
    const passed=rungs.filter(r=>r.reached).length, floor=rungs[passed-1]?.points ?? 0;
    const step=next?(points-floor)/(next-floor):0;
    fill.style.width=Math.min(100,100*(passed+step)/rungs.length)+'%';
    attr(bar,'role','progressbar');
    attr(bar,'aria-label',t('ladder'));
    attr(bar,'aria-valuemin',0);
    attr(bar,'aria-valuemax',max);
    attr(bar,'aria-valuenow',Math.min(points,max));
    bar.append(fill);
    head.append(node('strong',t('total',{n:points})),node('span',next?t('next_rung',{n:next-points}):t('top_rung')),
      button(t('claim_all'),()=>claim(),!book.unclaimed.length));
    const list=node('ol','','ladder');
    list.append(...rungs.map(rung));
    const top=ladder.scrollTop;
    ladder.replaceChildren(head,bar,status(),list,...book.categories.map(id=>road(id,book)),node('p',t('later_note'),'road-note'));
    ladder.scrollTop=top;
  }
  async function wear(slot,id) {
    const label=id?t('wardrobe_done',{name:store.name(slot,id)}):t('wardrobe_off');
    try {
      if(await store.equip(slot,id)) {
        bus.emit('AudioCue','ui_bell_confirm');
        say(label);
      }
    } catch(error) {
      bus.emit('AudioCue','ui_wood_deny');
      say(t(error.key ?? 'wardrobe_failed'));
    }
    get('wear-'+slot)?.focus({preventScroll:true});
  }
  const source=row=>/^Q\d/.test(row.source)?t('source_errand'):t('source',{name:store.name('success',row.source)});
  function fitting(book) {
    const box=node('div','','fitting-plate'), look=Object.fromEntries(slots.map(([slot])=>[slot,trial[slot]!==undefined?trial[slot]:book[active[slot]]]));
    box.append(node('small',t('preview')),nameplate({ornament:look.ornament,name:sessionState.character.name,
      title:look.title && store.name('title',look.title),hat:look.trivet_hat}));
    for(const [slot,shelf] of slots) {
      const id=look[slot], row=book[shelf].find(c=>c.id===id), worn=book[active[slot]];
      const line=node('div','','fitting-line'), on=id && id===worn;
      const change=button(t(on || !id?'take_off':'wear'),()=>wear(slot,on || !id?null:id),!worn && !id || !!id && !row?.unlocked);
      change.id='wear-'+slot;
      line.append(node('span',t(slot==='trivet_hat'?'hat':slot)+' · '+(id?store.name(slot,id):t('none_worn'))),change);
      box.append(line);
      if(id && !row?.unlocked) box.append(node('small',source(row)));
    }
    box.append(status());
    return box;
  }
  function cosmetic(slot,row,book) {
    const chosen=trial[slot]!==undefined?trial[slot]:book[active[slot]], worn=book[active[slot]]===row.id;
    const card=node('button','','cosmetic');
    card.dataset.cosmetic=row.id;
    card.dataset.state=worn?'worn':row.unlocked?'unlocked':'locked';
    card.setAttribute('aria-pressed',String(chosen===row.id));
    if(slot==='ornament') card.append(ornament(row.id) ?? '');
    if(slot==='trivet_hat') card.append(trivet(row.id));
    const copy=store.pack?.[slot==='ornament'?'ornaments':'trivet_hats']?.[row.id];
    card.append(node('strong',store.name(slot,row.id)),node('small',worn?t('worn'):row.unlocked?copy?.subtitle ?? copy?.card ?? '':source(row)));
    if(copy?.description || copy?.card) card.title=copy.description ?? copy.card;
    // A locked piece can still be tried on. Only the server lets it out the door.
    card.onclick=()=>{
      trial[slot]=chosen===row.id && !worn?book[active[slot]]:row.id;
      note='';
      paint();
      [...wardrobe.querySelectorAll('.cosmetic')].find(el=>el.dataset.cosmetic===row.id)?.focus({preventScroll:true});
    };
    return card;
  }
  function paintWardrobe(book) {
    const racks=node('div','','racks'), top=wardrobe.querySelector('.racks')?.scrollTop ?? 0;
    for(const [slot,shelf,label] of slots) {
      const rack=node('div','','rack');
      rack.dataset.slot=slot;
      rack.append(...book[shelf].map(row=>cosmetic(slot,row,book)));
      racks.append(node('h3',t(label)+' · '+book[shelf].filter(r=>r.unlocked).length+'/'+book[shelf].length),rack);
    }
    wardrobe.replaceChildren(fitting(book),racks);
    racks.scrollTop=top;
  }
  function paint() {
    attr(nav,'aria-label',t('successes'));
    nav.replaceChildren(...['successes','ladder','wardrobe'].map((key,i)=>{
      const tab=node('button',t(key));
      tab.setAttribute('aria-pressed',String(i===page));
      tab.onclick=()=>{
        void select(i);
        nav.children[i].focus();
      };
      return tab;
    }));
    pages.forEach((el,i)=>visible(el,i===page));
    if(!page) return;
    if(store.book) return page===1?paintLadder(store.book):paintWardrobe(store.book);
    const retry=node('button',t('refresh'));
    retry.onclick=()=>store.refresh();
    pages[page].replaceChildren(node('p',t(store.failed?'unavailable':'loading')),retry);
  }
  function select(index) {
    page=index;
    note='';
    trial={};
    paint();
    if(index) return;
    if(stale) {
      stale=false;
      return openRegister();
    }
  }
  bus.on('Prestige',()=>{
    if(!get('achievements-modal').open) return;
    // A worn piece is no longer a trial.
    for(const [slot] of slots) if(store.book && trial[slot]===store.book[active[slot]]) delete trial[slot];
    paint();
  });
  return {
    open(index) {
      if(owner!==sessionState.character.char_id) {
        owner=sessionState.character.char_id;
        page=0;
        opened.clear();
      }
      stale=false;
      select(index ?? page);
    }
  };
}
