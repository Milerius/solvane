import { atelierWindows, blockingDialog } from './atelier_wm.js?v=30';
import { audioKind } from '../audio/foley.js?v=30';
import { encyclopedia } from './encyclopedia.js?v=30';
import { achievements } from './achievements.js?v=30';
import { dialogueCamera } from './cinematics.js?v=30';
import { dungeonLobby } from './dungeon.js?v=30';
import { visualGear } from './wearables.js?v=30';
import { itemPreview } from './items.js?v=30';
import { artisan } from './workshop.js?v=30';
import { altarDrawer, battleRewards, characterRequests, sheetActions } from './character.js?v=30';
import { chronicles } from './codex.js?v=30';
import { questActions, questDialogue } from './dialogue.js?v=30';
import { equipmentSlots, heroSheet } from './inventory.js?v=30';
import { bus, fighting, get, inWorld, notice, sessionState, tr } from '../state.js?v=30';
import { deckBuilder } from './deck.js?v=30';
import { actQuests, itemsById, loadCatalog, loadQuests, request } from '../api.js?v=30';
import { closeMap, focusWorld } from './windows.js?v=30';

import { islandGlyphs, residentKeys, humanize } from './island.js?v=30';
import { createAtlas } from './atlas.js?v=30';

function worldHud(game,record) {
  // Both callbacks run during the WASM frame. Subscribers only touch the mixer.
  window.monsterSound=(kind,event)=>bus.emit('MonsterSound',{kind:audioKind(kind),event});
  window.worldSound=(type,detail)=>bus.emit(type,detail);
  window.worldListener=(x,z,yawRad)=>bus.emit('ListenerChanged',{x,z,yawRad});
  get('mmorpg-dock').addEventListener('click',event=>{
    if(event.target.closest('button[aria-controls]')) bus.emit('AudioCue','ui_parchment');
  });
  const requests=characterRequests(game,render,record), actions=sheetActions(game,requests);
  const preview=itemPreview(game), focus=dialogueCamera(game);
  const atelier=atelierWindows({
    opened(id) {
      if(id==='characteristics') {
        get('level-toast').hidden=true;
        notice('stat-note');
      }
      if(id==='char-modal') {
        notice('equip-note');
        void workshop.sheet();
        equipment.resume();
      }
      if(id==='quests-modal') quests.paint();
      void ensureCatalog();
    },
    changed(id,visible) {
      if(id==='char-modal') {
        if(visible) equipment.resume();
        else preview.clear(get(id));
      }
    },
    closed(id) {
      if(id==='char-modal') {
        equipment.cancel();
        preview.clear(get(id));
      }
      if(document.activeElement===document.body) focusWorld();
    }
  });
  const quests=chronicles(record,advance,game,atelier,goal=>atlas.locateQuest(goal)), equipment=equipmentSlots(actions.equip,preview,atelier);
  const rewards=battleRewards(game,requests,record);
  const workshop=artisan(game,requests,record,preview);
  const story=questActions(game,{...requests,...rewards,record,workshop,focus});
  const atlas=createAtlas(game,story.travel);
  const dungeon=dungeonLobby(game,requests,atlas);
  const glyphs=islandGlyphs(game);
  const deck=deckBuilder(requests);
  let harvestCount=0, pendingVisit;
  function render() {
    if(!inWorld()) return;
    const hero=sessionState.character;
    game.wearables?.(visualGear(hero));
    heroSheet(hero,actions.allocate,actions.busy);
    equipment.render(hero);
    quests.paint();
    if(!fighting()) void deck();
  }
  async function advance(milestone_id,progress) {
    const visit=requests.visit();
    if(pendingVisit===visit) return;
    pendingVisit=visit;
    try { await requests.post('milestone',{milestone_id,progress}); }
    catch { if(inWorld() && visit===requests.visit()) game.notify('network_error'); }
    finally { if(pendingVisit===visit) pendingVisit=undefined; }
  }
  const gathered=()=>['herbs','pearls','shards'].reduce((sum,id)=>sum+Number(get(id).textContent),0);
  new MutationObserver(()=>{
    const previous=harvestCount;
    harvestCount=gathered();
    if(inWorld() && harvestCount>previous) {
      if(get('char-modal').open) void workshop.sheet();
      void requests.refresh().catch(error=>console.warn('Harvest refresh failed',error));
    }
  }).observe(get('harvest-counts'),{subtree:true,childList:true,characterData:true});
  async function ensureCatalog() {
    if(itemsById.size) return;
    const visit=requests.visit();
    try {
      await loadCatalog();
      if(visit===requests.visit() && inWorld()) render();
    } catch { if(visit===requests.visit() && inWorld()) game.notify('network_error'); }
  }
  function enter() {
    requests.enter();
    rewards.resetRewards();
    actions.reset();
    equipment.reset();
    quests.enter();
    story.enter();
    harvestCount=gathered();
    atelier.enter();
    record([tr('realm_enter'),get('current-realm').textContent,sessionState.character.name].join(' · '));
    notice('equip-note');
    notice('stat-note');
    render();
    void ensureCatalog();
  }
  get('language').addEventListener('change',render);
  return {deck,atelier,encyclopedia:encyclopedia(preview,atlas),achievements:achievements(game,requests),
    ...requests,...rewards,dungeon,focus,preview,story,workshop,atlas,glyphs,enter,render,record,ensureCatalog,talk:quests.talk,equipment,busy:actions.busy};
}
function worldOverlays(game,hud,chat) {
  const npc=get('npc-modal'), altar=get('altar-modal'), quest=get('quest-modal');
  const craft=altarDrawer(game,request,hud);
  const overlays=[npc,altar,quest,...document.querySelectorAll('dialog.ledger')];
  let revision=0;
  for(const dialog of [npc,altar,quest]) {
    dialog.querySelector('button').onclick=()=>dialog.close();
    dialog.onclose=focusWorld;
    dialog.onkeydown=e=>e.stopPropagation();
  }
  function closeOverlays(reset=false) {
    revision++;
    if(reset) chat.close(true);
    closeMap();
    if(reset || fighting()) hud.preview.clear(get('char-modal'));
    hud.preview.clear(get('workshop-modal'));
    hud.preview.clear(get('encyclopedia-modal'));
    for(const dialog of overlays) if(dialog.open) dialog.close();
  }
  // The input listener is still borrowing the Rust world during this callback.
  window.openWorldSite=(id,loreOnly=false)=>queueMicrotask(async()=>{
    if(!inWorld() || document.body.matches('.fitting,.combat') || !game.online() || blockingDialog()) return;
    closeOverlays();
    const current=++revision;
    bus.emit('AudioCue','ui_parchment');
    try {
      if(id===3) return await craft();
      if(id===19) return await hud.dungeon(16);
      if(!loreOnly) {
        if(!actQuests.length) await loadQuests();
        if(current!==revision || !inWorld() || !game.online()) return;
        if(questDialogue(hud,id)) return;
      }
      if(id>=9){
        const key=residentKeys[id-8];
        const talks={
          tailor:['Forge Artisan','I weave windwood into lamp wicks. Bring some to the frame beside the forge.'],
          crypt_keeper:['Cloister Archivist','Three rooms lie past the gate. Watch the floor and step clear of the stripes before your turn ends.'],
          merchant:['Harbor Master','Press skyfin oil at the fishing table. The Dawn-Skiff leaves from the southern pier.']
        };
        const errands=actQuests.filter(q=>q.optional && q.chapter===0).map(q=>q.npc_name+' · '+q.title);
        const [title,line]=talks[key]??[key?humanize(key):'Quest Board',errands.join(' • ')];
        get('npc-name').textContent=title;
        get('npc-region').textContent='Dawnbreak Isle';
        get('npc-dialogue').textContent=line;
        npc.showModal();
        hud.focus(id);
        return;
      }
      get('npc-name').textContent='';
      get('npc-region').textContent='';
      get('npc-dialogue').textContent='…';
      npc.showModal();
      hud.focus(id);
      const guides=await request('lore');
      if(current!==revision || !npc.open) return;
      const guide=guides.find(g=>g.id===['Npc_Bellkeeper','Npc_Ferrymaster','Npc_GroveArchivist'][id]);
      get('npc-name').textContent=game.label(guide.name_key);
      get('npc-region').textContent=game.label('region_'+guide.region.toLowerCase());
      get('npc-dialogue').textContent=guide.translations?.[get('language').value] || guide.dialogue;
      hud.record(tr('action_talk')+' · '+game.label(guide.name_key));
      hud.talk(id);
    } catch {
      if(current===revision) {
        closeOverlays();
        game.notify('accounts_unavailable');
      }
    }
  });
  return closeOverlays;
}

export { worldHud, worldOverlays };
