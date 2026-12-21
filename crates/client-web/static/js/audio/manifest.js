const BUFFER_LIMIT = 32;

// Compression and sample-rate conversion can leave tiny nonzero endpoints
// in the rendered guard interval. Bring the last half millisecond to zero.
function closeSeam(buffer) {
  const size = Math.min(Math.round(buffer.sampleRate / 2000), buffer.length >> 1);
  for (let channel = 0; channel < buffer.numberOfChannels; channel++) {
    const data = buffer.getChannelData(channel);
    for (let i = 0; i < size; i++) {
      const weight = Math.sin(i / size * Math.PI / 2) ** 2;
      data[i] *= weight;
      data[data.length - 1 - i] *= weight;
    }
  }
}

export function createLibrary(baseUrl) {
  const root = baseUrl.replace(/\/+$/, '');
  const controller = new AbortController();
  const { signal } = controller;
  const buffers = new Map();
  const pending = new Map();
  let manifest;

  async function request(file) {
    const response = await fetch(root + '/' + file, { signal });
    if (!response.ok) throw new Error('Audio unavailable ' + file);
    return response;
  }

  async function readManifest() {
    const json = async file => (await request(file)).json();
    const [base, expansion] = await Promise.all([
      json('manifest.json'), json('audio_catalog_v2.json?v=30').catch(() => null)
    ]);
    const v2 = expansion?.version === 2 ? expansion : null;
    const clips = [...base.clips, ...v2?.clips ?? []];
    return { clips: new Map(clips.map(clip => [clip.id, clip])), zones: base.zones, v2 };
  }

  function catalog() {
    return manifest ??= readManifest().catch(() => null);
  }

  async function decode(ctx, id) {
    const clip = (await catalog())?.clips.get(id);
    if (!clip || signal.aborted) return null;
    const response = await request(clip.file);
    const buffer = await ctx.decodeAudioData(await response.arrayBuffer());
    if (signal.aborted) return null;
    if (clip.loop) closeSeam(buffer);
    const entry = { ...clip, buffer };
    if (buffers.size >= BUFFER_LIMIT) buffers.delete(buffers.keys().next().value);
    buffers.set(id, entry);
    return entry;
  }

  // Coalesce simultaneous voices, including two falls sharing one sample.
  async function load(ctx, id) {
    if (signal.aborted) return null;
    const entry = buffers.get(id);
    if (entry) {
      buffers.delete(id);
      buffers.set(id, entry);
      return entry;
    }
    if (!pending.has(id)) {
      const task = decode(ctx, id).catch(() => null).finally(() => pending.delete(id));
      pending.set(id, task);
    }
    return pending.get(id);
  }

  // The shared recording manifest still names the original island landmarks.
  const island = new Map([
    ['Dais breeze', [-64, 42]], ['Western brook lip', [-78.32, -4]],
    ['Southern cleft', [-34.54, 20.42]], ['Sun-Dew Brook', [-48, -4]],
    ['Sun-Dew Meadow', [-50, -46]], ['Tally Forge', [47, -45]], ['Cedar Jetty', [61, 48]]
  ]);
  async function emitters(zone) {
    if (signal.aborted) return [];
    const layout = (await catalog())?.zones?.[zone] ?? [];
    if (zone !== 'Dawnbreak') return layout;
    return layout.map(spec => {
      const anchor = island.get(spec.name);
      return anchor ? { ...spec, x: anchor[0], z: anchor[1] } : spec;
    });
  }

  function dispose() {
    controller.abort();
    pending.clear();
    buffers.clear();
    manifest = null;
  }

  return { catalog, load, emitters, dispose, cached: id => buffers.get(id) };
}
