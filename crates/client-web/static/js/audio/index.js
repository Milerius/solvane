import { createLibrary } from './manifest.js?v=32';
import { createBuses, createDeck, resumeAudio } from './deck.js?v=32';
import { createSpatial } from './spatial.js?v=32';
import { createFoley } from './foley.js?v=32';

export function musicId(catalog, zone, region, combat, dungeon) {
  if (!zone) return null;
  const chamber = combat && catalog?.dungeon_ids[dungeon];
  if (combat && !chamber) return 'music_combat_tactical';
  const place = zone === 'Dawnbreak' ? catalog?.space_ids[2] : catalog?.region_ids[region];
  return catalog?.music[chamber || place]?.id;
}

function zoneName(zone) {
  const id = zone?.audio_preset ?? zone?.local_map_id ?? zone?.id ?? zone?.space ?? zone;
  if (id === 2 || id === 'dawnbreak' || id === 'Dawnbreak') return 'Dawnbreak';
  if (id === 0 || id === 'continent' || id === 'exterior' || id === 'Exterior') return 'Exterior';
  if (id === 1 || id === 'shrine' || id === 'shrine_interior' || id === 'ShrineInterior') {
    return 'ShrineInterior';
  }
  return null;
}

function spawn(zone) {
  // Default views until the first live transform arrives, in metres and radians.
  return zone === 'Dawnbreak' ? [-63.75, 48.25, 37 * Math.PI / 180] : [0, 0, -Math.PI / 4];
}

export function createAudioEngine({ bus, baseUrl = '/assets/audio' } = {}) {
  const library = createLibrary(baseUrl);
  const cleanup = [];
  let ctx, buses, deck, spatial, foley;
  let disposed = false;
  let ready = false;
  let volume = .5;
  let muted = false;
  let zone = null;
  let combat = false;
  let listener = null;
  let dais = false, region = 0, dungeon = 0, catalog;

  function audible() {
    return ready && !disposed && !muted && volume > 0;
  }

  function score() {
    const id = musicId(catalog, zone, region, combat, dungeon);
    if (id) return id;
    if (combat) return 'music_combat_tactical';
    if (!zone) return null;
    if (zone !== 'Dawnbreak') return 'music_valdoria_theme';
    return dais ? 'music_dawnbreak_dais' : 'music_dawnbreak_explore';
  }

  function sync() {
    if (!audible()) return;
    void deck.select(score());
    void spatial.setZone(zone);
    spatial.setCombat(combat);
    if (listener) spatial.updateListener(...listener);
  }

  async function unlock() {
    if (disposed || muted || volume === 0) return false;
    if (ready && ctx.state === 'running') return true;
    const Context = globalThis.AudioContext ?? globalThis.webkitAudioContext;
    if (!Context) return false;
    try {
      ctx ??= new Context();
      if (!await resumeAudio(ctx) || disposed) return false;
      if (!buses) {
        buses = createBuses(ctx, muted ? 0 : volume);
        deck = createDeck(ctx, library, buses.musicGain);
        spatial = createSpatial(ctx, library, buses.ambienceGain);
        foley = createFoley(ctx, library, buses.sfxGain);
      }
      catalog = (await library.catalog())?.v2;
      if (disposed) return false;
      ready = true;
      sync();
      return true;
    } catch {
      // A refused resume must leave the next trusted gesture armed.
      return false;
    }
  }

  function applyLevel() {
    if (disposed) return;
    if (!buses) return;
    buses.masterGain.gain.setTargetAtTime(muted ? 0 : volume, ctx.currentTime, .018);
    if (audible()) sync();
    else {
      foley.stop();
      deck.cancelVictory();
    }
  }

  // Accept a normalized gain or the HUD's 0..100 scale.
  function setVolume(value) {
    const n = Number(value);
    if (!Number.isFinite(n)) return;
    volume = Math.max(0, Math.min(1, n > 1 ? n / 100 : n));
    applyLevel();
  }

  function setMuted(value) {
    muted = Boolean(value);
    applyLevel();
  }

  function setZone(value) {
    const next = zoneName(value);
    if (disposed || (zone === next && next !== null)) return;
    deck?.cancelVictory();
    if (!next) {
      zone = null;
      region = dungeon = 0;
      listener = null;
      combat = false;
      foley?.stop();
      void deck?.select(null);
      void spatial?.setZone(null);
      return;
    }
    if (zone || !listener) listener = spawn(next);
    zone = next;
    dais = zone === 'Dawnbreak' && Math.hypot(listener[0] + 64, listener[1] - 42) <= 8;
    sync();
  }

  function setCombat(inCombat, victory = false) {
    if (disposed || combat === Boolean(inCombat)) return;
    combat = Boolean(inCombat);
    if (!combat) dungeon = 0;
    if (!audible()) return;
    if (combat) deck.cancelVictory();
    else if (victory) void deck.victory();
    sync();
  }

  function updateListener(x, z, yawRad = 0) {
    if (disposed || !Number.isFinite(x) || !Number.isFinite(z) || !Number.isFinite(yawRad)) return;
    if (listener && x === listener[0] && z === listener[1] && yawRad === listener[2]) return;
    listener = [x, z, yawRad];
    if (zone === 'Dawnbreak') {
      // Hysteresis across the stair lip keeps small position corrections quiet.
      const inside = Math.hypot(x + 64, z - 42) <= (dais ? 8.5 : 7.5);
      if (inside !== dais) {
        dais = inside;
        if (audible()) void deck.select(score());
      }
    }
    if (audible()) spatial.updateListener(x, z, yawRad);
  }

  function playStep(surface) {
    if (audible()) return foley.playStep(surface);
  }

  function playCue(id) {
    if (audible()) return foley.playCue(id);
  }

  function spell(cast, detail) {
    // The local bank is ready as soon as the gesture resumes the context,
    // even while the streaming music catalog is still in flight.
    if (!disposed && !muted && volume > 0) return foley?.spell(cast, detail);
  }

  function listen(target, event, fn, capture = true) {
    if (!target?.addEventListener) return;
    target.addEventListener(event, fn, capture);
    cleanup.push(() => target.removeEventListener(event, fn, capture));
  }

  // Inspect aria-pressed after the existing Rust and JS button handlers run.
  // Leave ownership of button state and localization with the HUD.
  const doc = globalThis.document;
  const slider = doc?.getElementById?.('volume');
  const sound = doc?.getElementById?.('sound');
  const frontSound = doc?.getElementById?.('front-sound');
  if (slider) setVolume(Number(slider.value) / 100);
  if (sound) setMuted(sound.getAttribute('aria-pressed') === 'false');
  listen(slider, 'input', () => {
    setVolume(Number(slider.value) / 100);
    setMuted(volume === 0);
    void unlock();
  });
  listen(doc, 'click', event => {
    const button = event.target.closest?.('#sound, #front-sound');
    if (!button || (button !== sound && button !== frontSound)) return;
    if (slider) setVolume(Number(slider.value) / 100);
    setMuted(button.getAttribute('aria-pressed') === 'false');
    void unlock();
  }, false);
  // The HUD temporarily clicks mute on logout and restores its preference before
  // entering the next character. No ZoneChanged event is emitted on logout.
  if (doc?.body && globalThis.MutationObserver) {
    const screens = new MutationObserver(() => {
      if (doc.body.dataset.screen !== 'world') setZone(null);
      else if (sound) setMuted(sound.getAttribute('aria-pressed') === 'false');
    });
    screens.observe(doc.body, { attributes: true, attributeFilter: ['data-screen'] });
    cleanup.push(() => screens.disconnect());
  }
  for (const event of ['pointerdown', 'keydown', 'touchend']) listen(globalThis, event, unlock);

  const events = {
    ZoneChanged: setZone,
    RegionChanged: id => { region = id; sync(); },
    ChamberChanged: id => { dungeon = id; sync(); },
    MonsterSound: cue => { if (audible()) void foley.monster(cue); },
    BattleStarted: () => setCombat(true),
    BattleEnded: result => setCombat(false, result === true || result?.victory === true),
    ListenerChanged: pos => updateListener(pos?.x, pos?.z, pos?.yawRad),
    Footstep: step => playStep(step?.surface ?? step),
    AudioCue: cue => playCue(cue?.id ?? cue),
    SpellCast: tint => spell(true, tint),
    SpellImpact: mask => spell(false, mask),
    QuestCompleted: () => playCue('quest_complete'),
  };
  if (bus) {
    for (const [type, handler] of Object.entries(events)) cleanup.push(bus.on(type, handler));
  }

  function dispose() {
    if (disposed) return;
    disposed = true;
    for (const off of cleanup) off?.();
    library.dispose();
    foley?.dispose();
    spatial?.dispose();
    deck?.dispose();
    buses?.masterGain.disconnect();
    if (ctx && ctx.state !== 'closed') void ctx.close().catch(() => {});
  }

  const speech = () => audible() && ctx.state === 'running' ? {ctx,buses} : null;
  return { unlock, speech, setVolume, setMuted, setZone, setCombat, updateListener, playStep, playCue, dispose };
}
