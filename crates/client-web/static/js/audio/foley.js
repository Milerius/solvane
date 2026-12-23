import { forgeSpells, spellNotes } from './elemental.js?v=32';

// Numeric payloads from audio.rs. Existing bus publishers can pass names.
const SURFACES = ['stone', 'grass', 'stone', 'wood', 'water', 'wood'];
const UI = ['ui_wood_deny', 'ui_parchment', 'ui_bell_confirm'];
const CUES = new Set([
  ...UI,
  'spell_cast', 'spell_impact', 'quest_complete',
]);

// Combat appended the Archon before the last two Belfry species. The
// audio index lists the same three in Sentinel, Echo, Archon order.
export const audioKind=kind=>({12:16,13:12,16:13})[kind] ?? kind;
export function monsterCue(catalog, kind, event) {
  const family = catalog?.mob_kind_ids[kind];
  const file = catalog?.monster_families[family]?.[['attack','hit','death'][event]];
  return file && catalog.clips.find(clip => clip.file === file)?.id;
}

export function createFoley(ctx, library, sfxGain) {
  const previous = new Map();
  const voices = new Map();
  let bank, disposed = false;
  // An older context can still play the recorded cues.
  if (ctx.createBuffer) {
    try { bank = forgeSpells(ctx); } catch { bank = null; }
  }
  let generation = 0;
  let stepNumber = 0;

  // Warm the four variants of each surface after the first trusted gesture.
  for (const kind of new Set(SURFACES)) {
    for (let i = 1; i <= 4; i++) void library.load(ctx, 'step_' + kind + '_' + i);
  }

  async function play(id, rate, step) {
    if (disposed) return;
    const ticket = generation;
    const clip = library.cached(id) ?? await library.load(ctx, id);
    if (!clip || ticket !== generation || (step && step !== stepNumber)) return;
    sound(clip, rate, 1, ctx.currentTime);
  }

  function sound(clip, rate, gain, when) {
    if (voices.size >= 16) return;
    const source = ctx.createBufferSource();
    const level = ctx.createGain();
    level.gain.value = clip.gain * gain;
    source.buffer = clip.buffer;
    source.playbackRate.value = rate;
    source.connect(level);
    level.connect(sfxGain);
    const release = () => {
      source.onended = null;
      voices.delete(source);
      source.disconnect();
      level.disconnect();
    };
    source.onended = release;
    voices.set(source, release);
    try { source.start(when); } catch { release(); }
  }

  function spell(cast, mask) {
    if (disposed || ctx.state !== 'running') return;
    if (mask === undefined || mask === '' || !bank) return playCue(cast ? 'spell_cast' : 'spell_impact');
    if (!Number.isInteger(mask) || mask < 0 || mask > (cast ? 4 : 0xfffff)) return;
    const when = ctx.currentTime;
    spellNotes(bank, cast, mask, (clip, rate = 1, gain = 1) => sound(clip, rate, gain, when));
  }

  function playStep(surface) {
    const kind = typeof surface === 'number' ? SURFACES[surface] : surface?.toLowerCase?.();
    const material = kind === 'bridge' ? 'wood' : kind;
    if (!material || !SURFACES.includes(material)) return;
    const last = previous.get(material);
    const variant = last ? (last + Math.floor(Math.random() * 3)) % 4 + 1
      : Math.floor(Math.random() * 4) + 1;
    previous.set(material, variant);
    return play('step_' + material + '_' + variant, .94 + Math.random() * .12, ++stepNumber);
  }

  function playCue(id) {
    if (typeof id === 'number') id = UI[id];
    if (CUES.has(id)) return play(id, 1);
  }

  function stop() {
    generation++;
    for (const [voice, release] of voices) {
      release();
      voice.stop();
    }
  }

  function dispose() {
    disposed = true;
    stop();
    bank = null;
  }

  async function monster({kind, event}) {
    if (disposed) return;
    const ticket = generation;
    const id = monsterCue((await library.catalog())?.v2, kind, event);
    if (id && ticket === generation) return play(id, 1);
  }
  return { playStep, playCue, monster, spell, stop, dispose };
}
