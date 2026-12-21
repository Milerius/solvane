function gainNode(ctx, destination, level) {
  const node = ctx.createGain();
  node.gain.value = level;
  node.connect(destination);
  return node;
}

export function createBuses(ctx, level) {
  const masterGain = gainNode(ctx, ctx.destination, level);
  const musicGain = gainNode(ctx, masterGain, .72);
  const ambienceGain = gainNode(ctx, masterGain, .66);
  const sfxGain = gainNode(ctx, masterGain, .86);
  const speechGain = gainNode(ctx, masterGain, 1);
  return { masterGain, musicGain, ambienceGain, sfxGain, speechGain };
}

// Resume synchronously within the gesture, before any network or decode work.
export async function resumeAudio(ctx) {
  if (ctx.state !== 'running') await ctx.resume();
  return ctx.state === 'running';
}

function hold(param, now) {
  const value = param.value;
  param.cancelScheduledValues(now);
  param.setValueAtTime(value, now);
  return value;
}

// Piecewise ramps allow interrupted fades without overlapping AudioParam curves.
function fade(param, from, to, start, seconds) {
  param.cancelScheduledValues(start);
  param.setValueAtTime(Math.sin(from), start);
  for (let i = 1; i <= 64; i++) {
    const angle = from + (to - from) * i / 64;
    param.linearRampToValueAtTime(Math.sin(angle), start + seconds * i / 64);
  }
}

export function createDeck(ctx, library, musicGain) {
  const bed = gainNode(ctx, musicGain, 1);
  const slots = [0, 1].map(() => ({ node: gainNode(ctx, bed, 0), voice: null }));
  let requested = null;
  let revision = 0;
  let fanfare = null;
  let victoryToken = 0;
  let cleanup;

  function play(clip, destination, when) {
    const source = ctx.createBufferSource();
    source.buffer = clip.buffer;
    source.loop = clip.loop;
    const level = gainNode(ctx, destination, clip.gain);
    source.connect(level);
    source.onended = () => {
      source.disconnect();
      level.disconnect();
    };
    source.start(when);
    return { id: clip.id, source, level };
  }

  function retire(voice, now, seconds = .024) {
    if (!voice) return;
    hold(voice.level.gain, now);
    voice.level.gain.linearRampToValueAtTime(0, now + seconds);
    voice.source.stop(now + seconds);
  }

  // Keep the outgoing deck available for a reversal during the fade. Timers
  // only release silent nodes. The audio clock schedules all audible changes.
  function releaseAfter(slot, end) {
    const remaining = end - ctx.currentTime;
    if (remaining > 0) {
      cleanup = setTimeout(() => releaseAfter(slot, end), Math.max(50, remaining * 1000));
      return;
    }
    slot.voice?.source.stop();
    slot.voice = null;
  }

  function transition(clip, seconds) {
    clearTimeout(cleanup);
    const now = ctx.currentTime;
    const incoming = slots.find(slot => slot.voice?.id === clip.id)
      ?? slots.find(slot => !slot.voice)
      ?? (slots[0].node.gain.value < slots[1].node.gain.value ? slots[0] : slots[1]);
    const outgoing = slots.find(slot => slot !== incoming);
    if (incoming.voice?.id !== clip.id) {
      // Reclaim the quieter deck inside the transition's time budget.
      const start = incoming.voice ? now + .024 : now;
      retire(incoming.voice, now);
      incoming.voice = play(clip, incoming.node, start);
    }
    const a = hold(incoming.node.gain, now);
    const b = hold(outgoing.node.gain, now);
    // At steady state these angles are complementary. Preserve the actual
    // levels even if combat interrupts the very first fade from silence.
    fade(incoming.node.gain, Math.asin(a), Math.PI / 2, now, seconds);
    if (outgoing.voice) {
      fade(outgoing.node.gain, Math.asin(b), 0, now, seconds);
      releaseAfter(outgoing, now + seconds);
    }
  }

  async function select(id) {
    if (id === requested) return;
    requested = id;
    const token = ++revision;
    if (!id) {
      clearTimeout(cleanup);
      for (const slot of slots) {
        retire(slot.voice, ctx.currentTime, .35);
        slot.voice = null;
        hold(slot.node.gain, ctx.currentTime);
        slot.node.gain.linearRampToValueAtTime(0, ctx.currentTime + .35);
      }
      return;
    }
    const clip = await library.load(ctx, id);
    if (revision !== token) return;
    if (!clip) {
      requested = null;
      return;
    }
    transition(clip, /combat|boss|crypt/.test(id) ? .55 : 1.8);
  }

  function cancelVictory() {
    victoryToken++;
    const now = ctx.currentTime;
    retire(fanfare, now, .095);
    fanfare = null;
    hold(bed.gain, now);
    bed.gain.linearRampToValueAtTime(1, now + .14);
  }

  async function victory() {
    cancelVictory();
    const token = victoryToken;
    const clip = await library.load(ctx, 'stinger_victory');
    if (!clip || token !== victoryToken) return;
    const now = ctx.currentTime;
    const end = now + clip.buffer.duration;
    hold(bed.gain, now);
    bed.gain.linearRampToValueAtTime(.21, now + .085);
    bed.gain.setValueAtTime(.21, end - 1.08);
    bed.gain.linearRampToValueAtTime(1, end + .16);
    fanfare = play(clip, musicGain, now);
  }

  function dispose() {
    revision++;
    victoryToken++;
    clearTimeout(cleanup);
    fanfare?.source.stop();
    for (const slot of slots) slot.voice?.source.stop();
    bed.disconnect();
  }

  return { select, victory, cancelVictory, dispose };
}
