import './test/combat.mjs';
import './test/story.mjs';
import './test/workshop.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import { setImmediate as flush } from 'node:timers/promises';
import { fixture, hero, helm, herb, crown, recipe, read, html, css } from './test/fixture.mjs';

test('one request per public catalog at startup, only positive owned gear, no native gear selectors', async () => {
  const { get, startup, calls, hud } = await fixture();
  hud.render();
  assert.deepEqual(startup.map(c => [c.method, c.url]), [['GET', '/api/catalog'], ['GET', '/api/quests']]);
  assert.equal(calls.length, 2);
  assert.deepEqual(get('gear-grid').children.map(tile => tile.dataset.item), [helm.id, crown.id]);
  assert.match(get('gear-grid').children[0].textContent, /Equipped/);
  assert.equal(get('gear-grid').children[1].dataset.rarity, 'rare');
  for (const id of ['char-modal', 'fitting']) assert.equal(get(id).querySelector('select'), undefined);
});

test('pin compares gains and losses against the worn socket using catalog text', async () => {
  const { get } = await fixture();
  get('gear-grid').children[1].click();
  const panel = get('compare-body').textContent;
  for (const value of ['Astral Crown', 'Rare', 'Solmere', crown.desc, '+10 HP', '+6% Tide', '-5 HP', '-4 Lock']) {
    assert.ok(panel.includes(value), value + ' missing from ' + panel);
  }
  assert.equal(get('apply-item').textContent, 'Equip');
});

test('equip and paperdoll unequip send owned IDs or null, use server HP and publish socket bytes', async () => {
  const { get, replies, calls, state, saves } = await fixture();
  for (const [item, piece, hp] of [[crown.id, 2, 167], [null, 0, 157]]) {
    if (item) get('gear-grid').children[1].click();
    else {
      get('gear-slots').children[0].firstElementChild.click();
      assert.equal(get('apply-item').textContent, 'Unequip');
    }
    const gear = [piece, 0, 0, 0];
    replies.push({ character: { ...hero, equipment: gear, equipment_bytes: gear,
      equipment_items: [item, null, null, null], stats: { ...hero.stats, max_hp: hp } } });
    await get('apply-item').click();
    await flush();
    assert.deepEqual(calls.at(-1), { url: '/api/character/equip', method: 'POST', auth: 'Bearer test',
      body: { char_id: 7, slot: 'head', item_id: item } });
    assert.equal(state.character.equipment_items[0], item);
    assert.deepEqual(saves.at(-1), ['Mira', hero.appearance_bytes, gear]);
    assert.equal(get('hero-hp').textContent, hp + ' / ' + hp);
  }
});

test('a rejected equip leaves the worn gear and the live actor unchanged', async () => {
  const { get, state, saves, calls } = await fixture();
  get('gear-grid').children[1].click();
  await get('apply-item').click();
  await flush();
  assert.equal(calls.at(-1).url, '/api/character/equip');
  assert.equal(state.character.equipment_items[0], helm.id);
  assert.equal(saves.length, 0);
  assert.ok(get('equip-note').textContent);
});

test('C opens server totals, spending disables every amount and refreshes the heart and badge', async () => {
  const { get, hud, replies, calls, state } = await fixture({ ...hero, stats: { ...hero.stats, ap: 8, mp: 4, lp: 9 } });
  hud.equipment.focus(false);
  assert.equal(get('characteristics').hidden, false);
  assert.deepEqual(['ap', 'mp', 'lp'].map(id => get(id).textContent), ['8', '4', '9']);
  assert.match(get('mmorpg-dock').textContent, /\+1 pts/);
  assert.match(get('characteristics').textContent, /1Unspent Points/);
  const buttons = () => get('character-stats').querySelectorAll('button');
  assert.deepEqual(buttons().map(b => b.dataset.amount), ['1', '5', '10', 'max']);
  const pending = Promise.withResolvers();
  replies.push(pending.promise);
  buttons()[0].click();
  assert.ok(buttons().every(b => b.disabled));
  buttons()[0].click();
  pending.resolve({ character: { ...hero, allocated_stats: { ...hero.allocated_stats, unspent_points: 0, vitality: 2 },
    stats: { ...hero.stats, max_hp: 177 } } });
  await flush();
  assert.deepEqual(calls.slice(2), [{ url: '/api/character/stats', method: 'POST', auth: 'Bearer test',
    body: { char_id: 7, stat: 'vitality', points: 1 } }]);
  assert.equal(state.character.allocated_stats.vitality, 2);
  assert.equal(get('hero-hp').textContent, '177 / 177');
  assert.match(get('stat-parts').textContent, /Total177/);
  assert.ok(buttons().every(b => b.disabled));
  assert.ok(get('point-badge').hidden);
});

test('element allocation redraws both the invested points and the returned mastery percentage', async () => {
  const { get, replies, calls } = await fixture();
  get('characteristics').show(); get('attribute').value='4'; get('attribute').onchange();
  const solar = () => get('character-stats').querySelectorAll('button').find(b => b.dataset.stat === 'solar');
  assert.ok(solar());
  replies.push({ character: { ...hero, allocated_stats: { ...hero.allocated_stats, solar: 3, unspent_points: 0 },
    stats: { ...hero.stats, solar_pct: 6 } } });
  await solar().click();
  await flush();
  assert.equal(calls.at(-1).body.stat, 'solar');
  assert.match(get('characteristics').textContent, /Solar.*6%.*3 pts/);
});

test('victory reads a fresh session and shows the drop in the result and the new level in the toast', async () => {
  const { get, hud, replies, calls } = await fixture();
  replies.push({ characters: [{ ...hero, level: 3, kamas: 50, xp: 7, last_drop_item: crown.id,
    milestones: { battle_wins: 2 }, allocated_stats: { ...hero.allocated_stats, unspent_points: 6 },
    stats: { ...hero.stats, max_hp: 184 } }] });
  await hud.victory();
  assert.equal(calls.at(-1).url, '/api/auth/session');
  assert.match(get('battle-result').textContent, /Astral Crown/);
  assert.match(get('battle-result').textContent, /\+6% Tide/);
  assert.equal(get('drop-item').dataset.rarity, 'rare');
  assert.equal(get('hero-hp').textContent, '184 / 184');
  assert.match(get('inv-wallet').textContent, /50 Sunmarks/);
  assert.match(get('level-toast').textContent, /Level 3.*\+12 HP.*\+5 Characteristic Points.*Allocate Points \[C\]/);
  assert.equal(get('level-toast').hidden, false);
});

test('a later defeat clears a previous victory drop', async () => {
  const { get, hud, app, replies } = await fixture();
  replies.push({ characters: [{ ...hero, last_drop_item: herb.id, milestones: { battle_wins: 2 } }] });
  await hud.victory();
  assert.match(get('battle-result').textContent, /Ley Herb/);
  app.combatOutcome(['', 'Continue', 'Return'], 2);
  assert.ok(get('drop-item').hidden);
});

test('harvest receipts refresh persisted materials and milestones without writing gameplay counters', async () => {
  const { get, replies, calls, observers } = await fixture();
  const tab = get('bag-tabs').children[3];
  tab.click();
  const satchel = get('satchel');
  assert.match(satchel.textContent, /Ley Herb.*x3/);
  satchel.firstElementChild.click();
  assert.match(get('compare-body').textContent, /Valdoria/);
  assert.ok(get('compare-body').textContent.includes(herb.desc));
  replies.push({character_id:7,professions:[{profession_id:0,level:1,xp:40}]}, { characters: [{ ...hero, inventory: { ...hero.inventory, [herb.id]: 4 },
    milestones: { harvest_total: 4, battle_wins: 1 } }] });
  get('herbs').textContent = 1;
  for (const { fn } of observers) fn();
  await flush();
  assert.deepEqual(calls.slice(2).map(c => [c.method, c.url]), [['GET', '/api/professions?character_id=7'],['GET', '/api/auth/session']]);
  assert.match(get('sheet-jobs').textContent, /40 \/ 100 XP/);
  assert.match(satchel.textContent, /Ley Herb.*x4/);
  assert.match(get('chronicle-totals').textContent, /Harvest.*4/);
  assert.match(get('chronicle-totals').textContent, /Battles won.*1/);
  assert.equal(get('field-count').textContent, '2/4');
});

test('Bellkeeper completion persists once and is restored from character milestones', async () => {
  const { get, hud, calls, replies } = await fixture();
  replies.push({ character: { ...hero, milestones: { battle_wins: 1, bellkeeper: 1 } } });
  await hud.talk(0);
  await flush();
  hud.enter();
  await hud.talk(0);
  assert.deepEqual(calls.slice(2), [{ url: '/api/character/milestone', method: 'POST', auth: 'Bearer test',
    body: { char_id: 7, milestone_id: 'bellkeeper', progress: 1 } }]);
  assert.equal(get('field-count').textContent, '2/4');
});

test('Tally Altar uses cached recipes and the unwrapped craft receipt for balances, charms and stats', async () => {
  const { get, hud, calls, replies, app, game } = await fixture();
  assert.match(get('inv-charms').textContent, /Valdoria Sun-Charm/);
  replies.push({ characters: [hero] }, { ...hero, unlocked_charms: [recipe.id], kamas: 5, seals: [0, 0, 0],
    milestones: { battle_wins: 1, charm_forged: 1 }, stats: { ...hero.stats, max_hp: 192, damage_pct: 6 } });
  await app.altarDrawer(game, app.request, hud)();
  await get('recipes').querySelector('button').click();
  const last = calls.at(-1);
  assert.equal(last.url, '/api/character/craft');
  assert.equal(last.method, 'POST');
  assert.equal(last.body.char_id, 7);
  assert.equal(last.body.recipe_id, 'sun_charm');
  assert.ok(last.body.tx_id);
  assert.match(get('inv-wallet').textContent, /^5 Sunmarks/);
  assert.match(get('inv-charms').textContent, /Owned/);
  assert.match(get('inv-charms').textContent, /\+20 HP/);
  assert.equal(get('hero-hp').textContent, '192 / 192');
});

test('map, quest dialog and focused bag suppress proximity without changing the WASM-owned hidden attribute', () => {
  const rules = [...css.matchAll(/([^{}]+)\{\s*display:\s*none\s*;?\s*\}/g)].map(m => m[1]);
  for (const selector of ['#map.visible', '#quest-modal[open]', '#char-modal[open]:focus-within']) {
    assert.ok(rules.some(rule => rule.includes(selector) && rule.includes('#interact')), selector);
  }
});

test('mount imports only static templates before HUD state reads the DOM', () => {
  const imports = [...read('static/js/mount.js').matchAll(/\bimport\b[^'"`]*['"`]([^'"`]+)['"`]/g)];
  assert.deepEqual(imports.map(([, path]) => path), ['./templates.js?v=32']);
  assert.match(read('static/js/main.js'), /^\s*import\s+['"]\.\/mount\.js\?v=32['"]/);
});

test('short atlas label and matching script and WASM versions', () => {
  assert.ok(/id="regions"[^>]*>[\s\S]*?<span id="radar-label">Atlas<\/span><kbd>M<\/kbd>/.test(html));
  assert.ok(html.includes('src="./js/main.js?v=32"'));
  for (const file of ['client_web.js', 'client_web_bg.wasm']) assert.ok(read('static/js/main.js').includes('/' + file + '?v=32'));
});

test('desktop MP value clears the top of the XP ribbon by at least 4px', () => {
  const rule = selector => css.split('\n' + selector + '{')[1].split('}')[0];
  const pixels = (selector, property) => parseInt(rule(selector).split(property + ':')[1], 10);
  const deckPadding = parseInt(rule('#console').split('padding:')[1].split(' ')[2], 10);
  const rim = deckPadding + pixels('#orbs', 'bottom') - pixels('.orb:nth-child(2)', 'top');
  const ribbon = pixels('#hero-xp', 'bottom') + pixels('#hero-xp:before', 'height');
  for (const selector of ['.orb b', 'body.combat .orb b']) {
    const gap = rim + pixels('.orb', 'border') + pixels(selector, 'bottom') - ribbon;
    assert.ok(gap >= 4, selector + ' has ' + gap + 'px clearance');
  }
});

test('a lost equip receipt is confirmed from the session before publishing the new appearance', async () => {
  const { get, saves, replies, calls } = await fixture();
  const gear = [2, 0, 0, 0];
  replies.push(new Error('offline'), { characters: [{ ...hero, equipment: gear, equipment_bytes: gear,
    equipment_items: [crown.id, null, null, null], stats: { ...hero.stats, max_hp: 167 } }] });
  get('gear-grid').children[1].click();
  await get('apply-item').click();
  assert.deepEqual(calls.slice(2).map(c => c.url), ['/api/character/equip', '/api/auth/session']);
  assert.deepEqual(saves, [['Mira', hero.appearance_bytes, gear]]);
  assert.equal(get('hero-hp').textContent, '167 / 167');
});

test('a lost point receipt reconciles the server balance without spending again', async () => {
  const { get, replies, calls } = await fixture();
  replies.push(new Error('offline'), { characters: [{ ...hero, stats: { ...hero.stats, max_hp: 177 },
    allocated_stats: { ...hero.allocated_stats, unspent_points: 0, vitality: 2 } }] });
  get('characteristics').show();
  await get('character-stats').querySelector('button').click();
  assert.deepEqual(calls.slice(2).map(c => c.url), ['/api/character/stats', '/api/auth/session']);
  assert.equal(get('hero-hp').textContent, '177 / 177');
  assert.equal(get('stat-note').textContent, '');
});

test('fitting offers only empty and owned pieces for each socket', async () => {
  const { get, app } = await fixture();
  const picks = [];
  app.fittingPickers((slot, value) => picks.push([slot, value]));
  for (const id of ['equip-helm', 'equip-weapon', 'equip-offhand', 'equip-cloak']) {
    for (const chip of get(id).querySelectorAll('button')) if (!chip.hidden) chip.click();
  }
  assert.deepEqual(picks, [[0, 0], [0, 1], [0, 2], [1, 0], [2, 0], [3, 0]]);
});

test('a late response cannot equip gear on a different character after switching', async () => {
  const { get, state, replies, hud, saves } = await fixture();
  const pending = Promise.withResolvers();
  replies.push(pending.promise);
  get('gear-grid').children[1].click();
  const saving = get('apply-item').click();
  await flush();
  state.character = { ...hero, char_id: 8, name: 'Lyra', inventory: { [helm.id]: 1 } };
  hud.enter();
  pending.resolve({ character: hero });
  await saving;
  assert.equal(get('hero-name').textContent, 'Lyra');
  assert.equal(get('gear-grid').children.length, 1);
  assert.equal(saves.length, 0);
});

async function mapFixture(space) {
  const f = await fixture(hero, space);
  const { get, game, hud, app, env } = f;
  get('char-modal').close();
  const close = app.worldOverlays(game, hud, { close() {} });
  app.worldWindows(game, close, assert.fail, hud);
  f.pressM = () => env.window.onkeydown({
    code: 'KeyM', key: 'm', target: env.document.body, preventDefault() {}, stopImmediatePropagation() {}
  });
  return f;
}

test('M on Dawnbreak shows its local districts and live pins before any mainland travel', async () => {
  const { get, hud, pressM, travel } = await mapFixture(2);
  pressM();
  assert.equal(get('map').classList.contains('visible'), true);
  assert.equal(hud.atlas.activeTab, 'local');
  assert.equal(get('map-title').textContent, 'Dawnbreak Isle');
  assert.equal(get('island-map').hidden, false);
  assert.equal(get('diamond').hidden, true);
  assert.equal(get('routes').hidden, true);
  assert.equal(get('map-tabs').hidden, false);
  assert.equal(get('local-player').getAttribute('href'), '#player');
  assert.equal(get('quest-beacon').getAttribute('visibility'), 'visible');
  assert.match(get('local-goal').textContent, /Elder Bellkeeper/);
  const meta=JSON.parse(read('../../assets/runtime/dawnbreak_v2_meta.json'));
  assert.equal(get('district-pins').children.length,7);
  assert.deepEqual(get('district-list').children.map(button=>button.textContent),meta.districts.map(d=>d.id+'   '+d.name));
  const sites=get('isle-sites').children;
  for(const [kind,count] of [['resident',10],['workshop',7],['harvest',32],['falls',2],['crypt',1],['pier',1]]) {
    assert.equal(sites.filter(pin=>pin.getAttribute('class')===kind).length,count);
  }
  assert.equal(get('isle-terrain').getAttribute('transform'),'translate(40 70) scale(5)');
  get('district-list').children[4].click();
  assert.match(get('district-detail').textContent, /Hollow Echo/);
  get('atlas-tab').click();
  assert.equal(hud.atlas.activeTab, 'world');
  assert.equal(get('diamond').hidden, false);
  assert.equal(get('routes').hidden, false);
  assert.equal(get('island-map').hidden, true);
  assert.equal(get('atlas-player').getAttribute('visibility'), 'hidden');
  assert.deepEqual(travel, []);
  await get('dawnbreak-route').click();
  assert.deepEqual(travel, [true]);
  get('local-tab').click();
  assert.equal(get('diamond').hidden, true);
  get('atlas-tab').click();
  pressM();
  assert.equal(get('regions').getAttribute('aria-expanded'), 'false');
  get('map-view').click();
  assert.equal(hud.atlas.activeTab, 'local');
  assert.equal(get('diamond').hidden, true);
});

test('M on Valdoria shows the continent, three waystones and return skiff', async () => {
  const { get, pressM, travel } = await mapFixture(0);
  pressM();
  assert.equal(get('map').classList.contains('visible'), true);
  assert.equal(get('map-spread').hidden, false);
  assert.equal(get('diamond').hidden, false);
  assert.equal(get('island-map').hidden, true);
  assert.equal(get('map-tabs').hidden, true);
  for (const id of ['row0', 'row1', 'row2']) assert.ok(get(id));
  await get('dawnbreak-route').click();
  assert.deepEqual(travel, [false]);
});

test('a zone change with the atlas open resets local cartography from the descriptor', async () => {
  const { get, hud, game } = await mapFixture(0);
  get('regions').click();
  assert.equal(get('diamond').hidden, false);
  game.space = () => 19;
  game.local_map_id = () => 'dawnbreak';
  hud.story.frame();
  assert.equal(hud.atlas.activeTab, 'local');
  assert.equal(get('island-map').hidden, false);
  assert.equal(get('diamond').hidden, true);
  game.space = () => 20;
  game.shows_world_atlas_toggle = () => false;
  hud.story.frame();
  assert.equal(get('map-tabs').hidden, true);
  assert.equal(get('diamond').hidden, true);
});

function mockMixer(t, get, env) {
  const played = [], gains = [], pans = [], gestures = {};
  const parameter = () => ({ value: 0, cancelScheduledValues() {},
    setValueAtTime(n) { this.value = n; }, linearRampToValueAtTime(n) { this.value = n; },
    setTargetAtTime(n) { this.value = n; } });
  const channel = () => ({ connect() {}, disconnect() {} });
  class Mixer {
    currentTime = 0;
    state = 'suspended';
    resume() { this.state = 'running'; }
    async close() {}
    createGain() { const gain = parameter(); gains.push(gain); return { ...channel(), gain }; }
    createStereoPanner() { const pan = parameter(); pans.push(pan); return { ...channel(), pan }; }
    createBufferSource() { return { ...channel(), playbackRate: {}, stop() {}, start() { played.push(this.buffer.id); } }; }
    async decodeAudioData(id) { return { id, duration: 3, numberOfChannels: 0 }; }
  }
  const manifest = JSON.parse(read('../../assets/runtime/audio/manifest.json'));
  const api = env.fetch;
  globalThis.fetch = async (url, options) => url.startsWith('/assets/audio/')
    ? { ok: true, json: () => manifest, arrayBuffer: () => url.split('/').at(-1).replace('.ogg', '') }
    : api(url, options);
  const globals = { AudioContext: Mixer, addEventListener: (key, fn) => gestures[key] = fn, removeEventListener() {} };
  for (const [key, value] of Object.entries(globals)) {
    const old = Object.getOwnPropertyDescriptor(globalThis, key);
    t.after(() => old ? Object.defineProperty(globalThis, key, old) : delete globalThis[key]);
    globalThis[key] = value;
  }
  const slider = get('volume'), sound = get('sound');
  slider.value = '50';
  document.addEventListener = (name, fn) => document['on' + name] = fn;
  document.removeEventListener = slider.removeEventListener = () => {};
  globalThis.MutationObserver = class { observe() {} disconnect() {} };
  return { played, gains, pans, gestures, slider, sound };
}

test('the tab mixer consumes zone, listener, combat, movement and HUD events once', async t => {
  const { get, app, hud, game, env } = await fixture(hero, 2);
  const { createAudioEngine } = await import('./static/js/audio/index.js?v=32');
  const { played, gains, pans, gestures, slider, sound } = mockMixer(t, get, env);
  const audio = createAudioEngine({ bus: app.bus, baseUrl: '/assets/audio' });
  try {
    game.audio_preset = () => 'dawnbreak';
    hud.enter();
    assert.equal(gains.length, 0);
    await gestures.pointerdown();
    await gestures.keydown();
    await flush();
    assert.equal(gains[0].value, .5);
    assert.equal(played.filter(id => id === 'music_dawnbreak_dais').length, 1);
    assert.ok(played.includes('amb_high_wind') && !played.includes('amb_waterfall_roar'));
    env.window.worldListener(-65, -4, Math.PI / 2);
    await flush();
    assert.ok(played.includes('amb_waterfall_roar'));
    assert.ok(played.includes('music_dawnbreak_explore') && pans.some(p => p.value !== 0));
    const battle = app.battleSound();
    battle(1, 0); battle(2, 0);
    await flush();
    battle(2, 0, 0); battle(2, 0, 0); battle();
    await flush();
    assert.equal(played.filter(id => id === 'music_combat_tactical').length, 1);
    assert.equal(played.filter(id => id === 'stinger_victory').length, 1);
    battle(1, 0); battle(1, 1);
    await flush();
    assert.equal(played.filter(id => id === 'stinger_victory').length, 1);
    game.space = () => 0;
    game.audio_preset = () => 'exterior';
    hud.story.frame();
    await flush();
    assert.ok(played.includes('music_valdoria_theme'));
    slider.value = '1';
    slider.oninput();
    assert.equal(gains[0].value, .01);
    const mute = on => {
      sound.setAttribute('aria-pressed', String(!on));
      document.onclick({ target: { closest: () => sound } });
    };
    mute(true);
    assert.equal(gains[0].value, 0);
    env.window.worldSound('SpellImpact');
    mute(false);
    assert.equal(gains[0].value, .01);
    env.window.worldSound('Footstep', 'wood');
    assert.match(played.at(-1), /^step_wood_[1-4]$/);
    app.bus.emit('QuestCompleted', 'Q0.1');
    for (const id of ['ui_bell_confirm', 'ui_parchment', 'ui_wood_deny']) app.bus.emit('AudioCue', id);
    env.window.worldSound('SpellCast');
    env.window.worldSound('SpellImpact');
    await flush();
    assert.ok(played.some(id => /^step_wood_[1-4]$/.test(id)));
    for (const cue of ['spell_cast', 'spell_impact', 'quest_complete', 'ui_bell_confirm', 'ui_parchment', 'ui_wood_deny'])
      assert.equal(played.filter(id => id === cue).length, 1);
  } finally { audio.dispose(); }
});

test('parchment and quest sounds follow the dialogue and successful receipt', async () => {
  const { get, app, game, hud, env, replies } = await fixture({ ...hero, milestones: {} }, 2);
  const cues = [];
  app.bus.on('AudioCue', id => cues.push(id));
  app.bus.on('QuestCompleted', id => cues.push(id));
  get('char-modal').close();
  app.worldOverlays(game, hud, { close() {} });
  env.window.openWorldSite(4);
  await flush();
  get('quest-action').click();
  replies.push({ character: { ...hero, milestones: { 'quest_done:Q0.1': 1 } } });
  await get('quest-action').click();
  assert.deepEqual(cues, ['ui_parchment', 'ui_parchment', 'Q0.1']);
});
