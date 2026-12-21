import { assetJSON, optionalAssets } from '../optional.js?v=32';

const rate = 30;
const normalize = text => text.trim().normalize('NFC').replaceAll('’',"'").replace(/\s+/gu,' ');
const tones = {elder_bellkeeper:196, bridge_keeper:174.61, bellkeeper:174.61, tide_cantor:329.63,
  root_warden:220, ferrymaster:246.94, grove_archivist:261.63, tailor:293.66};
let catalog;

export function voiceCatalog(data) {
  const actors = new Map(), phrases = new Map(), files = new Map();
  for (const [voice, speaker] of Object.entries(data)) {
    const lines = new Map();
    for (const [name, entry] of Object.entries(speaker.lines ?? {})) {
      const {file,visemes,fps,text,sha256,samples,duration_ms:ms,rate:hz,v} = entry;
      if (v !== 1 || fps !== rate || hz !== 48000 || !Number.isInteger(samples)
        || !Number.isInteger(ms) || ms < 80 || ms > 60000 || Math.abs(ms - samples * 1000 / hz) > 1
        || !Array.isArray(visemes) || visemes.length !== Math.ceil(samples * fps / hz)
        || visemes[0] !== 0 || visemes.at(-1) !== 0
        || !visemes.every(n=>Number.isInteger(n) && n>=0 && n<=15)
        || !/^voices\/[a-z0-9_]+\.m4a$/.test(file) || !/^[0-9a-f]{64}$/.test(sha256)
        || typeof text !== 'string' || !text.trim()) continue;
      const line = files.get(file) ?? {file,sha256,text:normalize(text),duration:samples/hz,track:Uint8Array.from(visemes)};
      if (line.sha256 !== sha256 || line.text !== normalize(text)) continue;
      files.set(file,line);
      phrases.set(line.text,line);
      lines.set(name,line);
    }
    actors.set(voice,{lines,greeting:lines.get(speaker.default_greeting)});
  }
  return {actors,phrases,files};
}

export function matchLine(table, voice, text, greeting = false) {
  const actor = table?.actors.get(voice), phrase = normalize(text);
  // Some quests are exchanges between two speakers. Use the actual words
  // when the quest's default voice belongs to the other speaker.
  for (const line of actor?.lines.values() ?? []) if (line.text === phrase) return line;
  const exact = table?.phrases.get(phrase);
  if (exact) return exact;
  if (greeting && actor?.greeting && phrase.startsWith(actor.greeting.text)) return actor.greeting;
}

export function visemeAt(line, seconds) {
  if (!Number.isFinite(seconds) || seconds<0 || seconds>=line.duration) return 0;
  const f = seconds * rate, i = Math.floor(f), a = line.track[i] ?? 0;
  return (a + ((line.track[i+1] ?? 0) - a) * (f - i)) / 15;
}

function synthetic(text) {
  const chars = Array.from(text);
  const frames = Math.min(900, Math.max(36, Math.ceil(chars.length * 1.86)));
  const track = new Uint8Array(frames);
  for (let i=1;i<frames-1;i++) {
    const symbol = chars[Math.floor(i * chars.length / frames)];
    if (!/[\p{L}\p{N}]/u.test(symbol ?? '')) continue;
    track[i] = Math.round(3 + 8 * Math.sin(i * .49) ** 2);
  }
  return {track,duration:frames/rate};
}

function duck({ctx,buses}, on) {
  for (const [bus,base,level] of [[buses.musicGain,.72,.631],[buses.ambienceGain,.66,.794]]) {
    const gain = bus.gain, t = ctx.currentTime;
    gain.cancelScheduledValues(t);
    gain.setValueAtTime(gain.value,t);
    gain.linearRampToValueAtTime(base * (on ? level : 1), t + (on ? .09 : .25));
  }
}

function chime({ctx}, destination, voice, start, line) {
  const notes = [];
  let previous = -18;
  for (let i=1;i<line.track.length && notes.length<10;i++) {
    if (i-previous < 18 || line.track[i] < 6) continue;
    const when = start + i/rate, root = (tones[voice] ?? 233.08)*[1,1.25,1.5,1.125][notes.length%4];
    const amp = ctx.createGain();
    amp.gain.setValueAtTime(0,when);
    amp.gain.linearRampToValueAtTime(.034,when+.019);
    amp.gain.exponentialRampToValueAtTime(.0001,when+.429);
    amp.connect(destination);
    for (const [ratio,weight] of [[1,1],[2.004,.325],[3.01,.138]]) {
      const note = ctx.createOscillator(), gain = ctx.createGain();
      note.frequency.value = root*ratio;
      gain.gain.value = weight;
      note.connect(gain);
      gain.connect(amp);
      note.start(when);
      note.stop(when+.44);
    }
    notes.push(amp);
    previous=i;
  }
}

async function decode(ctx, line, signal) {
  const list = await optionalAssets();
  if (signal.aborted || list && !list.voices.includes(line.file)) return;
  const r = await fetch('/assets/audio/'+line.file+'?v=32',{signal});
  if (!r.ok) return;
  const bytes = await r.arrayBuffer();
  if (signal.aborted || !bytes.byteLength || bytes.byteLength>2_000_000) return;
  if (globalThis.crypto?.subtle) {
    const hash = new Uint8Array(await crypto.subtle.digest('SHA-256',bytes));
    const hex = [...hash].map(n=>n.toString(16).padStart(2,'0')).join('');
    if (hex !== line.sha256) return;
  }
  if (signal.aborted) return;
  const buffer = await ctx.decodeAudioData(bytes);
  if (!signal.aborted && Math.abs(buffer.duration-line.duration) < .09) return buffer;
}

export function createVoices(game, audio) {
  const cache = new Map();
  let active;
  function pose(id, open) {
    if (id === 4 || (id>=20 && id<=22)) game.set_npc_mouth?.(id, open);
  }

  function release(job) {
    if (!job.mix) return;
    const mix = job.mix, {ctx} = mix, {gain,source,pan} = job;
    job.mix = undefined;
    // A context can be closed between frames, or a codec can reject start.
    // Always detach this line and leave unrelated sounds and input usable.
    try { gain.gain.setTargetAtTime(0,ctx.currentTime,.008); } catch {}
    try { source?.stop(ctx.currentTime+.035); } catch {}
    try { duck(mix,false); } catch {}
    setTimeout(()=>{
      try { gain.disconnect(); pan?.disconnect(); } catch {}
    },60);
  }

  function stop() {
    const old = active;
    if (!old) return;
    active = undefined;
    old.abort.abort();
    clearTimeout(old.timeout);
    release(old);
    try { pose(old.id,0); } catch { /* The owning camera also resets its jaw on close. */ }
  }

  function begin(job, mix, buffer) {
    if (active !== job || job.started !== undefined) return;
    clearTimeout(job.timeout);
    job.started = performance.now()/1000;
    job.mode = 'Captions';
    if (!mix || !audio?.speech()) return;
    const {ctx,buses} = mix;
    const start = ctx.currentTime + .04, gain = ctx.createGain();
    job.gain = gain;
    job.mix = mix;
    // The close-up places the mouth just left of center. Leave the field
    // camera and platforms without stereo panning centered.
    if (ctx.createStereoPanner && (job.id===4 || job.id>=20 && job.id<=22)
      && !globalThis.matchMedia?.('(prefers-reduced-motion: reduce)').matches) {
      job.pan = ctx.createStereoPanner();
      job.pan.pan.value = -.13;
      gain.connect(job.pan);
      job.pan.connect(buses.speechGain);
    } else gain.connect(buses.speechGain);
    if (buffer) {
      const source = ctx.createBufferSource();
      source.buffer = buffer;
      source.connect(gain);
      job.source = source;
      try {
        source.start(start);
        job.mode = 'Voice';
      } catch { job.source = undefined; }
    }
    if (!job.source) {
      chime(mix,gain,job.voice,start,job.line);
      job.mode = 'Chimes';
    }
    job.started = start;
    job.wall = performance.now()/1000 + .04;
    duck(mix,true);
  }

  function start(job,mix,buffer) {
    try { begin(job,mix,buffer); }
    catch {
      release(job);
      job.mode = 'Captions';
      job.started = performance.now()/1000;
      job.wall = undefined;
    }
  }

  async function prepare(job) {
    const table = await (catalog ??= assetJSON('audio/voices_meta.json').then(voiceCatalog)
      .catch(()=>{catalog=undefined;return null;}));
    if (active !== job || job.started !== undefined) return;
    const line = matchLine(table,job.voice,job.text,job.greeting);
    if (line) job.line = line;
    const mix = job.style === 'silent' ? null : audio?.speech();
    let buffer;
    if (mix && line && job.style === 'voice') {
      buffer = cache.get(line.file);
      if (!buffer) {
        buffer = await decode(mix.ctx,line,job.abort.signal).catch(()=>null);
        if (buffer && !job.abort.signal.aborted) {
          if (cache.size>=2) cache.delete(cache.keys().next().value);
          cache.set(line.file,buffer);
        }
      }
    }
    start(job,mix,buffer);
  }

  function fallback(job) {
    if (active !== job || job.started !== undefined) return;
    job.abort.abort();
    let mix;
    try { if (job.style!=='silent') mix = audio?.speech(); } catch {}
    start(job,mix);
  }

  function play({id,voice,text,greeting=false,style='voice'}) {
    stop();
    const job = {id,voice,text,greeting,style,line:synthetic(text),abort:new AbortController()};
    active = job;
    job.timeout = setTimeout(()=>fallback(job),1200);
    return prepare(job).catch(()=>fallback(job));
  }

  function frame() {
    const job = active;
    if (!job) return {done:true,open:0};
    if (job.started === undefined) return {done:false,open:0,mode:'Listening…'};
    const live = job.mix?.ctx.state === 'running';
    const elapsed = live ? job.mix.ctx.currentTime-job.started
      : performance.now()/1000 - (job.wall ?? job.started);
    const open = visemeAt(job.line,elapsed), done = elapsed >= job.line.duration;
    if (done) stop();
    else pose(job.id,open);
    return {done,open,mode:job.mode,elapsed,duration:job.line.duration};
  }
  return {play,frame,stop};
}
