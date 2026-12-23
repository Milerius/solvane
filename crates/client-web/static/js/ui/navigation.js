import { blockingDialog } from './atelier_wm.js?v=32';
import { loadIslandMeta, stands, storySteps, workshops } from '../api.js?v=32';
import { bus, fighting, get, inWorld, sessionState } from '../state.js?v=32';
import { available, harvestStop, humanize } from './island.js?v=32';
import { crossingLost } from './mainland.js?v=32';

// The step catalog supplies all interaction stands. Only travel links and patrol
// objectives have no story step, since the room records their evidence itself.
// The catalog also sends the travel stands, so a new mainland needs no edit here.
const waypoint=(name,x,z)=>({name,x,z});
const stand=(name,p,door=false)=>({...waypoint(name,p?.x_mm/1000,p?.z_mm/1000),door});
const bridge=()=>stand('Dawn-Skiff · Valdoria bridge',stands.bridge,true);
// The table blocks its own center. This is open floor on its near side.
const table=[.25,1.75];
const exit={...waypoint('Exit the shrine',0,9.75),door:true};
const packs={ring:6,echo_wisp:7,span_patrol_won:1,tide_patrol_won:3,root_patrol_won:4};
export const objectiveMarker=site=>Object.hasOwn(packs,site)?'monster-'+packs[site]:'npc-'+site;
const missing=(q,m)=>q.evidence?.find(([key,n])=>(m[key]??0)<n)?.[0];

export function nextSite(q,hero,site) {
  const m=hero.milestones, key=missing(q,m);
  const station=workshops.find(w=>w.milestone_id===key);
  if(station) return station.key;
  if(key==='dawnbreak_echo_wisp') return 'echo_wisp';
  if(!q.chapter) return site;
  if(key==='span_patch_count' && !m.span_patch_accepted) return 'span_patch_accepted';
  if(key==='span_patch_shape') return 'span_patch_round';
  if(key==='span_place_mask') return ['span_place_left','span_place_right','span_place_glove']
    .find((_,i)=>!(m.span_place_mask & (1<<i)));
  if(key==='root_span_crossed' && (!m.root_span_south || crossingLost(m))) return 'root_span_south';
  if(key) return key;
  // Turn in at an acknowledged stand. The Keeper also collects both errands.
  if(site==='bellkeeper') return 'span_map_talk';
  return q.evidence?.at(-1)?.[0] ?? site;
}

function islandPoint(meta,site,hero) {
  const harvest=harvestStop(meta,site,hero);
  if(harvest) return {name:'Gather '+humanize(harvest.resource),...harvest.stand};
  if(site==='dawn_skiff') return {name:'Dawn-Skiff · Sky Pier',...meta.dawn_skiff_pier.stand};
  const key=({tally_forge:'tally_bowl',ring:'hollow_echo',silent_crypt:'crypt_gate'})[site] ?? site;
  const target=[...meta.npcs,...meta.workshops,...meta.fixtures,...meta.monster_patrol_anchors].find(n=>n.key===key);
  if(target) return {name:humanize(key),...target.stand};
}

export async function destination(game,q,site,hero) {
  const space=game.space();
  const island=q.chapter===0;
  if(space===2 && !island) return islandPoint(await loadIslandMeta(),'dawn_skiff',hero);
  const step=storySteps.find(s=>s.key===site);
  if(space===1 && step?.space_id!==1) return exit;
  if(space!==2 && island) return bridge();
  if(space===0 && step?.space_id===1) return stand('Enter the shrine · inspect the map',stands.shrine_door,true);
  if(site in packs) {
    const [x,z]=game.patrol_position?.(packs[site]) ?? [];
    if(x!=null) return waypoint('Pack · '+game.patrol_info(packs[site]).split('\n')[0],x,z);
  }
  if(island) return islandPoint(await loadIslandMeta(),site,hero);
  if(step?.space_id===1) return waypoint('Guild Shrine Map Table',...table);
  if(step) return stand(humanize(site),step);
  if(site==='tide_cove_boarded' || site==='tide_quay_arrived') return stand('Board at Aethelwood · sail to Solmere',stands.cove);
  if(site==='span_patch_count') {
    // A picked patch takes a while to regrow. Point at one that is ready.
    const [x,z]=game.herb_position?.() ?? [], herbs=stands.herbs ?? [];
    return x!=null ? waypoint('Gather Ley Herb',x,z)
      : stand('Gather Ley Herb',herbs[hero.milestones.span_patch_count ?? 0] ?? herbs[0]);
  }
  if(q.id==='Q3.1') return stand('Valdoria Waystone · Belfry hatch',stands.hatch);
}

export function questNavigation(game,locate) {
  let revision=0, trip;
  const note=get('navigation-note');
  function reset() {
    revision++;
    trip=undefined;
    note.hidden=true;
  }
  async function visit(q,site,walk) {
    trip=undefined;
    const ticket=++revision,hero=sessionState.character,space=game.space();
    const current=()=>ticket===revision && inWorld() && hero===sessionState.character && available(q,hero) &&
      !fighting() && !document.body.matches('.fitting,.walking') && get('combat-result').hidden &&
      game.space()===space && !blockingDialog();
    if(!current()) return;
    let goal;
    try { goal=await destination(game,q,site,hero); }
    catch { goal=undefined; }
    if(!current()) return;
    let ok=false;
    if(goal && Number.isFinite(goal.x) && Number.isFinite(goal.z)) {
      try {
        if(walk) {
          ok=game.online() && game.walk_to_world(goal.x,goal.z);
          // A door or a pier is only half of the route.
          if(ok && (goal.door || space===2 && q.chapter>0)) trip=[q,site];
        }
        else { locate(goal); ok=true; }
      } catch { ok=false; }
    }
    note.hidden=false;
    note.textContent=ok?'◇ '+goal.name:goal?'Route unavailable here · '+goal.name:'Target unavailable. Try again shortly.';
    bus.emit('AudioCue',ok?'ui_bell_confirm':'ui_wood_deny');
  }
  bus.on('ZoneChanged',()=>{
    const rest=trip;
    reset();
    if(rest) void visit(...rest,true);
  });
  return {reset,visit};
}
