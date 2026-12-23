// One owner of the Success ledger, worn cosmetics and filed pages (ADR-0040).
import { loadLore, timedRequest } from '../api.js?v=32';
import { bus, get, inWorld, openDialogs, sessionState } from '../state.js?v=32';
import { syncWallet } from './character.js?v=32';
import { humanize } from './island.js?v=32';

// Enough words to stay usable when the pack itself cannot be read.
const spare={chest:'Success chest',claim:'Claim',claim_all:'Claim All',close:'Close',retry:'Try again',
  offline:'Reconnect to update your Successes.',unavailable:'Progress unavailable. Refresh before claiming.',
  refresh:'Refresh Successes',grimoire:'Lore & Grimoire',points:'{n} pts',milestone:'{n} point milestone'};
const amount=n=>Number.isSafeInteger(n) && n>=0;
const words=list=>Array.isArray(list) && list.every(s=>typeof s==='string');
const invalid=()=>new Error('Unconfirmed prestige ledger');

export function readPrestige(data,id) {
  const worn=['active_title_id','active_ornament_id','active_trivet_hat_id'];
  if(data?.character_id!==id || !amount(data.points)
    || !['claimed_success_ids','unclaimed','discovered_lore_ids','reachable_lore_ids','categories'].every(k=>words(data[k]))
    || !['titles','ornaments','trivet_hats'].every(k=>Array.isArray(data[k]) && data[k].every(c=>typeof c.id==='string' && typeof c.unlocked==='boolean'))
    || !Array.isArray(data.successes) || data.successes.some(s=>typeof s.id!=='string' || ![s.points,s.xp,s.sunmarks].every(amount)
      || typeof s.claimed!=='boolean' || typeof s.live!=='boolean')
    || !Array.isArray(data.ladder?.rungs) || !amount(data.ladder.max)
    || worn.some(k=>data[k]!==null && typeof data[k]!=='string')) throw invalid();
  return data;
}

// Nine story beats ask for silence. The scene raises the hold, and it ends only
// once the hero has walked away from where it stopped. The first shipped beat is
// Kip opening his glove at the end of Q3.1. Later chapters emit QuietScene.
const quietQuests=new Set(['Q3.1']), stride=3;
let pose, left;
function hold(on) {
  if(on) {
    left=undefined;
    document.body.dataset.quietSceneHold='true';
  } else if(document.body.dataset.quietSceneHold) left=pose ?? {x:0,z:0};
}
bus.on('QuietScene',hold);
bus.on('QuestCompleted',id=>{
  if(!quietQuests.has(id)) return;
  hold(true);
  hold(false);
});
bus.on('ListenerChanged',next=>{pose=next});
bus.on('ZoneChanged',()=>{if(left) releaseHold()});
function releaseHold() {
  left=undefined;
  delete document.body.dataset.quietSceneHold;
}

/** True while no celebration may appear, sound or pulse. */
export function quietScene() {
  if(left && pose && Math.hypot(pose.x-left.x,pose.z-left.z)>stride) releaseHold();
  return document.body.dataset.quietSceneHold==='true' || document.body.matches('.combat,.fitting,.arriving')
    || !get('combat-result').hidden || !get('cinematic').hidden || !openDialogs().next().done;
}

export function prestige(game,requests) {
  let book, pack, language, seen, known, reading, stale, busy=false, failed=false, revision=0;
  const changed=fresh=>bus.emit('Prestige',{fresh:fresh ?? []});
  const live=(visit,id)=>inWorld() && requests.visit()===visit && sessionState.character?.char_id===id;
  function accept(data) {
    const fresh=known?data.unclaimed.filter(id=>!known.has(id)):[];
    known=new Set([...known ?? [],...data.unclaimed]);
    book=data;
    failed=false;
    revision++;
    changed(fresh);
  }
  async function read() {
    do {
      stale=false;
      const visit=requests.visit(), id=sessionState.character?.char_id, before=revision;
      try {
        const data=readPrestige(await timedRequest('successes?character_id='+id),id);
        if(!live(visit,id)) continue;
        // A claim that settled during this read already holds the newer truth.
        if(before!==revision) stale=true;
        else accept(data);
      } catch(error) {
        if(!live(visit,id)) continue;
        console.warn('Success chest unavailable',error);
        failed=true;
        changed();
      }
    } while(stale && inWorld());
  }
  function refresh() {
    if(reading) stale=true;
    else reading=read().finally(()=>{reading=undefined});
    return reading;
  }
  async function localize() {
    const code=get('language').value || 'en';
    if(code===language) return;
    language=code;
    try {
      const next=await loadLore(code);
      if(language!==code) return;
      pack=next;
      changed();
    } catch(error) {
      if(language===code) language=undefined;
      console.warn('Lore pack unavailable',error);
    }
  }
  function t(key,vars={}) {
    return String(pack?.ui?.[key] ?? spare[key] ?? humanize(key)).replace(/\{(\w+)\}/g,(all,name)=>vars[name] ?? all);
  }
  const shelf={title:'titles',ornament:'ornaments',trivet_hat:'trivet_hats'};
  function name(kind,id) {
    if(kind!=='success') {
      const row=pack?.[shelf[kind]]?.[id];
      return (typeof row==='string'?row:row?.name) ?? book?.[shelf[kind]].find(c=>c.id===id)?.name ?? humanize(id);
    }
    return id.startsWith('ladder_')?t('milestone',{n:id.slice(7)}):pack?.successes?.[id]?.name ?? humanize(id);
  }
  /** The cosmetic behind a peer's wire code. Zero and unknown codes are bare. */
  const worn=(kind,code)=>pack?.[kind+'_ids']?.[code-1];
  /** Everything one receipt pays, in words. */
  function rewards(id) {
    const rung=book?.ladder.rungs.find(r=>r.id===id), row=rung ?? book?.successes.find(r=>r.id===id);
    if(!row) return [];
    const list=rung?[]:[t('points',{n:row.points}),t('xp',{n:row.xp})];
    if(row.sunmarks) list.push(t('sunmarks',{n:row.sunmarks}));
    for(const kind of Object.keys(shelf)) for(const own of row[shelf[kind]] ?? []) list.push(name(kind,own));
    if(row.reserved) list.push(t('keepsake')+' · '+(pack?.keepsakes?.[row.reserved] ?? humanize(row.reserved)));
    return list;
  }
  // One write at a time. A refused or lost write always ends in a fresh read.
  async function write(job) {
    if(busy || !book) return;
    if(!game.online()) throw Object.assign(new Error('offline'),{key:'offline'});
    busy=true;
    changed();
    try { return await job(); }
    catch(error) {
      if(inWorld()) await refresh();
      throw error;
    } finally {
      busy=false;
      changed();
    }
  }
  const claim=id=>write(async()=>{
    let receipt;
    try {
      const hero=await requests.sync(async character_id=>{
        const reply=await timedRequest('successes/claim','POST',id?{character_id,id}:{character_id,claim_all:true});
        readPrestige(reply,character_id);
        if(reply.character?.char_id!==character_id || !words(reply.newly_claimed) ||
          ![reply.granted?.xp,reply.granted?.sunmarks].every(amount)) throw invalid();
        receipt=reply;
        return seen=reply.character;
      });
      if(!hero) return;
      syncWallet(game,hero);
      accept(receipt);
      return receipt;
    } catch(error) {
      // The payment may have settled before its reply was lost.
      if(!error.status || error.status>=500) {
        const hero=await requests.refresh().catch(()=>{});
        if(hero) syncWallet(game,hero);
      }
      throw error;
    }
  });
  const equip=(slot,id)=>write(async()=>{
    let next;
    const hero=await requests.sync(async character_id=>{
      next=readPrestige(await timedRequest('prestige/equip','POST',{character_id,slot,id}),character_id);
      return seen={...sessionState.character,active_ornament_id:next.active_ornament_id,
        active_trivet_hat_id:next.active_trivet_hat_id,
        active_title:next.titles.find(row=>row.id===next.active_title_id)?.name ?? null};
    });
    if(hero) accept(next);
    return hero && next;
  });
  const discover=id=>write(async()=>{
    const visit=requests.visit(), character_id=sessionState.character.char_id;
    const next=readPrestige(await timedRequest('lore/discover','POST',{character_id,id}),character_id);
    if(!live(visit,character_id)) return;
    accept(next);
    return next;
  });
  return {
    get book() { return book; },
    get pack() { return pack; },
    get busy() { return busy; },
    get failed() { return failed; },
    t,name,worn,rewards,claim,equip,discover,refresh,
    found:id=>!!book?.discovered_lore_ids.includes(id),
    // Every settled receipt publishes a new sheet, so a new sheet is the cue.
    sheet() {
      void localize();
      if(sessionState.character===seen) return;
      seen=sessionState.character;
      void refresh();
    },
    enter() {
      book=seen=known=undefined;
      failed=false;
      revision++;
      releaseHold();
      changed();
    }
  };
}
