import { mainlandSteps } from './mainland.js?v=30';
import { available, evidence, residentKeys, humanize } from './island.js?v=30';
import { actQuests, loadQuests, recipes, request, residents, workshops, crypt } from '../api.js?v=30';
import { bus, fighting, get, inWorld, node, regionLabel, sessionState, set, tr } from '../state.js?v=30';
import { loadIsland } from '../assets.js?v=30';
import { craftRecipe, syncWallet } from './character.js?v=30';

import { readZone } from './atlas.js?v=30';

const samples=['mat_ley_herb','mat_tide_pearl','mat_amber_shard'];
const siteNames=['bellkeeper','ferrymaster','grove_archivist','altar','elder_bellkeeper',
  'tally_forge','silent_crypt','dawn_skiff','dawnbreak_return',...residentKeys.slice(1),'quest_board'];
const siteLabels={
  elder_bellkeeper:'Talk · Elder Bellkeeper',tally_forge:'Initiate Tally Forge',
  belfry:'Valdoria Belfry Hatch',silent_crypt:'Silent Crypt Gate',dawn_skiff:'Dawn-Skiff · Valdoria',dawnbreak_return:'Dawn-Skiff · Dawnbreak Isle'
};
// The room writes ring and boarding evidence before the quest writer pays out.
// Only the writer's idempotent receipt means that a quest has been turned in.
const questDone=(q,hero)=>hero.milestones['quest_done:'+q.id]===1;
const activeQuest=hero=>actQuests.find(q=>/^Q\d+\.\d+$/.test(q.id) && !questDone(q,hero));
function objective(q,hero) {
  const m=hero.milestones;
  switch(q.id) {
    case 'Q0.1': return ['Talk to Elder Bellkeeper','elder_bellkeeper'];
    case 'Q0.2': {
      const count=samples.filter((key,i)=>((m.dawnbreak_sample_mask || 0)&(1<<i)) || (!m.dawnbreak_gathered_sites && hero.inventory[key]>0)).length;
      return count===3?['Return to Elder Bellkeeper (3/3)','elder_bellkeeper']:
        ['Gather 3 materials ('+count+'/3) · Sun-Dew Meadow','gather'];
    }
    case 'Q0.3': return m.dawnbreak_win_ring?['Report your victory to Elder Bellkeeper','elder_bellkeeper']:
      ['Defeat the Hollow Echo in Resonance Ring','ring'];
    case 'Q0.4': return ['Forge the Initiate Charm at Tally Forge','tally_forge'];
    case 'Q0.5': return ['Board the Dawn-Skiff to Valdoria','dawn_skiff'];
    default: return [q.summary,q.npc_id];
  }
}
function storyQuest(site,hero) {
  const current=activeQuest(hero);
  if(site==='silent_crypt') return actQuests.find(q=>q.npc_id==='crypt_gate');
  if(site==='dawnbreak_return') return actQuests.find(q=>q.id==='Q0.5');
  const region={bellkeeper:'Valdoria',ferrymaster:'Solmere',grove_archivist:'Aethelwood'}[site];
  if(current && (site===current.npc_id || (region && region===current.region))) return current;
  const matches=actQuests.filter(q=>q.npc_id===site && (!residentKeys.includes(site) || q.chapter===0));
  return matches.find(q=>!questDone(q,hero)) || matches.at(-1);
}
function questCard(q,site,step) {
  const returning=site==='dawnbreak_return';
  const beat=q.dialogue[step];
  const roles={elder_bellkeeper:'Keeper of the Awakening Dais',tally_forge:'The Elder’s lesson',
    silent_crypt:'Threshold of the Silent Crypt',dawn_skiff:'Passage to Valdoria',dawnbreak_return:'Valdoria bridge'};
  set('quest-chapter','Act I · Chapter '+q.chapter);
  set('quest-speaker',returning?'Dawn-Skiff':q.npc_name);
  set('quest-role',roles[site] || q.region+' · Regional guide');
  set('quest-title',returning?'Dawnbreak Isle · Sky Sanctuary':q.id+' · '+q.title);
  set('quest-beat',beat.speaker+' · '+(step+1)+' / '+q.dialogue.length);
  set('quest-line',beat.line);
  const goal=returning?'Ride back to the jetty on Dawnbreak Isle.':q.summary;
  set('quest-goal',q.id==='Q0.4'?goal+' Bring one of each meadow material and 20 Sunmarks.':goal);
  const chips=get('quest-rewards');
  chips.replaceChildren();
  if(q.xp_reward) chips.append(node('span','+'+q.xp_reward+' XP'));
  if(q.sunmarks_reward) chips.append(node('span','+'+q.sunmarks_reward+' Sunmarks'));
  if(q.id==='Q0.3') chips.append(node('span','Wearable gear'));
  if(q.id==='Q0.4') chips.append(node('span','Initiate Charm · +5 HP'));
}
async function questReceipt(hud,q,answer) {
  return hud.sync(async char_id=>{
    try {
      const receipt=await request('quests/complete','POST',{char_id,quest_id:q.id,answer});
      return receipt.character;
    } catch(error) {
      // A lost response can follow a commit. Keep this read in the same character queue.
      if(error.status && error.status<500) throw error;
      const session=await request('auth/session');
      const hero=session.characters.find(c=>c.char_id===char_id);
      if(hero && questDone(q,hero)) return hero;
      throw error;
    }
  });
}
function questActions(game,hud) {
  const dialog=get('quest-modal'), action=get('quest-action');
  const steps=mainlandSteps(game,hud);
  let lastZone, lastSite, pending, bannerTimer;
  async function travel(toMainland) {
    const visit=hud.visit();
    if(!toMainland) {
      try { await loadIsland(game); }
      catch { if(visit===hud.visit()) game.notify('stream_error');return; }
    }
    if(!inWorld() || visit!==hud.visit() || !game.online() || fighting()) return;
    game.travel_dawnbreak(toMainland);
    if(dialog.open) dialog.close();
  }
  async function complete(q,answer) {
    const visit=hud.visit();
    if(pending===visit) return;
    pending=visit;
    const before=sessionState.character.level;
    try {
      // The current server forges this story-only recipe atomically in Q0.4.
      // Use the ordinary craft receipt only if an altar actually offers it.
      if(q.id==='Q0.4' && recipes.some(r=>r.id==='initiate_charm') &&
         !sessionState.character.unlocked_charms.includes('initiate_charm')) {
        const crafted=await craftRecipe(hud,request,'initiate_charm');
        if(!crafted || visit!==hud.visit()) return;
      }
      const hero=await questReceipt(hud,q,answer);
      if(!hero || visit!==hud.visit()) return;
      syncWallet(game,hero);
      bus.emit('QuestCompleted',q.id);
      hud.record(q.title+' · '+tr('hud_quest_done'));
      if(hero.level>before) hud.celebrate(hero.level,hero.level-before);
      if(dialog.open && dialog.dataset.quest===q.id) dialog.close();
    } catch(error) {
      if(!inWorld() || visit!==hud.visit()) return;
      bus.emit('AudioCue','ui_wood_deny');
      if(dialog.open && dialog.dataset.quest===q.id) {
        const hint={quest_prerequisite:'Finish the previous quest first.',quest_objective:objective(q,sessionState.character)[0],item_not_owned:q.summary,
          insufficient_funds:'The forge needs 20 Sunmarks.'};
        set('quest-note',hint[error.message] || tr('network_error'));
        action.disabled=false;
      } else game.notify('network_error');
    } finally {
      if(visit===pending) pending=undefined;
    }
  }
  let lastRegion;
  function frame() {
    steps(activeQuest(sessionState.character),q=>questDialogue({...hud,story:{complete}},20,q));
    const space=game.space(),site=get('interact').dataset.site;
    const station=game.workshop_receipt?.();
    if(station!==undefined) void hud.workshop.open(station);
    if(site && site!==lastSite){
      const worker=residents.find(n=>n.key===site),workshop=workshops.find(w=>w.key===site);
      const label=worker?'Talk · '+worker.name:workshop?humanize(site)+' · '+humanize(workshop.resource):siteLabels[site]??humanize(site);
      set('action-label',label);
    }
    lastSite=site;
    if(!game.online()) return;
    const region=game.region?.() ?? 0;
    if(lastRegion!==region) bus.emit('RegionChanged',lastRegion=region);
    if(space===lastZone?.space) return;
    const zone=readZone(game);
    const landed=lastZone?.local_map_id==='dawnbreak' && zone.local_map_id==='continent';
    lastZone=zone;
    bus.emit('ZoneChanged',zone);
    if(zone.local_map_id==='dawnbreak' || landed) {
      const banner=get('zone-arrival');
      clearTimeout(bannerTimer);
      banner.replaceChildren(landed?regionLabel('Valdoria'):'Dawnbreak Isle',
        node('small',landed?'Bridge Lantern':'Sky Sanctuary'));
      banner.hidden=false;
      bannerTimer=setTimeout(()=>banner.hidden=true,2800);
    }
    // Boarding evidence is durable by the first mainland snapshot. A rejected
    // travel intent never reaches this transition.
    const q=activeQuest(sessionState.character);
    if(landed && q?.id==='Q0.5') void complete(q);
  }
  function enter() {
    lastZone=lastSite=lastRegion=undefined;
    get('zone-arrival').hidden=true;
    frame();
    // A disconnect after landing can leave the boarding evidence without its receipt.
    if(sessionState.character.milestones.dawnbreak_board_skiff) {
      const visit=hud.visit();
      void loadQuests().then(()=>{
        if(!inWorld() || visit!==hud.visit()) return;
        const q=activeQuest(sessionState.character);
        if(q?.id==='Q0.5') return complete(q);
      }).catch(()=>game.notify('network_error'));
    }
  }
  return {enter,frame,travel,complete,enterCrypt:rehearsal=>game.enter_crypt(rehearsal)};
}
function questDialogue(hud,id,selected) {
  const site=siteNames[id],hero=sessionState.character,q=selected??storyQuest(site,hero);
  if(!q) return false;
  const dialog=get('quest-modal'), action=get('quest-action'), lore=get('quest-lore');
  const active=q===activeQuest(hero) || (q.optional && available(q,hero)),returning=site==='dawnbreak_return';
  const [goal,target]=objective(q,hero);
  const unfinished=active && (target==='ring' || target==='gather');
  const boarded=hero.milestones.dawnbreak_board_skiff;
  const veteran=boarded || hero.milestones.battle_wins;
  let step=returning?q.dialogue.length-1:0;
  function show() {
    questCard(q,site,step);
    action.disabled=false;
    if(unfinished && (target==='ring' || step+1===q.dialogue.length)) {
      set('quest-note',goal);
      action.textContent='Continue';
      action.onclick=()=>dialog.close();
      return;
    }
    if(step+1<q.dialogue.length) {
      action.textContent='Next';
      action.onclick=()=>{bus.emit('AudioCue','ui_parchment');step++;show()};
      return;
    }
    if(returning && !(boarded && active)) {
      action.textContent='Return to Dawnbreak Isle';
      action.onclick=()=>hud.story.travel(false);
    } else if(site==='dawn_skiff' && (active || veteran || questDone(q,hero))) {
      action.textContent='Board Dawn-Skiff to Valdoria';
      action.onclick=()=>hud.story.travel(true);
    } else if(site==='silent_crypt' && !(active && hero.milestones.dawnbreak_crypt_won)) {
      const level=crypt.level??4,min=crypt.rehearsal_level??2;
      const enter=rehearsal=>{dialog.close();return rehearsal?hud.story.enterCrypt(true):hud.dungeon(14)};
      action.textContent='Dungeon & Resonance · Lv '+level;
      action.disabled=hero.level<level;
      action.onclick=()=>enter(false);
      lore.hidden=false;
      lore.textContent='Rehearse · Lv '+min;
      lore.disabled=hero.level<min;
      lore.onclick=()=>enter(true);
      set('quest-note','Leave the glowing striped tiles before ending your turn.');
    } else if(q.id==='Q3.1' && active && hero.milestones.belfry_cleared) {
      const choose=answer=>{
        lore.disabled=action.disabled=true;
        return hud.story.complete(q,answer).finally(()=>{lore.disabled=action.disabled=false});
      };
      lore.hidden=false;
      lore.textContent='Knock twice';
      action.textContent='Lift the bell';
      lore.onclick=()=>choose('knock');
      action.onclick=()=>choose('lift');
      set('quest-note','Choose your answer to the Keeper.');
    } else if(q.id==='Q3.1' && active) {
      action.textContent='Continue';
      action.onclick=()=>dialog.close();
      set('quest-note','Find the hatch at the Valdoria waystone.');
    } else if(!active || (q.optional && !evidence(q,hero))) {
      action.textContent='Continue';
      action.onclick=()=>dialog.close();
      if(!questDone(q,hero)) set('quest-note',active?q.summary:'Follow your active quest in Chronicles.');
    } else {
      action.textContent=q.id==='Q0.4'?'Craft Initiate Charm & Complete Quest':'Complete Quest';
      action.onclick=()=>{
        action.disabled=true;
        set('quest-note','');
        return hud.story.complete(q);
      };
    }
  }
  dialog.dataset.quest=q.id;
  set('quest-note','');
  lore.hidden=id>=3;
  lore.textContent='Local lore';
  lore.disabled=false;
  lore.onclick=()=>{dialog.close();window.openWorldSite(id,true)};
  show();
  dialog.showModal();
  hud.focus?.(id);
  hud.record(tr('action_talk')+' · '+q.npc_name);
  if(id<3) void hud.talk(id);
  return true;
}

export { activeQuest, objective, questDone, questActions, questDialogue };
