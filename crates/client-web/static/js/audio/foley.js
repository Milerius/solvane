const SURFACES = [null, 'grass', 'stone', 'wood', 'water', 'wood'];
const CUES = new Set([
  'ui_parchment', 'ui_bell_confirm', 'ui_wood_deny',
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
  const voices = new Set();
  let generation = 0;
  let stepNumber = 0;

  // Warm the four variants of each surface after the first trusted gesture.
  for (const kind of new Set(SURFACES.filter(Boolean))) {
    for (let i = 1; i <= 4; i++) void library.load(ctx, 'step_' + kind + '_' + i);
  }

  async function play(id, rate, step) {
    const ticket = generation;
    const clip = library.cached(id) ?? await library.load(ctx, id);
    if (!clip || ticket !== generation || (step && step !== stepNumber)) return;
    if (voices.size >= 16) return;
    const source = ctx.createBufferSource();
    const level = ctx.createGain();
    level.gain.value = clip.gain;
    source.buffer = clip.buffer;
    source.playbackRate.value = rate;
    source.connect(level);
    level.connect(sfxGain);
    source.onended = () => {
      voices.delete(source);
      source.disconnect();
      level.disconnect();
    };
    voices.add(source);
    source.start();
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
    if (CUES.has(id)) return play(id, 1);
  }

  function stop() {
    generation++;
    for (const voice of voices) voice.stop();
    voices.clear();
  }

  async function monster({kind, event}) {
    const ticket = generation;
    const id = monsterCue((await library.catalog())?.v2, kind, event);
    if (id && ticket === generation) return play(id, 1);
  }
  return { playStep, playCue, monster, stop };
}
