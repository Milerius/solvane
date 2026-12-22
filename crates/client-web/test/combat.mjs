import test from 'node:test';
import assert from 'node:assert/strict';
import { setImmediate as flush } from 'node:timers/promises';
import { fixture, hero, helm } from './fixture.mjs';

test('a terminal combat frame fetches loot once, preserves battle HP and opens C from the celebration', async () => {
  const { app, game, hud, get, replies, calls } = await fixture();
  let finished = true;
  Object.assign(game, {
    combat_stats: () => finished ? [3, 0, 3, 0, 4, 0, 2, 0, 0, 0, 1, 1, 45, 25, 0, 1, 5, 120, 35, 2, 8, 6] : [3, 0],
    combat_unit: id => id ? [] : [84, 172, 0, 0, 2, 4, 6, 1],
    combat_spell: () => [2, 0, 1, 3, 0, 25, 0, 0, 0, 0, 0],
    combat_name: () => 'Strike', combat_revision: () => 1,
    combat_action: action => { if (action === 12) finished = false; }
  });
  const frame = app.combatHud(game, () => get('char-modal').close(), hud, { combat() {} });
  replies.push({ characters: [{ ...hero, level: 3, last_drop_item: helm.id, milestones: { battle_wins: 2 },
    stats: { ...hero.stats, max_hp: 184 } }] });
  frame(true);
  await flush();
  frame(true);
  assert.equal(calls.filter(c => c.url === '/api/auth/session').length, 1);
  assert.match(get('battle-result').textContent, /Sun-Crested Helm/);
  assert.match(get('result-challenge').textContent, /Backstabber.*Completed/);
  assert.match(get('result-time').textContent, /Turn 3.*0:00/);
  assert.match(get('result-xp').textContent, /5 \/ 300/);
  assert.match(get('battle-summary').textContent, /Damage dealt120Damage taken35Enemies defeated2/);
  assert.equal(get('drop-grid').firstElementChild.dataset.rarity, 'common');
  assert.match(get('level-toast').textContent, /Level 3.*Allocate Points/);
  assert.equal(get('hero-hp').textContent, '84 / 172');
  get('open-stats').click();
  assert.ok(get('combat-result').hidden);
  assert.ok(get('characteristics').open);
  assert.equal(get('characteristics').hidden, false);
  assert.equal(get('hero-hp').textContent, '184 / 184');
});

test('the C shortcut follows the toast during victory and stays blocked during active turns', async () => {
  const { get, app, game, hud, env } = await fixture();
  const body = env.document.body;
  body.classList.toggle('combat', true);
  app.worldKeys(game, { KeyC: 'characteristics' }, assert.fail, assert.fail, assert.fail, hud);
  let opened = 0;
  get('open-stats').onclick = () => opened++;
  const pressC = () => env.window.onkeydown({ code: 'KeyC', target: body, preventDefault() {}, stopImmediatePropagation() {} });
  pressC();
  assert.equal(opened, 0);
  get('combat-result').hidden = get('level-toast').hidden = false;
  pressC();
  assert.equal(opened, 1);
});

async function encounter() {
  const f = await fixture();
  const { get, game, env, app, hud } = f;
  const packets = [], state = { phase: 1, mine: 1, slot: 255, style: 0, veil: 1, cell: 255,
    pending: 0, playback: 0, forecast: [], floaters: [], revision: 1 };
  const enemy = [30, 72, 10, 1, 3, 0, 0, 0, 2, 0, 0, 40, 35, 20, 1, 115, 85, 100, 100, 30, 10];
  Object.assign(game, {
    formation: () => [300,0,0,0,0,0,1,0,0,1],
    combat_stats: () => [2, state.pending, 1, state.mine, state.slot, 0, state.phase, 0, 0, state.playback, state.objective ?? 0, state.status ?? 0],
    combat_unit: id => id === 0 ? [130, 172, 0, 6, 3, 6, 6, 1, ...Array(13).fill(0), 2, 16, 1, 0, 7] :
      id === 1 ? [...enemy, 3, state.flags ?? 1] : [],
    face_direction: direction => packets.push(direction),
    combat_spell: () => [2, 0, 1, 3, 0, 25, 0, 0, 0, 0, 0],
    combat_name: id => id === 5 ? 'Bell-Hound' : 'Strike',
    combat_revision: () => state.revision,
    combat_hover: () => state.cell,
    combat_forecast: () => state.forecast,
    combat_floaters: () => state.floaters,
    is_tactical_mode: () => state.style !== 0,
    toggle_tactical_mode() { state.style = (state.style + 1) % 3; state.revision++; },
    toggle_occlusion_mode() { state.veil = (state.veil + 1) % 3; state.revision++; },
    cancel_selection() {
      const armed = state.slot < 10;
      state.slot = 255;
      state.revision++;
      return armed;
    },
    combat_action(action) {
      if (action < 10) state.slot = action;
      else packets.push(action === 11 ? 'retreat' : state.phase ? 'end' : 'ready');
      state.revision++;
    },
    combat_click(x, y) {
      if (x !== 40 || y !== 20) return false;
      packets.push('cast');
      return true;
    }
  });
  const frame = app.combatHud(game, () => get('char-modal').close(), hud, { combat() {} });
  app.worldKeys(game, {}, id => get(id).showModal(), assert.fail, assert.fail, hud);
  frame();
  const press = (code, key, extra = {}) => env.window.onkeydown({
    code, key, target: env.document.body, preventDefault() {}, stopImmediatePropagation() {}, ...extra
  });
  const click = (button, clientX = 0, clientY = 0) => {
    let consumed = false;
    get('world-canvas').onpointerdown({ button, clientX, clientY, preventDefault() {},
      stopImmediatePropagation() { consumed = true; } });
    assert.ok(consumed);
  };
  return { ...f, press, click, frame, state, packets };
}

test('AZERTY top row and numpad use physical slots, with AZERTY and QWERTY key fallback', async () => {
  const { press, state, packets, frame, get } = await encounter();
  for (const [i, key] of ['&', 'é', '"', "'"].entries()) {
    for (const [code, text] of [['Digit' + (i + 1), key], ['Numpad' + (i + 1), 'End'], ['', key], ['', String(i + 1)]]) {
      press(code, text);
      frame();
      assert.equal(state.slot, i);
      assert.equal(get('spells').children[i].getAttribute('aria-pressed'), 'true');
      press('Escape', 'Escape');
      assert.equal(state.slot, 255);
    }
  }
  assert.deepEqual(packets, []);
});

test('invalid press, right click, context menu and Escape disarm even self casts without retreat or movement', async () => {
  const { press, click, state, get, packets, calls } = await encounter();
  const start = calls.length;
  for (const cancel of [() => click(0), () => click(2, 40, 20), () => press('Escape', 'Escape'),
    () => press('', 'Escape'), () => {
      let prevented = false;
      get('world-canvas').oncontextmenu({ preventDefault() { prevented = true; } });
      assert.ok(prevented);
    }]) {
    press('Digit2', 'é');
    assert.equal(state.slot, 1);
    cancel();
    assert.equal(state.slot, 255);
  }
  assert.deepEqual(packets, []);
  assert.equal(calls.length, start);
  press('Digit1', '&');
  click(0, 40, 20);
  assert.deepEqual(packets, ['cast']);
});

test('tactical shortcut and grid button preserve armed state and issue no gameplay or HTTP requests', async () => {
  const { press, frame, state, get, packets, calls } = await encounter();
  const start = calls.length;
  press('Digit3', '"');
  press('KeyT', 't');
  frame();
  assert.equal(get('tactical').getAttribute('aria-pressed'), 'true');
  press('KeyT', 't', { repeat: true });
  assert.equal(state.style, 1);
  state.mine = 0;
  get('tactical').click();
  frame();
  assert.equal(state.style, 2);
  assert.equal(get('tactical').getAttribute('aria-pressed'), 'true');
  press('KeyO', 'o', { repeat: true });
  assert.equal(state.veil, 1);
  for (const opacity of [2, 0, 1]) {
    press('KeyO', 'o');
    frame();
    assert.equal(state.veil, opacity);
  }
  press('KeyT', 't');
  frame();
  assert.equal(state.style, 0);
  assert.equal(get('tactical').getAttribute('aria-pressed'), 'false');
  assert.equal(state.slot, 2);
  assert.deepEqual(packets, []);
  assert.equal(calls.length, start);
});

test('Space readies then ends only a live local turn and ignores repeats, chat, IME and pending replies', async () => {
  const { press, state, frame, packets, get } = await encounter();
  const button = get('end-turn');
  state.phase = 0;
  frame(true);
  assert.equal(get('turn-label').textContent, 'Ready');
  press('Space', ' ');
  state.phase = 1;
  frame(true);
  assert.equal(get('end-turn'), button);
  assert.equal(get('turn-label').textContent, 'End Turn');
  for (const flags of [{ repeat: true }, { isComposing: true }, { altKey: true }, { ctrlKey: true },
    { metaKey: true }, { target: { matches: selector => selector.includes('input') } }]) {
    press('Space', ' ', flags);
    press('Digit1', '&', flags);
  }
  assert.equal(state.slot, 255);
  for (const [key, value] of [['pending', 1], ['mine', 0], ['playback', 1]]) {
    const saved = state[key];
    state[key] = value;
    press('Space', ' ');
    state[key] = saved;
  }
  press('Space', ' ');
  assert.deepEqual(packets, ['ready', 'end']);
});

test('only explicit confirmation forfeits and Escape closes that dialog first', async () => {
  const { get, press, packets } = await encounter();
  get('confirm-retreat').click();
  get('retreat').click();
  press('Space', ' ');
  press('Escape', 'Escape');
  assert.equal(get('retreat-modal').open, false);
  assert.deepEqual(packets, []);
  get('retreat').click();
  get('confirm-retreat').click();
  get('confirm-retreat').click();
  assert.deepEqual(packets, ['retreat']);
});

test('hover separates total MP and Tackle tax, forecast, inspector and collision anchors', async () => {
  const { state, frame, get, packets } = await encounter();
  state.cell = 39;
  state.forecast = [1, 3, 1, 2];
  frame();
  assert.match(get('combat-forecast').textContent, /3 MP.*Tackled!.*-1 AP.*-2 MP/);
  state.cell = 40;
  state.forecast = [6, 0, 1, 35, 25, 1, 5, 100, 0, 0];
  state.floaters = [50, 80, 14, 1, 0, 90, 130, 15, 1, 0];
  frame();
  const strip = get('target-inspector'), previews = get('previews');
  assert.equal(strip.hidden, false);
  assert.match(strip.textContent, /Bell-Hound.*30\/72 HP.*Shield 10.*Lock 35.*Dodge 20.*Solar \+15%.*Tide -15%.*Burn/);
  assert.match(previews.textContent, /40-40 dmg.*Lethal.*Shield break -10.*\+5 collision/);
  assert.equal(previews.children[0].style.transform, 'translate(50px,80px)');
  assert.equal(previews.children[1].style.transform, 'translate(90px,130px)');
  state.cell = 255;
  state.floaters = [];
  frame();
  assert.equal(strip.hidden, true);
  assert.equal(previews.children.length, 0);
  assert.deepEqual(packets, []);
});

test('overworld patrol hover shows the localized group and reward without engaging', async () => {
  const { game, get, app, hud, calls } = await fixture();
  const start = calls.length;
  Object.assign(game, { combat_stats: () => [2, 0], combat_revision: () => 1,
    patrol_hover: () => 2, patrol_info: () => 'Abbey Watch\nTide-Sentinel\nBell-Hound\n55' });
  const frame = app.combatHud(game, () => {}, hud, { combat() {} });
  frame();
  assert.match(get('patrol-tip').textContent, /Abbey Watch.*Tide-Sentinel.*Bell-Hound.*Level 2.*Expected XP \+55/);
  game.patrol_hover = () => 255;
  frame();
  assert.ok(get('patrol-tip').hidden);
  assert.equal(calls.length, start);
});

test('compass dispatches cardinal directions in wire order only on an active local turn', async () => {
  const {frame,get,state,packets}=await encounter();
  const dial=get('facing-compass');
  assert.equal(dial.hidden,false);
  assert.equal(dial.textContent,'NESW0 AP');
  assert.equal(dial.children[2].getAttribute('aria-pressed'),'true');
  for(const key of dial.querySelectorAll('button')) key.click();
  assert.deepEqual(packets,[0,1,2,3]);
  for(const [field,value] of [['pending',1],['mine',0],['playback',1],['phase',0],['phase',2]]) {
    const before=state[field];
    state[field]=value;
    frame(true);
    assert.ok(dial.hidden || dial.querySelectorAll('button').every(b=>b.disabled));
    dial.children[1].click();
    state[field]=before;
  }
  assert.equal(packets.length,4);
});

test('each challenge condition and status follows the room, including a failed roll', async () => {
  const {frame,get,state}=await encounter();
  const pill=get('challenge');
  const goals=['Untouchable','Backstabber','Blitz','Elemental Finisher','First Blood','Vanguard'];
  for(const [id,title] of goals.entries()) {
    state.objective=id;
    for(const [code,status] of ['active','completed','failed'].entries()) {
      state.status=code;
      frame(true);
      assert.equal(pill.hidden,false);
      assert.ok(pill.textContent.includes(title));
      assert.ok(pill.children[1].textContent.length>12);
      assert.equal(pill.dataset.status,status);
      assert.match(pill.textContent,/\+25% XP & Loot/);
    }
  }
});

test('armed previews distinguish rear, side and front hits and show the full status mask', async () => {
  const {frame,get,state}=await encounter();
  state.slot=0;
  state.cell=40;
  state.flags=255;
  for(const [angle,label] of [[25,'+25% BACKSTAB!'],[10,'+10% FLANK'],[0,'']]) {
    state.forecast=[6,0,1,35,angle,0,0,100,5,0];
    frame(true);
    for(const id of ['combat-forecast','previews']) {
      const badges=get(id).querySelectorAll('mark');
      assert.deepEqual(badges.map(b=>b.textContent),label?[label]:[]);
    }
  }
  assert.match(get('target-stats').textContent,/Facing West/);
  assert.match(get('target-status').textContent,/Burned 2WetShockedRootedGuardedHastedWeakenedPoisoned/);
  const states=get('initiative').children.find(c=>c.dataset.unit===1).querySelector('.states');
  assert.deepEqual(states.children.map(c=>c.title),['Burned · 2','Wet · ends after its next turn','Shocked · ends after its next turn']);
  assert.equal(states.dataset.more,'+5');
  assert.equal(get('unit-status0').textContent,'Guarded');
  assert.match(get('spells').children[0].dataset.power,/Mastery \+7%/);
  assert.match(get('ap').title,/\+1 AP/);
});
