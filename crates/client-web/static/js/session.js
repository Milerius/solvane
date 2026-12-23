import { chatPanel } from './ui/chat.js?v=32';
import { connectWorld, request } from './api.js?v=32';
import { worldHud, worldOverlays } from './ui/hud.js?v=32';
import { fitting } from './ui/fitting.js?v=32';
import { crowdHud, worldWindows } from './ui/windows.js?v=32';
import { combatHud } from './ui/combat.js?v=32';
import { get, inWorld, openDialogs, sessionState } from './state.js?v=32';
import { heroLook } from './ui/catalog.js?v=32';
import { gearOf } from './ui/inventory.js?v=32';
import { loadIsland } from './assets.js?v=32';
import { leaveStage } from './ui/studio.js?v=32';
import { followTerrain, loadTerrain } from './terrain.js?v=32';

function worldSession(game,loadRig,settings,audio) {
  const chat=chatPanel(game,request), hud=worldHud(game,chat.record,audio);
  const closeOverlays=worldOverlays(game,hud,chat);
  const closeFitting=fitting(game,loadRig,closeOverlays,hud);
  worldWindows(game,closeOverlays,closeFitting,hud);
  const updateCombat=combatHud(game,closeOverlays,hud,chat);
  const updateCrowd=crowdHud(game);
  const canvas=get('world-canvas');
  function join(char) {
    window.connectWorld=connectWorld;
    try { game.enter_world(char.name,heroLook(char),new Uint8Array(gearOf(char))); }
    finally { delete window.connectWorld; }
  }
  function renew(revoked) {
    let connected=true;
    if(revoked) {
      // The old bearer was explicitly revoked. Replace just the socket and
      // prediction, keeping dialogs, quest navigation and the frame loop alive.
      try { join(sessionState.character); }
      catch { connected=false; }
    }
    hud.render();
    return connected;
  }
  async function enter() {
    const char=sessionState.character;
    const look=heroLook(char), gear=new Uint8Array(gearOf(char));
    if(!await loadRig(look[0])) throw 'stream_error';
    if(!char.milestones.dawnbreak_board_skiff && !char.milestones.battle_wins) {
      try { await Promise.all([loadIsland(game),loadTerrain(game.constructor,2)]); }
      catch { throw 'stream_error'; }
    }
    leaveStage(game);
    try { join(char); }
    catch(error) {
      game.leave_world();
      game.set_studio(true,look,gear,-0.25,0);
      throw error;
    }
    document.body.dataset.screen='world';
    settings.enter();
    hud.enter();
    chat.enter();
    updateCombat(true);
    canvas.tabIndex=0;
    canvas.focus();
  }
  function leave() {
    for(const dialog of openDialogs({includeAtelier:true})) dialog.close();
    if(!inWorld()) {
      if(document.body.matches('[data-screen="chars"],[data-screen="studio"]')) leaveStage(game);
      return;
    }
    hud.arrival.stop();
    hud.sky.reset();
    closeFitting();
    closeOverlays(true);
    settings.leave();
    game.leave_world();
    canvas.tabIndex=-1;
    updateCombat(true);
  }
  startFrames(game,hud,updateCombat,updateCrowd);
  return {enter,leave,renew};
}

// game.frame also drives the world Ping. Keep each display callback independent.
export function startFrames(game,hud,updateCombat,updateCrowd) {
  const reported=new Set();
  function run(name,callback,time) {
    try { callback(time); }
    catch(error) {
      if(reported.has(name)) return;
      reported.add(name);
      console.error('World frame · '+name,error);
    }
  }
  const render=time=>game.frame(time);
  const preview=time=>hud.preview.frame(time);
  const story=()=>hud.story.frame();
  const glyphs=()=>hud.glyphs();
  const terrain=followTerrain(game);
  function frame(time) {
    requestAnimationFrame(frame);
    if(inWorld()) {
      if(hud.speech) {
        run('voice',hud.speech.frame,time);
        run('captions',hud.speech.captions,time);
      }
      if(hud.sky) run('sky',hud.sky.frame,time);
      if(hud.arrival) run('arrival',hud.arrival.frame,time);
    }
    run('engine',render,time);
    run('terrain',terrain,time);
    if(inWorld()) {
      run('preview',preview,time);
      run('story',story);
      if(hud.atlas?.frame) run('atlas',hud.atlas.frame,time);
      if(hud.deck?.frame) run('rehearsal',hud.deck.frame,time);
      run('glyphs',glyphs);
      if(hud.stables) run('stables',hud.stables.frame,time);
      if(hud.chest) run('chest',hud.chest.frame);
      if(hud.plates) run('nameplate',hud.plates.frame);
      if(hud.peers) run('peers',hud.peers);
      if(hud.fights) run('fights',hud.fights);
      if(hud.library) run('library',hud.library.frame,time);
      run('combat',updateCombat);
    }
    run('crowd',updateCrowd,time);
  }
  requestAnimationFrame(frame);
}

export { worldSession };
