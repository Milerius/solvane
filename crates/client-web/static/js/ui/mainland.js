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

function offered({key,requires},m) {
  if(key==='root_span_south' && m.root_span_south) return !m.root_span_crossed;
  if(m[key]) return false;
  // The crossing is recorded by the skiff, independently of character sheet reads.
  if(key==='tide_ferry_met') return !!m['quest_done:Q1.3'];
  if(!m[requires]) return false;
  if(key==='span_patch_round' || key==='span_patch_square') return m.span_patch_count===3 && !m.span_patch_shape;
  return !!actions[key];
}

// An accepted step is durable before the corresponding world acknowledgement.
// Refresh once, on that acknowledgement, even if the player has walked away.
export function mainlandSteps(game,hud,activeQuest,open) {
  const panel=get('story-steps');
  let key='',pending,reading;
  function submit(code) {
    if(pending!==undefined || reading!==undefined || !game.online() || fighting()) return;
    game.story_step(code);
    pending=hud.visit();
    panel.inert=true;
  }
  return space=>{
    if(!game.story_near) return;
    const visit=hud.visit();
    if(pending!==visit) pending=undefined;
    if(reading!==visit) reading=undefined;
    if(pending===visit && !game.story_pending()) {
      reading=visit;
      pending=undefined;
      void hud.refresh().catch(()=>{
        if(visit===hud.visit()) game.notify('network_error');
      }).finally(()=>{if(reading===visit) reading=undefined});
    }
    const hero=sessionState.character;
    prop(panel,'inert',reading===visit || pending===visit);
    if(!inWorld() || !hero || !game.online() || fighting() || space===2) {
      visible(panel,false);
      key='';
      return;
    }
    const m=hero.milestones;
    const near=storySteps.filter(s=>s.space_id===space && game.story_near(s.x_mm,s.z_mm));
    if(!near.length) {
      visible(panel,false);
      key='';
      return;
    }
    const q=activeQuest(hero);
    const steps=near.filter(s=>offered(s,m));
    const keeper=near.some(s=>s.key==='span_map_talk');
    const quests=keeper?actQuests.filter(a=>a.chapter===1 && a.optional && available(a,hero) && evidence(a,hero)):[];
    if(q?.chapter>0 && evidence(q,hero) && ((keeper && q.npc_id==='bellkeeper') || near.some(s=>q.evidence?.some(([id])=>id===s.key)))) quests.push(q);
    // The three articulated story residents can also explain an unfinished
    // objective. Only the server-acknowledged step can enable its turn-in.
    const host={NPC_BridgeKeeper:'span_map_talk',NPC_TideCantor:'tide_cantor_met',NPC_RootWarden:'root_warden_met'};
    if(q?.cast_node && !quests.includes(q) && near.some(s=>s.key===host[q.cast_node])) quests.push(q);
    const next=[...steps.map(s=>s.code),...quests.map(a=>a.id)].join(',');
    if(next===key) return;
    key=next;
    visible(panel,key);
    panel.replaceChildren();
    for(const s of steps) {
      const button=node('button',actions[s.key]);
      button.onclick=()=>submit(s.code);
      panel.append(button);
    }
    for(const a of quests) {
      const button=node('button',tr('action_talk')+' · '+a.npc_name+' · '+a.title);
      button.onclick=()=>open(a);
      panel.append(button);
    }
  };
}
