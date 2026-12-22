import { actQuests, storySteps } from '../api.js?v=32';
import { fighting, get, inWorld, node, prop, visible, sessionState, tr } from '../state.js?v=32';
import { available, evidence } from './island.js?v=32';

const actions={
  span_map_talk:'Ask the Keeper about the map', span_line_seen:'Trace the west rail',
  span_line_released:'Release the rescue line', span_arch_answered:'Attune the charm',
  span_hatch_seen:'Inspect the hatch', tide_ferry_met:'Meet the Ferrymaster',
  tide_cantor_met:'Talk to the Tide-Cantor', tide_fork_taken:'Recover the tuning fork',
  tide_step_sounded:'Sound the shallow step', tide_fork_returned:'Return the fork',
  root_span_south:'Start the north crossing', root_span_crossed:'Finish the crossing',
  root_archivist_met:'Ask the Grove Archivist', root_rubbing_matched:'Match the growth rings',
  root_warden_met:'Talk to the Root-Warden', root_peg_freed:'Free the peg',
  span_patch_accepted:'Offer to mend the glove', span_patch_round:'Round patch',
  span_patch_square:'Square patch', span_tray_taken:'Take the tray', span_place_left:'Set the left bowl',
  span_place_right:'Set the right bowl', span_place_glove:'Set the bench place'
};

// Talking to one of these people is the step itself. The dialogue submits it.
const talks={bellkeeper:'span_map_talk',ferrymaster:'tide_ferry_met',tide_cantor:'tide_cantor_met',
  grove_archivist:'root_archivist_met',root_warden:'root_warden_met'};
const speaker=key=>Object.keys(talks).find(npc=>talks[npc]===key);
// The evidence a player still needs, phrased as the next thing to do.
const hints={
  span_map_talk:'Talk to the Bellkeeper',span_line_seen:'Trace the west rail on the Map Table inside the Guild Shrine',
  span_patrol_won:'Clear the Bell-Hounds at the west rail',span_line_released:'Release the rescue line at the west rail',
  span_arch_answered:'Attune your charm at the Valdoria Waystone',span_hatch_seen:'Inspect the hatch at the Valdoria Waystone',
  span_patch_accepted:'Offer to mend the glove first',span_patch_count:'Gather three Ley Herbs',
  span_patch_shape:'Bring the herbs to the Bellkeeper and pick a patch',span_tray_taken:'Take the tray from the Map Table',
  span_place_mask:'Set both bowls and the bench place at the west rail',tide_cove_boarded:'Board the Suntide Skiff at Aethelwood cove',
  tide_quay_arrived:'Sail from Aethelwood cove to Solmere',tide_ferry_met:'Meet the Ferrymaster at the Solmere quay',
  tide_cantor_met:'Talk to the Tide-Cantor at the abbey',tide_patrol_won:'Clear the Tide-Sentinels at the shallow stair',
  tide_fork_taken:'Recover the tuning fork at the shallow stair',tide_step_sounded:'Sound the shallow step',
  tide_fork_returned:'Return the fork to the Tide-Cantor',root_span_south:'Start at the south end of the Ancient Span',
  root_span_crossed:'Finish the crossing at the north end',root_archivist_met:'Ask the Grove Archivist by the spring',
  root_rubbing_matched:'Match the growth rings at the Watchtower',root_warden_met:'Talk to the Root-Warden in the grove',
  root_patrol_won:'Quiet the Thorn-Wisps in the grove',root_peg_freed:'Free the peg in the grove',
  span_attune_arch:'Finish A Bell Underfoot',tide_return_fork:'Finish How Deep Is Supper?',root_quiet_wisps:'Finish Room for One More Ring',
  belfry_room_clear:'Descend through the Belfry hatch',belfry_cleared:'Stop the Bell-Archon'
};
// Evidence with several actions behind it.
const parts={span_patch_accepted:'span_patch_count',span_patch_round:'span_patch_shape',span_patch_square:'span_patch_shape',
  span_place_left:'span_place_mask',span_place_right:'span_place_mask',span_place_glove:'span_place_mask',root_span_south:'root_span_crossed'};
const counts=(q,key)=>q?.evidence?.some(([id])=>id===(parts[key] ?? key));

export function missingStep(q,m) {
  const found=q.evidence?.find(([key,min])=>(m[key]??0)<min), key=found?.[0];
  if(!hints[key]) return '';
  if(key==='span_patch_count') return m.span_patch_accepted?hints[key]+' ('+(m[key]??0)+'/3)':'Offer to mend the glove at the Guild Shrine door';
  return key==='root_span_crossed' && !crossing(m)?hints.root_span_south:hints[key];
}
// The room holds the crossing for one uninterrupted visit. After a reconnect
// only the durable south end is left, and the walk has to start over.
let span;
const crossing=m=>m.root_span_south && span===sessionState.character?.char_id;
export const crossingLost=m=>!!m.root_span_south && !m.root_span_crossed && !crossing(m);

function offered({key,requires},m) {
  if(key==='root_span_south' && m.root_span_south) return !m.root_span_crossed;
  if(m[key] || !m[requires] || !actions[key]) return false;
  if(key==='root_span_crossed') return !crossingLost(m);
  if(key==='span_patch_round' || key==='span_patch_square') return m.span_patch_count===3 && !m.span_patch_shape;
  return true;
}
// What stands between the player and a prop that has nothing to offer yet.
function locked(near,hero,current) {
  const m=hero.milestones;
  let found;
  for(const s of near) {
    const q=actQuests.find(q=>counts(q,s.key));
    if(!q || m[s.key] || m['quest_done:'+q.id] || q!==current && !q.optional && found) continue;
    if(q===current || !found) found={s,q};
  }
  if(!found) return '';
  const {s,q}=found, before=actQuests.find(a=>a.id===q.prereq);
  const need=available(q,hero)?missingStep(q,m):before && 'Finish '+before.title;
  return need?actions[s.key]+' · '+need+' first':'';
}

// An accepted step is durable before the corresponding world acknowledgement.
// Refresh once, on that acknowledgement, even if the player has walked away.
export function mainlandSteps(game,hud,activeQuest,open) {
  const panel=get('story-steps');
  let key='',pending,reading,primary,settled,voyage;
  function submit(code,done) {
    if(pending!==undefined || reading!==undefined || !game.online() || fighting()) return false;
    game.story_step(code);
    pending=hud.visit();
    settled=done;
    const step=storySteps.find(s=>s.code===code)?.key;
    if(step==='root_span_south') span=sessionState.character.char_id;
    if(step==='root_span_crossed') span=undefined;
    panel.inert=true;
    return true;
  }
  function read(visit) {
    const done=settled;
    reading=visit;
    pending=settled=undefined;
    void hud.refresh().catch(()=>{
      if(visit===hud.visit()) game.notify('network_error');
    }).finally(()=>{
      if(reading===visit) reading=undefined;
      if(visit===hud.visit()) done?.();
    });
  }
  function hide() {
    visible(panel,false);
    key='';
    primary=undefined;
    delete panel.dataset.keys;
  }
  const nearby=space=>storySteps.filter(s=>s.space_id===space && game.story_near(s.x_mm,s.z_mm));
  function button(label,action) {
    const el=node('button',label);
    el.onclick=action;
    panel.append(el);
    return el;
  }
  // Submit whatever meeting this person proves. The room checks the distance.
  function talk(npc,done) {
    const hero=sessionState.character, step=storySteps.find(s=>s.key===talks[npc]);
    if(!step || !game.story_near || !offered(step,hero.milestones) || !game.story_near(step.x_mm,step.z_mm)) return false;
    return submit(step.code,done);
  }
  function owns(e) {
    const code=e.code || 'Key'+(e.key || '').toUpperCase();
    if(!primary || panel.hidden || e.altKey || e.ctrlKey || e.metaKey || code!=='KeyE' && code!=='KeyF') return false;
    e.preventDefault();
    e.stopImmediatePropagation();
    // Swallow a second press too, or it would open the shrine door behind it.
    if(!e.repeat && !panel.inert) primary.click();
    return true;
  }
  function frame(space) {
    if(!game.story_near) return;
    const visit=hud.visit();
    if(pending!==visit) pending=undefined;
    if(reading!==visit) reading=undefined;
    if(pending===visit && !game.story_pending()) read(visit);
    const hero=sessionState.character;
    prop(panel,'inert',reading===visit || pending===visit);
    if(!inWorld() || !hero || !game.online() || fighting() || space===2) return hide();
    const m=hero.milestones, near=nearby(space);
    if(!near.length) {
      voyage=undefined;
      return hide();
    }
    // The skiff records its own evidence. Read it once on reaching the quay.
    if(voyage!==visit && m['quest_done:Q1.3'] && !m.tide_quay_arrived && near.some(s=>s.key==='tide_ferry_met')) {
      voyage=visit;
      if(pending===undefined && reading===undefined) read(visit);
    }
    const q=activeQuest(hero);
    // The tracked story comes first, so the keys never pick an errand over it.
    const steps=near.filter(s=>offered(s,m)).sort((a,b)=>counts(q,b.key)-counts(q,a.key));
    const keeper=near.some(s=>s.key==='span_map_talk');
    const quests=keeper?actQuests.filter(a=>a.chapter===1 && a.optional && available(a,hero) && evidence(a,hero)):[];
    if(q?.chapter>0 && evidence(q,hero) && ((keeper && q.npc_id==='bellkeeper') || near.some(s=>q.evidence?.some(([id])=>id===s.key)))) quests.unshift(q);
    const ready=quests.length;
    // The three articulated story residents can also explain an unfinished
    // objective. Only the server-acknowledged step can enable its turn-in.
    const host={NPC_BridgeKeeper:'span_map_talk',NPC_TideCantor:'tide_cantor_met',NPC_RootWarden:'root_warden_met'};
    if(q?.cast_node && !quests.includes(q) && near.some(s=>s.key===host[q.cast_node] && !steps.includes(s))) quests.push(q);
    const hint=steps.length || ready?'':locked(near,hero,q);
    const next=[...steps.map(s=>s.code),...quests.map(a=>a.id),ready,hint].join(',');
    if(next===key) return;
    key=next;
    visible(panel,steps.length || quests.length || hint);
    panel.replaceChildren();
    for(const s of steps) button(actions[s.key],()=>{
      // A person answers, and the dialogue submits the step. A prop does not.
      if(counts(q,s.key) && q.npc_id===speaker(s.key)) open(q);
      submit(s.code);
    });
    for(const a of quests) button(tr('action_talk')+' · '+a.npc_name+' · '+a.title,()=>open(a));
    // An unfinished talk never takes the keys away from a door or a pack.
    primary=steps.length || ready?panel.firstElementChild:undefined;
    if(primary) {
      primary.prepend(node('kbd','E / F'));
      panel.dataset.keys='1';
    } else delete panel.dataset.keys;
    if(hint) panel.append(node('span',hint,'step-hint'));
  }
  return {frame,talk,key:owns};
}
