import { atelierWindows, blockingDialog } from './atelier_wm.js?v=32';
import { audioKind } from '../audio/foley.js?v=32';
import { encyclopedia } from './encyclopedia.js?v=32';
import { achievements } from './achievements.js?v=32';
import { prestige } from './prestige.js?v=32';
import { successChest } from './success_chest.js?v=32';
import { prestigePages } from './wardrobe.js?v=32';
import { heroPlates } from './nameplate.js?v=32';
import { peerPlates } from './peer_plates.js?v=32';
import { joinBubbles } from './join_bubbles.js?v=32';
import { library } from './library.js?v=32';
import { speechPlayer } from './speech.js?v=32';
import { environment } from './environment.js?v=32';
import { arrivalCamera, dialogueCamera } from './cinematics.js?v=32';
import { dungeonLobby } from './dungeon.js?v=32';
import { visualGear } from './wearables.js?v=32';
import { itemPreview } from './items.js?v=32';
import { artisan } from './workshop.js?v=32';
import { altarDrawer, battleRewards, characterRequests, sheetActions } from './character.js?v=32';
import { chronicles } from './codex.js?v=32';
import { questActions, questDialogue } from './dialogue.js?v=32';
import { equipmentSlots, heroSheet } from './inventory.js?v=32';
import { mountStables } from './stables.js?v=32';
import { bus, fighting, get, inWorld, ledgerDialogs, notice, sessionState, set, tr } from '../state.js?v=32';
import { deckBuilder } from './deck.js?v=32';
import { actQuests, itemsById, loadCatalog, loadQuests, request } from '../api.js?v=32';
import { closeMap, focusWorld } from './windows.js?v=32';

import { islandGlyphs, residentKeys, humanize } from './island.js?v=32';
import { createAtlas } from './atlas.js?v=32';

function worldHud(game,record,audio) {
  // These callbacks run during the WASM frame. Never borrow the game here.
  window.monsterSound=(kind,event)=>bus.emit('MonsterSound',{kind:audioKind(kind),event});
  window.worldSound=(type,detail)=>bus.emit(type,detail);
  window.worldListener=(x,z,yawRad)=>bus.emit('ListenerChanged',{x,z,yawRad});
  get('mmorpg-dock').addEventListener('click',event=>{
    if(event.target.closest('button[aria-controls]')) bus.emit('AudioCue','ui_parchment');
  });
  const requests=characterRequests(game,render,record), actions=sheetActions(game,requests);
  const store=prestige(game,requests), plates=heroPlates(game,store);
  const speech=speechPlayer(game,audio,requests.visit);
  const preview=itemPreview(game), focus=dialogueCamera(game,speech);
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
      if(id==='spells-modal') void deck();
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
        stables.show(false);
        preview.clear(get(id));
      }
      if(document.activeElement===document.body) focusWorld();
    }
  });
  const quests=chronicles(record,advance,game,atelier,goal=>atlas.locateQuest(goal)), equipment=equipmentSlots(actions.equip,preview,atelier,()=>stables.open());
  const stables=mountStables(game,actions.equip,atelier);
  const rewards=battleRewards(game,requests,record);
  const workshop=artisan(game,requests,record,preview);
  const story=questActions(game,{...requests,...rewards,record,workshop,focus,speech,accept:quests.accept});
  const atlas=createAtlas(game,story.travel,station=>{
    get('encyclopedia-modal').showModal();
    return guide(null,station);
  });
  const dungeon=dungeonLobby(game,requests,atlas);
  const glyphs=islandGlyphs(game);
  const peers=peerPlates(game,store), fights=joinBubbles(game);
  const deck=deckBuilder(requests,atelier,game);
  const sky=environment(game), arrival=arrivalCamera(game);
  let harvestCount=0, pendingVisit;
  function render() {
    if(!inWorld()) return;
    const hero=sessionState.character;
    game.wearables?.(visualGear(hero));
    heroSheet(hero,actions.allocate,actions.busy);
    equipment.render(hero);
    stables.render();
    store.sheet();
    plates.paint();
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
    store.enter();
    chest.enter();
    shelves.enter();
    plates.enter();
    rewards.resetRewards();
    actions.reset();
    equipment.reset();
    stables.show(false);
    sky.reset();
    arrival.enter();
    atlas.enter();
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
  const guide=encyclopedia(preview,atlas,store);
  const register=achievements(game,requests,openMonster,store), pages=prestigePages(store,register);
  const shelves=library(game,store,guide.target);
  function openSuccesses(page) {
    pages.open(page);
    return register();
  }
  const chest=successChest(store,()=>{
    get('achievements-modal').showModal();
    return openSuccesses(0);
  });
  function openMonster(monster) {
    get('achievements-modal').close();
    get('encyclopedia-modal').showModal();
    return guide(monster);
  }
  return {deck,atelier,sky,arrival,speech,accept:quests.accept,encyclopedia:guide,achievements:openSuccesses,prestige:store,chest,plates,peers,fights,library:shelves,
    inspect:openMonster,...requests,...rewards,dungeon,focus,preview,story,workshop,atlas,glyphs,stables,enter,render,record,ensureCatalog,talk:quests.talk,equipment,busy:actions.busy};
}
function worldOverlays(game,hud,chat) {
  const npc=get('npc-modal'), altar=get('altar-modal'), quest=get('quest-modal');
  const craft=altarDrawer(game,request,hud);
  const overlays=[npc,altar,quest,...ledgerDialogs()];
  let revision=0;
  for(const dialog of [npc,altar,quest]) {
    dialog.querySelector('button').onclick=()=>dialog.close();
    dialog.onclose=focusWorld;
    dialog.onkeydown=e=>e.stopPropagation();
  }
  function closeOverlays(reset=false) {
    revision++;
    hud.speech.stop();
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
        if(current!==revision || !inWorld() || !game.online() || blockingDialog() ||
          document.body.matches('.fitting,.combat')) return;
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
        set('npc-name',title);
        set('npc-region','Dawnbreak Isle');
        set('npc-dialogue',line);
        npc.showModal();
        hud.focus(id);
        hud.speech.line({site:id,voice:key,text:line,greeting:true});
        return;
      }
      set('npc-name','');
      set('npc-region','');
      set('npc-dialogue','…');
      npc.showModal();
      hud.focus(id);
      const guides=await request('lore');
      if(current!==revision || !npc.open) return;
      if(!inWorld() || !game.online() || fighting()) return npc.close();
      const guide=guides.find(g=>g.id===['Npc_Bellkeeper','Npc_Ferrymaster','Npc_GroveArchivist'][id]);
      set('npc-name',game.label(guide.name_key));
      set('npc-region',game.label('region_'+guide.region.toLowerCase()));
      set('npc-dialogue',guide.translations?.[get('language').value] || guide.dialogue);
      hud.speech.line({site:id,voice:['bellkeeper','ferrymaster','grove_archivist'][id],
        text:get('npc-dialogue').textContent,greeting:true});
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
