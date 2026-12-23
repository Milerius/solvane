// Synthesize once at unlock. Contacts schedule immutable mono buffers on the
// mixer's audio clock, independent of the catalog, decoder and network.
const rate = 24000;
const tau = 2 * Math.PI;
const tone = turns => Math.sin(tau * turns);
const decay = (x, speed) => Math.exp(-x * speed);
const rise = (x, seconds) => Math.min(1, x / seconds);

// Deterministic excitation with shared low, band and high frequency taps.
function sound(ctx, duration, level, voice) {
  const count = Math.ceil(rate * duration);
  const buffer = ctx.createBuffer(1, count, rate);
  const data = buffer.getChannelData(0);
  let seed = 7463 + count, wood = 0, air = 0, peak = .001;
  for (let i = 0; i < count; i++) {
    seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
    const white = seed / 2147483648 - 1;
    const t = i / rate;
    air += .62 * (white - air);
    wood += .086 * (air - wood);
    // Three quiet early reflections give the transient a short room tail.
    const room = (i >= 367 ? .19 * data[i - 367] : 0) - (i >= 733 ? .14 * data[i - 733] : 0)
      + (i >= 1279 ? .09 * data[i - 1279] : 0);
    const value = voice(t, wood, air - wood, white - air) + room;
    // Close both ends, including the last sample, for click-free reuse.
    data[i] = value * rise(t, .0007) * rise((count - 1 - i) / rate, .019);
    peak = Math.max(peak, Math.abs(data[i]));
  }
  for (let i = 0; i < count; i++) data[i] *= .94 / peak;
  return {buffer, gain:level};
}

function brass(t, low, band, hiss) {
  const phase = 293.66 * t + .28 * (1 - decay(t, 125));
  const bell = tone(phase) + .56 * tone(phase * 2.003) + .37 * tone(phase * 3);
  const lip = tone(phase * 5.01) + .68 * tone(phase * 7.03) + 1.24 * band;
  const fire = (1.7 * low + band + .52 * hiss) * (.8 + .26 * tone(39 * t));
  const shine = .46 * tone(phase * 1.497) + .34 * tone(881.1 * t) + .22 * tone(phase * 4.03);
  const bloom = .53 * tone(.5 * phase) + .27 * tone(phase * 2.017);
  return (bell + bloom) * decay(t, 9.2) + lip * .68 * decay(t, 27) +
    shine * decay(t, 6.1) + fire * decay(t, 15);
}

const dropsAt = [0, .016, .038, .064, .101, .152];
function surf(t, low, band, hiss) {
  const foam = (2.1 * low + band + hiss * .73) * (1 + .31 * tone(18 * t)) * decay(t, 8);
  const basin = tone(116 * t + 1.41 * (1 - decay(t, 39))) * .69 * decay(t, 13);
  let drops = 0;
  for (let n = 0; n < dropsAt.length; n++) {
    const age = t - dropsAt[n];
    if (age < 0) break;
    const pitch = 463 + (n * 337) % 691;
    drops += tone(age * (pitch + 1330 * age)) * decay(age, 48) * rise(age, .002);
  }
  return basin + foam + .41 * drops;
}

// A swept resonant band follows the air column. Each buffer gets its own
// state, so overlapping casts share no filter history.
function wind(rising) {
  let band = 0, body = 0;
  return (t, low, air, hiss) => {
    const arc = Math.min(1, t / .22);
    const hz = rising ? 247 + 1410 * arc * arc : 370 + 1870 * decay(t, 14);
    const f = 2 * Math.sin(Math.PI * hz / rate);
    band += f * (air + low - body - .54 * band);
    body += f * band;
    if (rising) {
      const breath = 1.9 * band + .81 * low + .21 * air;
      return (breath + .12 * tone(124 * t + 261 * t * t)) * rise(t, .062) * decay(t, 12);
    }
    const drive = t * 38;
    const gust = (1.11 * low + .29 * air + band) * (.39 + 3.9 * drive * decay(drive, .82));
    const edge = (2.27 * hiss + air) * decay(t, 94);
    const fall = 116 * t + 22 * (1 - decay(t, 33));
    return (gust + .26 * tone(fall)) * decay(t, 8.6) + edge;
  };
}

const cracks = [0, .014, .053, .071, .122, .16];
function thorns(t, low, band, hiss) {
  let crack = 0;
  for (const delay of cracks) {
    const age = t - delay;
    if (age < 0) break;
    const grain = tone(age * (254 + delay * 1791)) + .68 * tone(age * (620 + delay * 947));
    crack += (grain * decay(age, 69) + (2.7 * band + 1.3 * hiss) * decay(age, 147)) *
      rise(age, .0005) * decay(delay, 9.3);
  }
  const trunk = tone(105 * t + .29 * (1 - decay(t, 96))) + 1.8 * low;
  return crack + trunk * decay(t, 15) + .28 * tone(200.9 * t) * decay(t, 31);
}

function chime(t, low, band, hiss) {
  const metal = tone(783.99 * t) + .64 * tone(1175.5 * t) + .43 * tone(2137 * t);
  return metal * decay(t, 6.7) + (.61 * tone(3350 * t) + hiss) * decay(t, 42);
}

const pitches = [329.63, 415.30, 493.88, 659.26];
function chord(t) {
  let notes = 0;
  for (let i = 0; i < pitches.length; i++) {
    const hz = pitches[i];
    const age = Math.max(0, t - i * .039);
    notes += (tone(hz * age) + .19 * tone(2.002 * hz * age)) * rise(age, .016) * decay(age, 5.3);
  }
  return notes;
}

function punch(t, low, band) {
  // The transient and descending body fill the first 55 ms of hit-stop.
  const body = tone(52 * t + 3.8 * (1 - decay(t, 37)));
  const thud = tone(105 * t + 1.6 * (1 - decay(t, 65)));
  return (body + low * .84) * decay(t, 12) + .49 * thud * decay(t, 23) + band * decay(t, 103);
}

export function forgeSpells(ctx) {
  const clip = (seconds, level, fn) => sound(ctx, seconds, level, fn);
  return {
    solar:clip(.52, .32, brass), tide:clip(.49, .37, surf),
    gale:clip(.37, .41, wind(false)), root:clip(.4, .39, thorns),
    guard:clip(.56, .26, chime), heal:clip(.74, .29, chord),
    heavy:clip(.36, .48, punch),
    blink:clip(.35, .23, (t, low, band) =>
      (tone(648 * t + 876 * t * t) + .41 * tone(963 * t + 1481 * t * t) +
       .91 * band + 2.7 * low) * decay(t, 12)),
    tap:clip(.15, .26, (t, low, band, hiss) =>
      (tone(94 * t + .84 * (1 - decay(t, 111))) + 1.51 * low + .42 * band) *
      decay(t, 31) + (band + hiss) * decay(t, 96)),
    cast:clip(.24, .24, wind(true))
  };
}

const elements = [null, 'solar', 'tide', 'gale', 'root'];

// Burst::chord carries a union of Impact bits 0..13, tint bits 14..18
// and one heavy bit. A cross gets one attack even if it hits five units.
export function spellNotes(bank, cast, mask, emit) {
  if (cast) {
    emit(bank.cast, [1, 1.18, .91, 1.32, .78][mask], mask ? .62 : 1);
    if (mask) emit(bank[elements[mask]], [1, 1.5, 1.37, 1.74, 1.25][mask], .51);
    return;
  }
  const notes = [];
  let total = 0;
  const add = (clip, rate = 1) => {
    notes.push([clip, rate]);
    total += clip.gain;
  };
  const has = bit => (mask & (1 << bit)) !== 0;
  const heavy = has(19) || has(2) || has(7);
  const hit = has(0) || has(1) || has(2) || has(7) || has(9);
  if (heavy) add(bank.heavy);
  if (has(3)) add(bank.guard);
  if (has(4)) add(bank.heal);
  if (has(5)) add(bank.blink);
  if (has(15) || has(10)) add(bank.solar, has(10) ? .82 : 1);
  if (has(16) || has(11)) add(bank.tide, has(11) ? 1.33 : 1);
  if (has(17) || has(6)) add(bank.gale);
  if (has(18) || has(12)) add(bank.root);
  if ((hit && !heavy) || has(13)) add(bank.tap, has(1) ? 1.13 : 1);
  // Keep the relative mix and the 0.94 sample ceiling even when multiple
  // receipts arrive together. Single strikes retain their authored gain.
  const scale = 1 / Math.max(1, total);
  for (const [clip, rate] of notes) emit(clip, rate, scale);
}
