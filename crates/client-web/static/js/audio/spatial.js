const SMOOTH = .08;

export function attenuation(distance) {
  if (distance <= 3) return 1;
  if (distance >= 28) return 0;
  const u = (distance - 3) / 25;
  // Inverse square with a smooth zero-slope cutoff at the audible edge.
  return (1 - u * u) ** 2 / (1 + ((distance - 3) / 8) ** 2);
}

export function createSpatial(ctx, library, ambienceGain) {
  let listener = null;
  let zone = null;
  let revision = 0;
  let combat = false;
  let emitters = [];

  function silence(emitter) {
    emitter.active = false;
    const voice = emitter.voice;
    if (!voice) return;
    emitter.voice = null;
    const now = ctx.currentTime;
    voice.level.gain.setTargetAtTime(0, now, SMOOTH);
    voice.source.stop(now + .64);
  }

  function position(emitter, distance, dx, dz) {
    const { level, panner, gain } = emitter.voice;
    const now = ctx.currentTime;
    const target = gain * emitter.gain * attenuation(distance);
    const right = dx * listener.cos - dz * listener.sin;
    const pan = Math.max(-.75, Math.min(.75, right / Math.max(distance, 1)));
    level.gain.setTargetAtTime(target, now, SMOOTH);
    panner.pan.setTargetAtTime(pan, now, SMOOTH);
  }

  async function start(emitter) {
    emitter.loading = true;
    const clip = await library.load(ctx, emitter.id);
    emitter.loading = false;
    if (!emitter.active || !clip) return;
    const source = ctx.createBufferSource();
    const panner = ctx.createStereoPanner();
    const level = ctx.createGain();
    level.gain.value = 0;
    source.buffer = clip.buffer;
    source.loop = true;
    source.connect(panner);
    panner.connect(level);
    level.connect(ambienceGain);
    source.onended = () => {
      source.disconnect();
      panner.disconnect();
      level.disconnect();
    };
    // Offset duplicate emitters to avoid comb filtering at the midpoint.
    source.start(0, clip.buffer.duration * ((emitter.index * .38197) % 1));
    emitter.voice = { level, panner, source, gain: clip.gain };
    update(emitter);
  }

  function update(emitter) {
    if (!listener) return;
    const dx = emitter.x - listener.x;
    const dz = emitter.z - listener.z;
    const distance = Math.hypot(dx, dz);
    if (distance >= 28 || (combat && emitter.id === 'amb_forest_birds')) {
      silence(emitter);
      return;
    }
    if (emitter.voice) {
      position(emitter, distance, dx, dz);
    } else if (!emitter.active) {
      emitter.active = true;
      if (!emitter.loading) void start(emitter);
    }
  }

  function updateListener(x, z, yaw) {
    if (listener?.x === x && listener.z === z && listener.yaw === yaw) return;
    listener = { x, z, yaw, cos: Math.cos(yaw), sin: Math.sin(yaw) };
    emitters.forEach(update);
  }

  function setCombat(value) {
    if (combat === value) return;
    combat = value;
    emitters.forEach(update);
  }

  async function setZone(id) {
    if (zone === id) return;
    zone = id;
    const token = ++revision;
    // Drop old coordinates before the caller applies the new spawn transform.
    // The old sources keep fading while the new ones come up.
    emitters.forEach(silence);
    emitters = [];
    const layout = id ? await library.emitters(id) : [];
    if (token !== revision) return;
    emitters = layout.map((spec, index) => ({ ...spec, index }));
    emitters.forEach(update);
  }

  function dispose() {
    revision++;
    emitters.forEach(silence);
    emitters = [];
  }

  return { updateListener, setCombat, setZone, dispose };
}
