import { actQuests, itemsById, loadQuests } from '../api.js?v=32';
import { bus, inWorld, get, node, sessionState, set, tr } from '../state.js?v=32';
import { activeQuest, objective, questDone } from './dialogue.js?v=32';
import { available, evidence, humanize } from './island.js?v=32';
import { nextSite, questNavigation } from './navigation.js?v=32';
import { icon, tip } from './atelier_icons.js?v=32';
import { charmIcon, itemIcon } from './inventory.js?v=32';
import { portrait } from './bestiary.js?v=32';
import { ui } from './catalog.js?v=32';

const cast={elder_bellkeeper:0,bellkeeper:1,tide_cantor:2,root_warden:3,ferrymaster:4,grove_archivist:5};
// Island residents wear the same guide models as the live crowd. Their
// trade badges distinguish different jobs using a shared silhouette.
const residents={miller:[4,'sun'],herbalist:[5,'leaf'],forester:[0,'leaf'],smith:[4,'sword'],
  drill_guide:[4,'stats'],innkeeper:[5,'potion'],crypt_gate:[0,'lock'],tally_forge:[0,'gem'],dawn_skiff:[0,'wind']};
const creatures={ring:[3,'Hollow Echo'],echo_wisp:[4,'Echo Wisp'],span_patrol_won:[0,'Bell-Hound'],
  tide_patrol_won:[1,'Tide-Sentinel'],root_patrol_won:[2,'Thorn-Wisp'],dawnbreak_crypt_won:[10,'Cloister Sentinel'],
  belfry_won:[12,'Bell-Archon']};
const gifts=['cloak_warden_cape','helm_sun_crest','offhand_aegis_tower','weapon_bell_hammer'];
const chapters=[
  ['mainStory',q=>!q.optional],
  ['isle',q=>q.chapter===0],
  ['mainland',q=>q.chapter>0],
  ['sideQuests',q=>q.optional],
  ['completed',questDone]
];
const find=id=>actQuests.find(q=>q.id===id);
const goalOf=(q,hero)=>{
  const [text,site]=objective(q,hero);
  return {text,site:nextSite(q,hero,site)};
};
function npc(q) {
  const [who,trade]=residents[q.npc_id] ?? [cast[q.npc_id] ?? 0];
  const badge=tip(node('span','','npc'),q.npc_name);
  badge.setAttribute('role','img');
  badge.style.backgroundPosition=who*20+'% center';
  if(trade) badge.append(icon(trade,'trade'));
  return badge;
}
function rewards(q,hero) {
  const strip=node('div','','rewards');
  strip.setAttribute('aria-label',ui('reward'));
  for(const [art,n,label] of [[node('span','XP','xpSeal'),q.xp_reward,ui('experience')],
    [node('span','✦','coin'),q.sunmarks_reward,tr('combat_kamas')]]) {
    const reward=node('div','','rewardNum'), amount=node('span',n.toLocaleString(get('language').value));
    amount.append(node('small',label));
    reward.append(art,amount);
    strip.append(reward);
  }
  if(q.id==='Q0.3') {
    const receipt=gifts[hero.milestones.dawnbreak_drop_choice-1];
    const group=tip(node('div','','row loot-choice'),receipt?'Wearable received':'One wearable from the ring');
    if(!receipt) group.append(node('small','1 of'));
    for(const id of receipt?[receipt]:gifts) {
      const item=itemsById.get(id);
      const well=tip(node('span','','loot'),item?.name ?? humanize(id));
      well.append(itemIcon(item ?? {id}));
      group.append(well);
    }
    strip.append(group);
  }
  if(q.id==='Q0.4') {
    const charm=tip(node('span','','loot'),'Initiate Charm · +5 HP');
    charm.append(charmIcon({id:'initiate_charm'}));
    strip.append(charm);
  }
  return strip;
}
function seal(text,state,number,mob) {
  const row=node('div','','step row '+state);
  const mark=node('span',state==='complete'?'✓':state==='active'?'✦':number,'wax');
  mark.setAttribute('aria-label',state);
  row.append(mark,node('span',text,'fill'));
  if(mob) {
    const [id,name]=mob, art=portrait({id,name});
    art.classList.toggle('art',true);
    art.title=name;
    row.append(art);
  }
  return row;
}
function timeline(q,hero,visit) {
  const box=node('div','','steps'), {text,site}=goalOf(q,hero), m=hero.milestones;
  const done=questDone(q,hero), locked=!done && !available(q,hero);
  const prerequisite=find(q.prereq);
  if(prerequisite) box.append(seal(prerequisite.title,locked?'pending':'complete',1));
  const met=done || !!m[q.milestone_id] || (q.evidence?.length && evidence(q,hero)) ||
    q.id==='Q0.2' && site==='elder_bellkeeper' || q.id==='Q0.3' && !!m.dawnbreak_win_ring;
  const progress=q.evidence?.filter(([key,n])=>(m[key] ?? 0)>=n).length;
  const counter=q.evidence?.length>1?' · '+progress+'/'+q.evidence.length:'';
  const step=met?q.summary:text;
  const status=met?'complete':locked?'pending':'active';
  box.append(seal(step+counter,status,prerequisite?2:1,creatures[site]));
  if(!done && !locked) {
    const actions=node('div','','route row');
    for(const [name,walk] of [[ui('locate'),false],[ui('walk'),true]]) {
      const button=tip(node('button','',walk?'primary':'locate'),name+' · '+q.title);
      button.append(icon(walk?'walk':'locate'),name);
      button.onclick=()=>visit(q,walk);
      actions.append(button);
    }
    box.append(actions);
  }
  const last=done?ui('completed')+' · '+q.npc_name:locked?ui('finish')+' '+(prerequisite?.title || 'the previous quest'):ui('report')+' '+q.npc_name;
  box.append(seal(last,done?'complete':met&&!locked?'active':'pending',prerequisite?3:2));
  return box;
}

export function chronicles(record,advance,game,atelier,locate) {
  const nav=questNavigation(game,locate), tree=get('quest-list'), tracker=get('objectives'), page=get('chapter');
  const menu=get('chapter-toggle'), book=get('journal');
  let previous=[], selected, pins=[], following=true, key, initialized=false, destinationId, lastSite, previousMain;
  let groups=new Set([0]);
  const active=q=>q && available(q,sessionState.character);
  function persist() {
    try { localStorage.setItem(key,JSON.stringify({pins,following})); } catch { /* Session-only HUD. */ }
  }
  function reconcile(hero) {
    if(!actQuests.length) return;
    if(!initialized) {
      initialized=true;
      try {
        const saved=JSON.parse(localStorage.getItem(key));
        if(Array.isArray(saved?.pins)) {
          pins=[...new Set(saved.pins.filter(id=>typeof id==='string'))].slice(0,3);
          following=saved.following===true;
        }
      } catch { /* Invalid or blocked preferences. */ }
    }
    const main=activeQuest(hero);
    pins=pins.filter(id=>active(find(id)));
    if(main && active(main) && following && !pins.includes(main.id) && pins.length<3) pins.unshift(main.id);
    if(!find(selected) || (selected===previousMain && main && previousMain!==main.id)) {
      selected=main?.id ?? pins[0] ?? actQuests[0].id;
    }
    previousMain=main?.id;
    if(!active(find(destinationId))) destinationId=pins[0] ?? main?.id;
    persist();
  }
  function togglePin(q) {
    if(!active(q)) return;
    if(pins.includes(q.id)) {
      pins=pins.filter(id=>id!==q.id);
      if(!q.optional) following=false;
      if(q.id===destinationId) destinationId=undefined;
    } else {
      if(pins.length>=3) return atelier.message(ui('pinLimit'));
      pins.push(q.id);
      if(!q.optional) following=true;
      destinationId=q.id;
      atelier.expandTracker();
    }
    nav.reset();
    paint();
  }
  function visit(q,walk) {
    if(!active(q)) return;
    destinationId=q.id;
    const hero=sessionState.character;
    const {site}=goalOf(q,hero);
    if(walk) {
      atelier.expandTracker();
      track(hero);
    }
    return nav.visit(q,site,walk);
  }
  function expand(on) {
    book.classList.toggle('tree-open',on);
    menu.setAttribute('aria-expanded',String(on));
  }
  function choose(q,fromTracker=false) {
    if(selected!==q.id) nav.reset();
    selected=q.id;
    expand(false);
    if(fromTracker) {
      groups.add(q.optional?3:0);
      atelier.open('quests-modal',true);
    }
    journal(sessionState.character);
    page.scrollTop=0;
  }
  function task(q,hero) {
    const row=node('div','','task row'), button=tip(node('button','','plain'),q.summary);
    button.dataset.quest=q.id;
    const chapter=node('span','Act I · '+ui('chapter')+' '+q.chapter,'sr');
    const text=goalOf(q,hero).text;
    button.append(chapter,node('b',q.title),node('small',text));
    button.onclick=()=>choose(q,true);
    const pin=tip(node('button','','icon'),'Unpin '+q.title);
    pin.append(icon('pin'));
    pin.onclick=()=>togglePin(q);
    const walk=tip(node('button','','icon'),ui('walk')+' · '+text);
    walk.append(icon('walk'));
    walk.onclick=()=>visit(q,true);
    row.append(pin,button,walk);
    return row;
  }
  function track(hero) {
    const focus=find(destinationId) ?? activeQuest(hero), dest=focus && goalOf(focus,hero);
    const signature=focus?.id+'|'+dest?.site;
    if(signature!==lastSite) nav.reset();
    lastSite=signature;
    bus.emit('ObjectiveChanged',{goal:dest?.text,site:dest?.site,quest:focus?.id});
    set('quest-count',pins.length+'/3');
    set('story-code',focus?.id || '');
    tracker.replaceChildren(...pins.map(id=>task(find(id),hero)));
    if(!pins.length) {
      const empty=node('button',ui('pinHint'),'plain');
      empty.onclick=()=>atelier.open('quests-modal',true);
      tracker.append(empty);
    }
  }
  function dossier(q,hero) {
    const heading=node('div','','byline row'), caption=node('div','','fill');
    const overline=node('div',questDone(q,hero)?ui('completed'):'Act I · '+ui('chapter')+' '+q.chapter,'overline');
    caption.append(overline,node('h3',q.title),node('small',q.npc_name+' · '+q.region));
    heading.append(npc(q),caption);
    if(active(q)) {
      const pinned=pins.includes(q.id), pin=tip(node('button','','icon'),ui(pinned?'unpinQuest':'pinQuest'));
      pin.setAttribute('aria-pressed',String(pinned));
      pin.append(icon('pin'));
      pin.onclick=()=>togglePin(q);
      heading.append(pin);
    }
    page.replaceChildren(node('div','','landscape'),heading,node('p',q.dialogue?.[0]?.line ?? q.summary),
      timeline(q,hero,visit),rewards(q,hero));
  }
  function journal(hero) {
    const scroll=tree.parentElement.scrollTop;
    tree.replaceChildren();
    const complete=actQuests.filter(q=>questDone(q,hero)).length;
    set('journal-count',complete+'/'+actQuests.length);
    chapters.forEach(([name,filter],index)=>{
      const list=actQuests.filter(q=>filter(q,hero)), done=list.filter(q=>questDone(q,hero)).length;
      const group=node('details',''), label=node('summary',ui(name));
      group.open=groups.has(index);
      label.append(node('small',done+'/'+list.length));
      group.append(label);
      group.ontoggle=()=>{if(group.open) groups.add(index);else groups.delete(index)};
      for(const q of list) {
        const button=tip(node('button',''),q.id+' · '+q.title);
        button.dataset.quest=q.id;
        button.setAttribute('aria-pressed',String(q.id===selected));
        button.append(icon(questDone(q,hero)?'check':active(q)?'star':'lock'),node('span',q.title));
        button.onclick=()=>choose(q);
        group.append(button);
      }
      if(!list.length) group.append(node('small',ui('noQuests')));
      tree.append(group);
    });
    tree.parentElement.scrollTop=scroll;
    const q=find(selected);
    if(q) dossier(q,hero);
    else page.replaceChildren(node('h3',ui('codex')),node('p','Quest information unavailable. Reopen to retry.'));
    menu.textContent=ui('chapters')+' · '+complete+'/'+actQuests.length;
  }
  function fieldNotes(hero) {
    const {bellkeeper=0,harvest_total:gathered=0,battle_wins:wins=0,charm_forged:forged=0}=hero.milestones;
    const charmCount=Math.max(forged,hero.unlocked_charms.length);
    const done=[bellkeeper>0,gathered>=3,wins>0,charmCount>0];
    set('field-count',done.filter(Boolean).length+'/4');
    const notes=get('milestones'), totals=get('chronicle-totals');
    notes.replaceChildren();
    totals.replaceChildren();
    done.forEach((complete,i)=>{
      const title=tr('quest_'+(i+1)+'_title'), status=tr(complete?'hud_quest_done':'hud_quest_active');
      const entry=node('p',title+' · '+status);
      entry.title=tr('quest_'+(i+1)+'_desc');
      notes.append(entry);
      if(complete && previous[i]===false) record(title+' · '+status);
    });
    for(const [label,value] of [[ui('harvested'),gathered],[ui('victories'),wins],[tr('hud_charms'),charmCount]]) {
      const row=node('span',label);
      row.append(node('b',value));
      totals.append(row);
    }
    previous=done;
  }
  function paint() {
    if(!inWorld()) return;
    const hero=sessionState.character;
    reconcile(hero);
    track(hero);
    fieldNotes(hero);
    journal(hero);
    if(!actQuests.length) void loadQuests().then(qs=>{if(qs.length && sessionState.character===hero) paint()})
      .catch(error=>console.warn('Chronicles unavailable',error));
  }
  function enter() {
    const hero=sessionState.character;
    key='solvane.tracker.1.'+hero.realm_id+'.'+hero.char_id;
    previous=[];
    pins=[];
    initialized=false;
    following=true;
    groups=new Set([0]);
    destinationId=selected=lastSite=previousMain=undefined;
    nav.reset();
    expand(false);
  }
  function talk(id) {
    if(id===0 && !sessionState.character.milestones.bellkeeper) return advance('bellkeeper',1);
  }
  menu.onclick=()=>expand(!book.classList.contains('tree-open'));
  function accept(q) {
    if (!active(q)) return false;
    if (!pins.includes(q.id)) {
      if (pins.length>=3) return false;
      pins.unshift(q.id);
    }
    if (!q.optional) following=true;
    destinationId=selected=q.id;
    atelier.expandTracker();
    nav.reset();
    paint();
    return true;
  }
  return {enter,paint,talk,accept};
}
