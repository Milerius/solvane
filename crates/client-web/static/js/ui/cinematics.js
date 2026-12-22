import { bus, fighting, get, inWorld, node, sessionState } from '../state.js?v=32';

let timer;
export function skipIntro() {
  const bars=get('cinematic');
  if(bars.hidden) return false;
  clearTimeout(timer);
  bars.hidden=true;
  return true;
}

export function bossCamera(game) {
  const bars=get('cinematic');
  let previous, music;
  bars.onclick=skipIntro;
  return (turn,phase)=>{
    const mob=turn && game.encounter_id?.();
    const [room,boss]=turn && game.dungeon_stats?.() || [];
    const crown=mob===16 && (boss>0 || room===3);
    const crypt=(mob===14 || mob===15) && (room===3 || game.crypt_room?.()===3);
    const score=crown?16:(mob===14 || mob===15)?14:0;
    if(score!==music) bus.emit('ChamberChanged',music=score);
    const title=phase!==2 && (crown?'Bell-Archon':crypt?'Latchback':'');
    if(title===previous) return;
    previous=title;
    skipIntro();
    if(!title) return;
    bars.replaceChildren(node('small',crown?'Belfry · Spire Crown':'Silent Crypt · Final chamber'),
      node('strong',title),node('span','Skip  [Space / Esc]'));
    bars.hidden=false;
    timer=setTimeout(skipIntro,2500);
  };
}

export function dialogueCamera(game,speech) {
  const dialogs=[get('quest-modal'),get('npc-modal')];
  for(const dialog of dialogs) dialog.addEventListener('close',()=>{
    if(!dialogs.some(d=>d.open)) {
      try { game.focus_speaker?.(255); }
      finally { speech?.stop(); }
    }
  });
  return site=>game.focus_speaker?.(site);
}

// A cubic sweep from the blossom terraces past the windmill and west
// falls to the southern dais. The last arc hands off to the real hero pose,
// including the player's own orbit and zoom when replayed from elsewhere.
export function arrivalPose(ms) {
  const t = Math.min(1, Math.max(0, ms / 4000)), u = 1 - t;
  const curve = (a,b,c,d) => a*u*u*u + 3*b*u*u*t + 3*c*u*t*t + d*t*t*t;
  const finish = Math.max(0, (t - .52) / .48);
  const weight = 1 - finish ** 3 * (10 + finish * (6 * finish - 15));
  return [curve(-49,-62,-90,-64),curve(7,13,3,9),curve(-46,-12,14,48),
    curve(-2.08,-1.62,-1.08,.64),curve(.35,.39,.49,.616),curve(45,48,29,15.5),weight];
}

const seenArrivals = new Set();
export function arrivalCamera(game) {
  const layer = get('arrival-flight'), replay = get('replay-arrival');
  const reduce = () => globalThis.matchMedia?.('(prefers-reduced-motion: reduce)').matches;
  let active = false, started, first = false, key;
  function stop() {
    if (!active) return;
    active = false;
    bus.emit('GraphicsArrival',null);
    layer.hidden = true;
    document.body.classList.toggle('arriving', false);
    try { game.set_flyover(...arrivalPose(4000)); }
    catch (error) { console.warn('Camera release failed', error); }
  }
  function start() {
    if (!inWorld() || !game.online() || fighting() || game.local_map_id() !== 'dawnbreak'
      || typeof game.set_flyover !== 'function') return;
    get('system-modal').close();
    get('zone-arrival').hidden = true;
    document.body.classList.toggle('arriving', true);
    started = undefined;
    active = true;
    layer.hidden = false;
    seenArrivals.add(key);
    try { localStorage.setItem(key, '1'); } catch { /* Per-session fallback above. */ }
  }
  function enter() {
    stop();
    const hero = sessionState.character;
    key = 'solvane.arrival.' + hero.realm_id + '.' + hero.char_id;
    first = !hero.milestones.dawnbreak_board_skiff && !seenArrivals.has(key);
    try { first = first && !localStorage.getItem(key); } catch { /* Storage is optional. */ }
    replay.hidden = true;
  }
  bus.on('ZoneChanged', zone => {
    const isle = zone.local_map_id === 'dawnbreak';
    replay.hidden = !isle;
    if (!isle) stop();
    else if (first && !reduce()) start();
    first = false;
  });
  replay.onclick = start;
  layer.onclick = stop;
  document.addEventListener?.('visibilitychange', () => { if (document.hidden) stop(); });
  function frame(time) {
    if (!active) return;
    if (!game.online() || fighting() || document.body.classList.contains('fitting')
      || get('quest-modal').open || get('npc-modal').open || game.local_map_id() !== 'dawnbreak') return stop();
    started ??= time;
    const age = time - started;
    if (age >= 4000) return stop();
    try {
      const pose=arrivalPose(age);
      game.set_flyover(...pose);
      bus.emit('GraphicsArrival',pose);
    }
    catch (error) { stop(); throw error; }
  }
  return { enter, frame, stop, active: () => active };
}
