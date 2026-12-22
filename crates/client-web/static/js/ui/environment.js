import { publicData, timedRequest } from '../api.js?v=32';
import { bus, get, inWorld, node, regionNames } from '../state.js?v=32';

const POLL = 15_000, DAY_TICKS = 28_800, PERMILLE_MS = DAY_TICKS * 100 / 1000;
const effects = ['SunlitBreeze', 'PetalGusts', 'MorningMist', 'AlpineRain'];
const phases = ['Dawn', 'Morning', 'Noon', 'Sunset', 'Twilight', 'LanternNight'];
const wrap = n => ((n % 1000) + 1000) % 1000;
const human = s => s.replace(/([a-z])([A-Z])/g, '$1 $2');
const clamp = t => Math.max(0, Math.min(1, t));

export function readForecast(data, region) {
  const { day_phase_permille: day, lanterns_on: lamps, phase, sun_elevation_deg: elevation } = data;
  const { kind, intensity_permille: amount } = data.weather_by_zone?.[region] ?? {};
  const code = effects.indexOf(kind);
  if (!Number.isSafeInteger(data.tick) || data.tick < 0
    || !Number.isInteger(day) || day < 0 || day >= 1000 || typeof lamps !== 'boolean'
    || !phases.includes(phase) || !Number.isFinite(elevation) || Math.abs(elevation) > 90
    || code < 0 || !Number.isInteger(amount) || amount < 0 || amount > 1000
    || typeof data.override_active !== 'boolean') throw new Error('Invalid regional sky');
  // A weather-only preview leaves the world clock running. The response
  // carries one combined override flag and the unmodified room tick.
  const liveDay = Math.floor(data.tick % DAY_TICKS * 1000 / DAY_TICKS);
  const fixed = data.override_active && day !== liveDay;
  return { day, lamps, code, strength: amount / 1000, override: data.override_active, fixed,
    label: human(phase) + ' · ' + Math.round(elevation) + '° · ' + human(kind) };
}

// Interpolate over midnight on the short arc. A new phenomenon enters
// through clear air, so mist cannot instantly turn into full-strength rain.
export function sampleSky(from, to, elapsed) {
  const progress = clamp(elapsed / 1200);
  const k = progress * progress * (3 - 2 * progress);
  const day = wrap(from.day + k * (wrap(to.day - from.day + 500) - 500)
    + (to.fixed ? 0 : Math.min(POLL, Math.max(0, elapsed)) / PERMILLE_MS));
  const strength = from.code === to.code ? from.strength + (to.strength - from.strength) * k
    : k < .5 ? from.strength * (1 - 2 * k) : to.strength * (2 * k - 1);
  return { day, strength, code: k < .5 ? from.code : to.code, lamps: k < .5 ? from.lamps : to.lamps };
}

export function environment(game) {
  const line = get('forecast'), buttons = [];
  let region = 0, isle = false, snapshot, source, target, shown, start, lastZone, received;
  let revision = 0, next = 0, busy = false, disabled = false, connected = false;
  const zone = () => isle ? 'dawnbreak' : (regionNames[region] || regionNames[0]).toLowerCase();
  bus.on('RegionChanged', id => { region = id; });
  bus.on('ZoneChanged', key => { isle = key.local_map_id === 'dawnbreak'; });

  function controls(group, names, key) {
    for (const name of names) {
      const button = node('button', name);
      button.type = 'button';
      button.value = name.toLowerCase();
      button.onclick = () => change(name === 'Auto' ? { reset: true } : { [key]: button.value });
      buttons.push(button);
      get(group).append(button);
    }
  }
  controls('sky-time', ['Dawn', 'Noon', 'Sunset', 'Night', 'Auto'], 'time');
  controls('sky-weather', ['Clear', 'Petals', 'Mist', 'Rain'], 'weather');

  function accept(data, time) {
    const key = zone(), forecast = readForecast(data, key);
    // Changing biome reuses this snapshot, not its original wall-clock instant.
    if (data !== snapshot) received = time;
    else if (!forecast.fixed) forecast.day = wrap(forecast.day + Math.min(POLL,time-received) / PERMILLE_MS);
    snapshot = data;
    lastZone = key;
    bus.emit('GraphicsForecast',{zone:key,tick:data.tick,received,override:forecast.override});
    source = shown ?? forecast;
    target = forecast;
    start = time;
    const active = forecast.fixed && ['dawn','noon','sunset','night'][[90,470,680,930].indexOf(forecast.day)];
    const weather = ['clear','petals','mist','rain'][forecast.code];
    for (const button of buttons) {
      const selected = forecast.override ? [active, weather].includes(button.value) : button.value === 'auto';
      button.setAttribute('aria-pressed', String(selected));
    }
    line.textContent = forecast.label + (disabled ? ' · Read only' : forecast.override ? ' · Preview' : '');
  }

  async function poll(time) {
    const visit = ++revision;
    next = time + POLL;
    try {
      const data = await publicData('environment');
      if (visit === revision && inWorld()) accept(data, time);
    } catch {
      if (visit === revision) line.textContent = 'Weather unavailable · Retrying';
    }
  }

  async function change(body) {
    if (busy || disabled || !inWorld() || !game.online()) return;
    busy = true;
    const visit = ++revision;
    for (const button of buttons) button.disabled = true;
    try {
      const data = await timedRequest('dev/environment', 'POST', body);
      if (visit !== revision || !inWorld()) return;
      accept(data, performance.now());
      next = 0; // Re-read the shared sky immediately on the next live frame.
    } catch (error) {
      if (visit !== revision) return;
      disabled = error.status === 403;
      if (!disabled) next = 0;
      line.textContent = disabled ? 'This realm uses live weather only' : 'Preview failed · Try again';
    } finally {
      if (visit === revision) {
        busy = false;
        for (const button of buttons) button.disabled = disabled;
      }
    }
  }

  function reset() {
    bus.emit('GraphicsForecast',null);
    ++revision;
    snapshot = target = shown = lastZone = undefined;
    connected = busy = false;
    next = 0;
    for (const button of buttons) button.disabled = disabled;
  }

  function frame(time) {
    if (!game.online()) {
      if (connected) reset();
      return;
    }
    connected = true;
    if (time >= next && !busy) void poll(time);
    if (!target) return;
    if (lastZone !== zone()) {
      try { accept(snapshot, time); }
      catch {
        // Keep the last good sky and refresh once if the snapshot lacks this zone.
        lastZone = zone();
        next = 0;
        line.textContent = 'Weather unavailable · Retrying';
      }
    }
    const value = sampleSky(source, target, time - start);
    if (shown && value.day === shown.day && value.code === shown.code
        && value.strength === shown.strength && value.lamps === shown.lamps) return;
    game.set_environment(value.day, value.code, value.strength, value.lamps);
    shown = value;
  }
  return { frame, reset };
}
