import { loadGuide, timedRequest } from '../api.js?v=32';
import { attr, bus, get, inWorld, node, prop, sessionState, set, text, visible as show } from '../state.js?v=32';
import { syncWallet } from './character.js?v=32';
import { categories, pool, ready, states, successCard } from './success_cards.js?v=32';
import { engraving, withMark } from './gilded.js?v=32';

const sum = (rows,key)=>rows.reduce((total,row)=>total+row[key],0);
const amount = n=>Number.isSafeInteger(n) && n>=0;
const title = text=>text===null || typeof text==='string' && text.length>0;
const invalid = ()=>new Error('Unconfirmed success ledger');

// A road title is worn in the wardrobe and has no row in this register.
export function readLedger(data,id,road=[]) {
  const rows=data?.achievements;
  if (data?.character_id!==id || !Array.isArray(rows) || !Array.isArray(data.titles)
    || !amount(data.points) || !title(data.active_title) || new Set(rows.map(a=>a.id)).size!==rows.length
    || rows.some(a=> typeof a.id!=='string' || !a.id || typeof a.name!=='string' || typeof a.description!=='string'
      || !Object.hasOwn(categories,a.category) || a.category==='all' || !title(a.title)
      || a.reward_items!==undefined && (!Array.isArray(a.reward_items)
        || !a.reward_items.every(id=>typeof id==='string' && id.length>0))
      || ![a.points,a.xp,a.sunmarks].every(amount) || typeof a.claimed!=='boolean'
      || !(a.unlocked_at===null && !a.claimed || amount(a.unlocked_at)))) throw invalid();
  const paid=rows.filter(a=>a.claimed);
  if (sum(paid,'points')!==data.points || data.titles.some(t=>!t || !paid.some(a=>a.title===t))
    || paid.some(a=>a.title && !data.titles.includes(a.title))
    || data.active_title!==null && !data.titles.includes(data.active_title)
      && (rows.some(a=>a.title===data.active_title) || !road.includes(data.active_title))) throw invalid();
  return data;
}

function readReceipt(receipt,id,key) {
  const sheet=receipt?.character;
  if (receipt?.character_id!==id || receipt.achievement_id!==key || receipt.claimed!==true
    || typeof receipt.newly_claimed!=='boolean' || sheet?.char_id!==id
    || ![sheet.level,sheet.xp,sheet.kamas].every(amount) || !sheet.milestones || !sheet.stats
    || !Array.isArray(sheet.appearance_bytes) || !Array.isArray(sheet.equipment_bytes)) throw invalid();
  return sheet;
}

function score(data,book) {
  // The ladder counts the whole road. Show that total once it is known.
  const ring=get('achievement-ring'), points=book?.points ?? data.points;
  const total=book?sum(book.successes,'points'):sum(data.achievements,'points');
  const percent=total ? Math.round(1000*points/total)/10 : 0;
  attr(ring,'aria-valuenow',points);
  attr(ring,'aria-valuemax',total || 1);
  attr(get('success-arc'),'stroke-dasharray',percent+' 100');
  set('score-current',points);
  set('score-cap',total?'/ '+total+' pts':'Unavailable');
  set('score-percent',percent+'%');
  set('success-points',points+' Success Points');
}

function titleOptions(data) {
  const select=get('title-choice');
  const option=(name,value)=>{
    const row=node('option',name);
    row.value=value;
    select.append(row);
  };
  select.replaceChildren();
  option('No title','');
  for(const name of data.titles) option(name,name);
  if(data.active_title!==null && !data.titles.includes(data.active_title)) option(data.active_title,data.active_title);
  for(const row of data.achievements) {
    if(row.title && !data.titles.includes(row.title)) option('Locked · '+row.title+' ('+row.name+')','show:'+row.id);
  }
  select.value=data.active_title ?? '';
  set('title-list','Titles · '+(data.titles.join(' · ') || 'None unlocked'));
}

export function achievements(game,requests,inspect,store) {
  const dialog=get('achievements-modal'), list=get('success-results'), tabs=get('success-tabs');
  const toast=get('success-toast'), select=get('title-choice'), all=get('claim-all'), filters=get('success-states');
  const disclosed=new Set(), positions=new Map(), claims=[];
  let category='all', state='all', view, guide, pending, timer, owner;
  const live=v=>v && view===v && dialog.open && inWorld() && requests.visit()===v.visit
    && v.id===sessionState.character?.char_id;
  const road=()=>store?.book?.titles.map(row=>row.name) ?? [sessionState.character.active_title].filter(Boolean);
  bus.on('Prestige',()=>{
    const v=view, book=store?.book;
    if(!book || !live(v) || v.busy || !v.data) return;
    const worn=book.titles.find(row=>row.id===book.active_title_id)?.name ?? null;
    if(worn!==v.data.active_title) {
      v.data.active_title=worn;
      titleOptions(v.data);
    }
    score(v.data,book);
  });
  const key=()=>category+'/'+state;
  const remember=()=>positions.set(key(),list.scrollTop || 0);
  dialog.addEventListener('close',()=>{ if(!dialog.open) {remember(); view=undefined;} });
  function announce(message) {
    clearTimeout(timer);
    text(toast,message);
    show(toast,true);
    timer=setTimeout(()=>show(toast,false),5500);
  }
  function filter(cat,stage='all') {
    if(cat===category && stage===state && view?.data && view.painted===view.data) {
      prop(select,'value',view.data.active_title ?? '');
      return;
    }
    remember();
    category=cat;
    state=stage;
    paint();
  }
  function buildTree(rows) {
    // The accessible tree and its counts belong to the ledger. Only the
    // selected group and its cards change when the player filters it.
    const groups=new Map(), buttons=[];
    const choices=Object.entries(states).map(([id,label])=>{
      const button=node('button','');
      button.onclick=()=>filter(category,id);
      return {id,label,button};
    });
    filters.replaceChildren(...choices.map(c=>c.button));
    for(const [id,[label,icon]] of Object.entries(categories)) {
      const group=pool(rows,id), items=new Map();
      const sets={all:group};
      for(const {id:stage} of choices) if(stage!=='all') sets[stage]=pool(group,'all',stage);
      const count=sets.unlocked.length;
      const branch=node('div','','success-branch'), line=node('div','','success-branch-row');
      const pick=withMark(node('button',label,'category-choice'),icon);
      pick.dataset.category=id;
      groups.set(id,{sets,pick,items});
      pick.onclick=()=>filter(id);
      if(count) {
        const dot=node('i','','claim-dot');
        dot.title=count+' claimable';
        dot.setAttribute('role','img');
        dot.setAttribute('aria-label',dot.title);
        pick.append(dot);
      }
      const twist=withMark(node('button','','disclosure'),'right'), sub=node('div','','success-subtree');
      twist.setAttribute('aria-label','Expand '+label);
      const expand=on=>{
        if(on) disclosed.add(id); else disclosed.delete(id);
        sub.hidden=!on;
        twist.setAttribute('aria-expanded',String(on));
      };
      twist.onclick=()=>expand(sub.hidden);
      expand(disclosed.has(id));
      for(const {id:stage,label} of choices) {
        if(stage==='all') continue;
        const item=node('button',label+' · '+sets[stage].length);
        item.onclick=()=>filter(id,stage);
        items.set(stage,item);
        sub.append(item);
      }
      line.append(twist,pick,node('small',sets.claimed.length+'/'+group.length));
      branch.append(line,sub);
      buttons.push(branch);
    }
    tabs.replaceChildren(...buttons);
    return ()=>{
      for(const [id,{pick,items}] of groups) {
        attr(pick,'aria-pressed',id===category);
        for(const [stage,item] of items) attr(item,'aria-pressed',id===category && stage===state);
      }
      const {sets}=groups.get(category);
      for(const {id,label,button} of choices) {
        text(button,label+' '+sets[id].length);
        attr(button,'aria-pressed',id===state);
      }
      return sets[state];
    };
  }
  function paint(fresh=new Set()) {
    const v=view;
    if(!live(v) || !v.data) return;
    const rows=v.data.achievements, available=v.available;
    if(v.painted!==v.data) {
      score(v.data,store?.book);
      titleOptions(v.data);
      v.selectRows=buildTree(rows);
      v.painted=v.data;
    } else prop(select,'value',v.data.active_title ?? '');
    const visible=v.selectRows();
    claims.length=0;
    list.replaceChildren(...visible.map(a=>successCard(a,sessionState.character,guide,
      chosen=>claim(v,chosen),inspect,fresh,claims)));
    if(!visible.length) list.append(node('p','No successes in this view. Try All or choose another category.','empty-ledger'));
    list.scrollTop=positions.get(key()) ?? 0;
    text(all,'Claim All ('+available.length+')');
    all.onclick=()=>claim(v,available);
    syncControls(v);
  }
  function syncControls(v) {
    const blocked=v.busy || !v.data;
    attr(dialog,'aria-busy',v.busy);
    prop(all,'disabled',blocked || !v.available.length);
    prop(select,'disabled',blocked);
    for(const button of claims) prop(button,'disabled',blocked);
  }
  function unavailable(v) {
    claims.length=0;
    v.data=null;
    const retry=node('button','Refresh Successes');
    retry.onclick=open;
    list.replaceChildren(node('p','Progress unavailable. Refresh before claiming.'),retry);
    tabs.replaceChildren();
    filters.replaceChildren();
    score({points:0,achievements:[]});
    set('success-points','');
    set('title-list','');
    select.replaceChildren();
    text(all,'Claim All');
    syncControls(v);
  }
  async function reconcile(v) {
    const result=await timedRequest('achievements?character_id='+v.id);
    if(!live(v)) return;
    v.data=readLedger(result,v.id,road());
    v.available=v.data.achievements.filter(ready);
    if((sessionState.character.active_title ?? null)!==v.data.active_title) {
      await requests.sync(async()=>({...sessionState.character,active_title:v.data.active_title}));
    }
    return v.data;
  }
  function operate(v,job) {
    if(!live(v) || v.busy || !v.data) return;
    if(!game.online()) {
      select.value=v.data.active_title ?? '';
      announce('Reconnect to update Successes.');
      return;
    }
    remember();
    v.busy=true;
    syncControls(v);
    show(toast,false);
    const operation=job().finally(()=>{
      if(pending===operation) pending=undefined;
      if(live(v)) {
        v.busy=false;
        syncControls(v);
      }
    });
    pending=operation;
    return operation;
  }
  function equip(v,name) {
    if(name===v.data.active_title || name!==null && !v.data.titles.includes(name)) return;
    return operate(v,async()=>{
      try {
        const hero=await requests.sync(async character_id=>{
          if(!live(v) || !game.online()) throw invalid();
          const receipt=await timedRequest('character/title','POST',{character_id,title:name});
          if(receipt?.character_id!==character_id || receipt.active_title!==name) throw invalid();
          return {...sessionState.character,active_title:name};
        });
        if(!hero || !live(v)) return;
        v.data.active_title=name;
        announce(name?'Equipped · '+name:'Title removed');
      } catch {
        if(!live(v)) return;
        try { await reconcile(v); }
        catch { if(live(v)) select.value=v.data.active_title ?? ''; }
        if(live(v)) {
          titleOptions(v.data);
          announce(v.data.active_title===name?'Title confirmed':'Title could not be changed');
        }
      }
    });
  }

  // Every receipt is its own server transaction. Stop on uncertainty and
  // re-read the canonical ledger before enabling another submission.
  function claim(v,rows) {
    const batch=rows.filter(ready);
    if(!batch.length || !batch.every(a=>v?.data?.achievements.includes(a))) return;
    return operate(v,async()=>{
      const fresh=[], confirmed=new Set();
      let interrupted=false;
      for(const row of batch) {
        if(!live(v)) return;
        if(!game.online()) {interrupted=true;break;}
        text(all,'Claiming '+(confirmed.size+1)+' / '+batch.length);
        try {
          const hero=await requests.sync(async character_id=>{
            if(!live(v) || !game.online()) throw invalid();
            const r=await timedRequest('achievements/claim','POST',{character_id,achievement_id:row.id});
            const sheet=readReceipt(r,character_id,row.id);
            if(r.newly_claimed) fresh.push(row);
            return sheet;
          });
          if(!hero) return;
          syncWallet(game,hero);
          confirmed.add(row.id);
        } catch {interrupted=true;break;}
      }
      if(!live(v)) return;
      try {
        const data=await reconcile(v);
        if(!data || !live(v)) return;
        const paid=new Set(data.achievements.filter(a=>a.claimed).map(a=>a.id));
        if([...confirmed].some(id=>!paid.has(id))) throw invalid();
        const settled=batch.filter(a=>paid.has(a.id)).length;
        if(settled>confirmed.size) {
          const hero=await requests.refresh();
          if(!live(v)) return;
          if(hero) syncWallet(game,hero);
        }
        paint(new Set(fresh.map(a=>a.id)));
        if(fresh.length) bus.emit('AudioCue','quest_complete');
        const prefix=batch.length===1 && fresh.length?fresh[0].name:settled+' confirmed';
        const titles=fresh.flatMap(a=>a.title?[a.title]:[]);
        const summary=fresh.length?' · +'+sum(fresh,'xp')+' XP · +'+sum(fresh,'sunmarks')+' Sunmarks':'';
        const rest=batch.length-settled;
        const report=interrupted && rest?' · '+rest+' unresolved · Claim could not be confirmed':'';
        announce(prefix+summary+(titles.length?' · '+titles.join(' · '):'')+report);
        queueMicrotask(()=>{
          if(!live(v)) return;
          const next=claims[0] ?? [...filters.children].find(b=>b.getAttribute('aria-pressed')==='true');
          if(next) {next.disabled=false;next.focus({preventScroll:true});}
        });
      } catch {
        if(live(v)) {
          unavailable(v);
          announce(confirmed.size+' confirmed · '+(batch.length-confirmed.size)+' unresolved · Refresh to reconcile');
        }
      }
    });
  }

  async function open() {
    const v={id:sessionState.character.char_id,visit:requests.visit(),busy:true};
    view=v;
    if(owner!==v.id) {
      category=state='all';
      positions.clear();
      disclosed.clear();
      owner=v.id;
    }
    show(toast,false);
    tabs.replaceChildren();
    filters.replaceChildren();
    select.replaceChildren();
    score({points:0,achievements:[]});
    set('title-list','');
    claims.length=0;
    text(list,'Checking progress…');
    syncControls(v);
    try {
      if(pending) await pending.catch(()=>{});
      if(!live(v)) return;
      const data=await reconcile(v);
      if(!data || !live(v)) return;
      select.onchange=()=>{
        if(!live(v) || !v.data) return;
        const chosen=select.value;
        if(!chosen.startsWith('show:')) return equip(v,chosen || null);
        const row=v.data.achievements.find(a=>'show:'+a.id===chosen);
        if(!row) return;
        filter(row.category);
        const card=[...list.children].find(el=>el.dataset.achievement===row.id);
        card?.scrollIntoView?.({block:'center'});
        announce('Earn '+row.title+' · '+row.name);
      };
      v.busy=false;
      paint();
      if(!guide && data.achievements.some(a=>['belfry','crypt','sun_meadow','briar_thorn','hollow','clockwork','salt_reef'].includes(a.id))) {
        void loadGuide().then(book=>{
          if(!book.families || !book.monsters) return;
          guide=book;
          if(live(v) && !v.busy) {remember();paint();}
        }).catch(()=>{ /* The register works without portrait art. */ });
      }
    } catch { if(live(v)) {v.busy=false;unavailable(v);} }
  }
  return open;
}
