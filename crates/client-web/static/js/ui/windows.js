import { localizeAtelier } from './catalog.js?v=32';
import { blockingDialog } from './atelier_wm.js?v=32';
import { skipIntro } from './cinematics.js?v=32';
import { api } from '../api.js?v=32';
import { bus, fighting, get, inWorld, ledgerDialogs, notice, renderAccount, set, tr } from '../state.js?v=32';

let devToolsOpen=new URLSearchParams(location.search).get('dev')==='1';
function crowdHud(game) {
  const buttons=get('crowd-presets').querySelectorAll('button');
  async function load(count) {
    for(const button of buttons) button.disabled=true;
    try {
      const status=count===undefined ? await api('bots') : await api('bots','POST',{count});
      for(const button of buttons) button.setAttribute('aria-pressed',String(+button.value===status.count));
    } catch { game.notify('network_error'); }
    finally { for(const button of buttons) button.disabled=false; }
  }
  for(const button of buttons) button.onclick=()=>load(+button.value);
  let next=0, visibleLastFrame=false;
  return time=>{
    const visibleNow=devToolsOpen && inWorld() && !document.body.matches('.combat,.fitting');
    if(visibleNow!==visibleLastFrame) {
      visibleLastFrame=visibleNow;
      if(visibleNow && !buttons[0].disabled) void load();
    }
    if(!visibleNow && !get('system-modal').open) return;
    if(time<next) return;
    next=time+250;
    bus.emit('GraphicsFrame');
    if(!visibleNow) return;
    const [,,bytes,visible,online,micros]=game.telemetry();
    set('net-peers',visible+'/'+online);
    set('net-rate',(bytes/1000).toFixed(1));
    set('net-tick',(micros/1000).toFixed(1));
  };
}
function preferences(game,directory,localizeStage) {
  const language=get('front-language'), sound=get('front-sound'), hudSound=get('sound');
  let enabled=true;
  function paintSound() {
    const key=enabled?'audio_on':'audio_muted';
    sound.dataset.label=key;
    sound.title=tr(key);
    sound.setAttribute('aria-label',sound.title);
    sound.setAttribute('aria-pressed',String(enabled));
    hudSound.setAttribute('aria-pressed',String(enabled));
    set('sound-label',sound.title);
  }
  function localize() {
    // HUD localization also sets the document title to the current zone.
    document.title=tr('game_title');
    language.value=get('language').value;
    localizeAtelier();
    if(!inWorld()) paintSound();
    renderAccount();
    directory.render();
    localizeStage();
  }
  language.onchange=()=>{
    game.set_language(language.value);
    localize();
  };
  get('language').addEventListener('change',localize);
  function syncSound() {
    if(!inWorld()) return;
    enabled=hudSound.getAttribute('aria-pressed')==='true';
    paintSound();
  }
  hudSound.addEventListener('click',syncSound);
  get('volume').addEventListener('input',syncSound);
  sound.onclick=()=>{enabled=!enabled;paintSound()};
  localize();
  return {
    // Rust ignores audio events in backdrop mode. Keep it silent between
    // sessions and apply the chosen setting after enter_world renders the HUD.
    enter() {
      if(enabled!==(hudSound.getAttribute('aria-pressed')==='true')) hudSound.click();
    },
    leave() {
      const wasEnabled=hudSound.getAttribute('aria-pressed')==='true';
      if(wasEnabled) hudSound.click();
      enabled=wasEnabled;
      paintSound();
    }
  };
}
function focusWorld() {
  if(inWorld() && !blockingDialog() && get('fitting').hidden && get('combat-result').hidden) get('world-canvas').focus();
}
function diagnostics(open) {
  devToolsOpen=open;
  get('net-crowd').hidden=!open;
  get('dev-toggle').setAttribute('aria-pressed',String(open));
}
const mapOpen=()=>get('regions').getAttribute('aria-expanded')==='true';
function closeMap() {
  if(mapOpen()) get('close').click();
}
function worldWindows(game,closeOverlays,closeFitting,hud) {
  const menu=get('system-modal'), upgrade=get('upgrade-modal');
  const windows=ledgerDialogs();
  const shortcuts={KeyB:'encyclopedia-modal',KeyU:'achievements-modal',KeyC:'characteristics',KeyI:'char-modal',KeyK:'spells-modal',KeyJ:'quests-modal',KeyM:'map'};
  function toggle(id) {
    if(!inWorld() || document.body.classList.contains('fitting') || !get('combat-result').hidden) return;
    if(id!=='system-modal' && fighting()) return;
    if(upgrade.open || menu.inert || get('npc-modal').open || get('quest-modal').open || get('altar-modal').open || get('retreat-modal').open) return;
    const target=get(id), wasOpen=id==='map'?mapOpen():target.open;
    if(hud.atelier.has(id)) {
      if(blockingDialog()) return;
      closeMap();
      if(id==='spells-modal') return hud.atelier.toggleBook();
      return hud.atelier.open(id);
    }
    if(menu.open) menu.close();
    closeOverlays();
    if(wasOpen) return focusWorld();
    if(id==='map') return hud.atlas.open();
    if(id==='altar-modal') return window.openWorldSite(3);
    if(id==='system-modal') notice('system-note');
    target.showModal();
    target.scrollTop=0;
    if(id==='encyclopedia-modal') return hud.encyclopedia();
    if(id==='achievements-modal') return hud.achievements();
  }
  for(const dialog of windows) {
    dialog.querySelector('.panel-heading button[data-label="close"]').onclick=()=>dialog.close();
    dialog.onclose=()=>{
      if(document.activeElement===document.body) focusWorld();
    };
    dialog.onkeydown=e=>e.stopPropagation();
  }
  get('regions').onclick=get('map-view').onclick=()=>toggle('map');
  for(const button of document.querySelectorAll('#mmorpg-dock button,#shortcuts button,#portrait,#hero-name,#menu-btn,#layout-tools button[aria-controls]')) {
    button.onclick=()=>toggle(button.getAttribute('aria-controls'));
  }
  get('sprint').onclick=()=>get('gait').click();
  const syncGait=()=>{
    get('sprint').setAttribute('aria-pressed',get('gait').getAttribute('aria-pressed') || 'false');
    get('sprint').lastElementChild.textContent=get('gait-label').textContent;
  };
  new MutationObserver(syncGait).observe(get('gait'),{attributes:true,childList:true,subtree:true});
  syncGait();
  diagnostics(devToolsOpen);
  get('resume').onclick=()=>menu.close();
  get('dev-toggle').onclick=()=>{diagnostics(!devToolsOpen);menu.close()};
  menu.onclose=focusWorld;
  for(const dialog of [menu,upgrade]) {
    dialog.onkeydown=e=>e.stopPropagation();
    dialog.oncancel=e=>{if(dialog.inert) e.preventDefault()};
  }
  worldKeys(game,shortcuts,toggle,closeOverlays,closeFitting,hud);
}
function combatKey(game,e) {
  const match=/^(?:Digit|Numpad)([0-9])$/.exec(e.code);
  const slot=match?(Number(match[1])+9)%10:
    [...'1234567890',...'&é"\'(-è_çà'].indexOf(e.key)%10;
  const tactical=e.code==='KeyT' || e.key==='t' || e.key==='T';
  const space=e.code==='Space' || e.key===' ';
  if(slot<0 && !tactical && !space) return false;
  if(blockingDialog() || !get('combat-result').hidden) {
    e.stopImmediatePropagation();
    return true;
  }
  e.preventDefault();
  e.stopImmediatePropagation();
  if(e.repeat || e.altKey || e.ctrlKey || e.metaKey) return true;
  if(tactical) game.toggle_tactical_mode();
  else {
    const [,pending,turn,mine,,,phase,,,playing]=game.combat_stats();
    if(turn && !pending && !playing && (phase===1 && mine || phase===0 && space)) {
      game.combat_action(space?10:slot);
    }
  }
  return true;
}
function combatPointer(game,canvas) {
  canvas.addEventListener('pointerdown',e=>{
    if(!fighting() || (e.button!==0 && e.button!==2)) return;
    e.preventDefault();
    e.stopImmediatePropagation();
    if(!get('combat-result').hidden || blockingDialog()) return;
    canvas.focus();
    // A rejected cast consumes this press, even if the square is also walkable.
    if(e.button===2 || !game.combat_click(e.clientX,e.clientY)) game.cancel_selection();
  },true);
  canvas.addEventListener('contextmenu',e=>{
    if(fighting()) {
      e.preventDefault();
      game.cancel_selection();
    }
  },true);
}
function worldKeys(game,shortcuts,toggle,closeOverlays,closeFitting,hud) {
  const menu=get('system-modal'), upgrade=get('upgrade-modal'), retreat=get('retreat-modal');
  const editing='input,textarea,select,[contenteditable]:not([contenteditable=false])';
  combatPointer(game,get('world-canvas'));
  // Capture Escape before the window's WASM key listener, including IME and repeat events.
  window.addEventListener('keydown',e=>{
    if(!inWorld()) return;
    const escape=e.code==='Escape' || e.key==='Escape';
    if(!get('combat-result').hidden && (escape || e.key==='Enter' || e.code==='Enter' || e.code==='NumpadEnter')) {
      e.preventDefault();
      e.stopImmediatePropagation();
      if(!e.repeat && !e.isComposing) get('continue').click();
      return;
    }
    const account=get('privy-modal').open?get('privy-modal'):get('identity-modal');
    if(account.open) {
      e.stopImmediatePropagation();
      if(escape) {
        e.preventDefault();
        if(!account.inert && !e.isComposing && !e.repeat) account.close();
      }
      return;
    }
    if(hud.speech?.keyboard(e)) return;
    if(hud.arrival?.active()) {
      e.stopImmediatePropagation();
      e.preventDefault();
      if(!e.repeat && (escape || e.code==='Space' || e.key===' ')) hud.arrival.stop();
      return;
    }
    if((escape || e.code==='Space' || e.key===' ') && skipIntro()) {
      e.stopImmediatePropagation();
      e.preventDefault();
      return;
    }
    const text=e.target.matches?.(editing) || document.activeElement?.matches(editing);
    if(e.isComposing || (text && !escape && e.key!=='F3')) {
      e.stopImmediatePropagation();
      return;
    }
    if(fighting() && !escape && combatKey(game,e)) return;
    if(!fighting() && !blockingDialog() && !mapOpen() && (hud.story?.key?.(e) || hud.deck?.keyboard?.(e))) return;
    if(!fighting() && !blockingDialog() && hud.stables?.key(e)) return;
    const code=e.code || 'Key'+(e.key || '').toUpperCase(), id=shortcuts[code];
    if(id && (e.altKey || e.ctrlKey || e.metaKey)) return;
    if(code==='KeyC' && !get('combat-result').hidden && !get('level-toast').hidden) {
      e.preventDefault();
      e.stopImmediatePropagation();
      if(!e.repeat) get('open-stats').click();
      return;
    }
    if(id && (document.body.matches('.combat,.fitting') ||
      upgrade.open || get('npc-modal').open || get('quest-modal').open || get('altar-modal').open)) return;
    if(!escape && !id && e.key!=='F3') return;
    e.preventDefault();
    e.stopImmediatePropagation();
    if(e.repeat || (menu.inert && menu.open) || (upgrade.inert && upgrade.open)) return;
    if(!escape) return id?toggle(id):diagnostics(!devToolsOpen);
    if(retreat.open) return retreat.close();
    if(upgrade.open) return upgrade.close();
    if(menu.open) return menu.close();
    if(!get('fitting').hidden) return closeFitting();
    if(!blockingDialog() && hud.atlas?.escape?.()) return;
    if(blockingDialog() || mapOpen()) return closeOverlays();
    if(hud.atelier?.escape()) return;
    if(text) return focusWorld();
    if(fighting() && game.cancel_selection()) return;
    toggle('system-modal');
  },true);
}

export { closeMap, crowdHud, focusWorld, mapOpen, preferences, worldKeys, worldWindows };
