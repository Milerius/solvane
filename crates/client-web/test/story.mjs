import { readFileSync } from 'node:fs';
import test from 'node:test';
import assert from 'node:assert/strict';
import { setImmediate as flush } from 'node:timers/promises';
import { fixture, hero, recipe, catalog, quests } from './fixture.mjs';

function starter(done = 0, milestones = {}) {
  const receipts = Object.fromEntries(quests.slice(0, done).map(q => ['quest_done:' + q.id, 1]));
  return { ...hero, level: done < 4 ? 1 : 2, xp: [0, 10, 30, 75, 0, 0][done], kamas: done < 3 ? 0 : done === 3 ? 25 : 5,
    inventory: {}, milestones: { ...receipts, ...milestones } };
}

async function island(done, evidence, items) {
  const f = await fixture(starter(done, evidence), 2, items);
  const { get, app, hud, game, env } = f;
  get('char-modal').close();
  const close = app.worldOverlays(game, hud, { close() {} });
  app.worldKeys(game, {}, assert.fail, close, assert.fail, hud);
  f.visit = async id => {
    env.window.openWorldSite(id);
    await flush();
    assert.equal(get('quest-modal').open, true);
  };
  return f;
}

test('the public Act I catalog populates Chronicles and the island radar on entry', async () => {
  const { startup, get, hud, calls } = await island(0);
  assert.deepEqual(startup.map(c => c.url), ['/api/catalog', '/api/quests']);
  assert.ok(startup.every(c => c.method === 'GET' && !c.auth));
  assert.equal(get('location-name').textContent, 'Dawnbreak Isle');
  assert.equal(get('radar-label').textContent, 'Dawnbreak Isle');
  assert.match(get('objectives').textContent, /Act I · Chapter 0.*Two Knocks on Limestone.*Talk to Elder Bellkeeper/);
  get('interact').dataset.site = 'elder_bellkeeper';
  hud.story.frame();
  assert.match(get('action-label').textContent, /Elder Bellkeeper/);
  hud.enter();
  assert.equal(calls.length, 2);
});

test('Elder dialogue advances by beat and settles Q0.1 once before showing Threads of the Morning', async () => {
  const { get, visit, replies, calls, state } = await island(0);
  const beacon = get('quest-beacon');
  const dais = beacon.getAttribute('transform');
  assert.equal(dais, 'translate(197.5 1127.5)');
  await visit(4);
  assert.equal(get('quest-speaker').textContent, 'Elder Bellkeeper');
  assert.equal(get('quest-line').textContent, quests[0].dialogue[0].line);
  assert.match(get('quest-rewards').textContent, /\+10 XP/);
  assert.equal(get('quest-action').textContent, 'Next');
  get('quest-action').click();
  assert.equal(get('quest-line').textContent, quests[0].dialogue[1].line);
  assert.equal(get('quest-action').textContent, 'Turn In Quest');
  const reply = Promise.withResolvers();
  replies.push(reply.promise);
  const submitted = get('quest-action').click();
  get('quest-action').click();
  assert.equal(beacon.getAttribute('transform'), dais);
  reply.resolve({ character: starter(1, { dawnbreak_talk_elder: 1 }), quest_id: 'Q0.1', newly_completed: true });
  await submitted;
  assert.deepEqual(calls.slice(2), [{ url: '/api/quests/complete', method: 'POST', auth: 'Bearer test',
    body: { char_id: 7, quest_id: 'Q0.1' } }]);
  assert.equal(state.character.xp, 10);
  assert.equal(get('quest-modal').open, false);
  assert.equal(beacon.getAttribute('transform'), 'translate(307.5 747.5)');
  assert.match(get('local-goal').textContent, /Sun-Dew Meadow/);
  assert.equal(get('district-list').children[1].getAttribute('aria-pressed'), 'true');
  assert.match(get('objectives').textContent, /Threads of the Morning.*Gather 3 materials \(0\/3\)/);
});

test('sample bits count unique materials and a Ring win still needs the Elder payout', async () => {
  const { get, hud, state, visit, replies } = await island(1, { dawnbreak_sample_mask: 2 });
  assert.match(get('objectives').textContent, /Gather 3 materials \(1\/3\)/);
  state.character.milestones.dawnbreak_sample_mask = 7;
  hud.render();
  assert.match(get('objectives').textContent, /Return to Elder Bellkeeper \(3\/3\)/);
  state.character = starter(2, { dawnbreak_win_ring: 1 });
  hud.render();
  assert.match(get('objectives').textContent, /The Faultless Echo.*Report your victory/);
  await visit(4);
  assert.match(get('quest-rewards').textContent, /45 XP.*25 Sunmarks/);
  get('quest-action').click();
  replies.push({ character: starter(3) });
  await get('quest-action').click();
  assert.equal(state.character.kamas, 25);
  assert.match(get('objectives').textContent, /Your Own Answer.*Initiate Charm/);
});

test('Tally Forge takes the story-only atomic grant and displays the level-up immediately', async () => {
  const { get, visit, replies, state, calls } = await island(3);
  await visit(5);
  get('quest-action').click();
  assert.match(get('quest-action').textContent, /Craft Initiate Charm/);
  replies.push({ character: { ...starter(4), unlocked_charms: ['initiate_charm'] } });
  await get('quest-action').click();
  assert.deepEqual(calls.slice(2).map(c => [c.url, c.body.quest_id]), [['/api/quests/complete', 'Q0.4']]);
  assert.equal(state.character.kamas, 5);
  assert.equal(get('level-toast').hidden, false);
  assert.match(get('sheet-charms').textContent, /Initiate Charm/);
  assert.match(get('inv-charms').textContent, /Initiate Charm/);
  assert.match(get('objectives').textContent, /The Lantern Below.*Board the Dawn-Skiff/);
});

test('a catalogued Initiate Charm uses the altar transaction before Q0.4', async () => {
  const { get, visit, replies, calls } = await island(3, {}, { ...catalog, recipes: [{ ...recipe, id: 'initiate_charm' }] });
  await visit(5);
  get('quest-action').click();
  replies.push({ ...starter(3), unlocked_charms: ['initiate_charm'] }, { character: starter(4) });
  await get('quest-action').click();
  assert.deepEqual(calls.slice(2).map(c => c.url), ['/api/character/craft', '/api/quests/complete']);
  assert.equal(calls[2].body.recipe_id, 'initiate_charm');
  assert.ok(calls[2].body.tx_id);
});

test('Dawn-Skiff settles on authoritative landing, skips the optional Crypt and returns via the Atlas', async () => {
  const { get, visit, hud, game, travel, calls, replies } = await island(4);
  await visit(7);
  get('quest-action').click();
  assert.equal(get('quest-action').textContent, 'Board Dawn-Skiff to Valdoria');
  get('quest-action').click();
  assert.deepEqual(travel, [true]);
  hud.story.frame();
  await flush();
  assert.equal(calls.length, 2);
  replies.push({ character: starter(5, { dawnbreak_board_skiff: 1 }) });
  game.space = () => 0;
  hud.story.frame();
  hud.story.frame();
  await flush();
  assert.deepEqual(calls.slice(2).map(c => c.body), [{ char_id: 7, quest_id: 'Q0.5' }]);
  assert.match(get('objectives').textContent, /Chapter 1.*The Other Half/);
  assert.equal(get('radar-label').textContent, 'Atlas');
  assert.ok([...get('map').descendants()].includes(get('dawnbreak-route')));
  await get('dawnbreak-route').click();
  assert.deepEqual(travel, [true, false]);
});

test('Escape dismisses the Silent Crypt dialogue without spending, travel or a combat action', async () => {
  const { env, visit, get, calls, travel } = await island(4);
  await visit(6);
  assert.match(get('quest-title').textContent, /Q0.C.*Silent Crypt/);
  assert.match(get('quest-line').textContent, /two knocks/);
  env.window.onkeydown({ code: 'Escape', target: env.document.body, preventDefault() {}, stopImmediatePropagation() {} });
  assert.equal(get('quest-modal').open, false);
  assert.equal(calls.length, 2);
  assert.deepEqual(travel, []);
});

test('a rejected quest stays on the current objective and the regional guide keeps local lore available', async () => {
  const { visit, get, state, replies, game, hud } = await island(5, { bellkeeper: 1, dawnbreak_board_skiff: 1 });
  game.space = () => 0;
  hud.story.frame();
  await visit(0);
  assert.match(get('quest-title').textContent, /Q1.1/);
  assert.equal(get('quest-lore').hidden, false);
  get('quest-action').click();
  replies.push(Object.assign(new Error('quest_objective'), { status: 409 }));
  await get('quest-action').click();
  assert.ok(get('quest-modal').open);
  assert.equal(get('quest-action').disabled, false);
  assert.match(get('quest-note').textContent, /The Other Half/);
  assert.equal(state.character.milestones['quest_done:Q1.1'], undefined);
});

test('rejoining with boarding evidence recovers a lost Q0.5 receipt without another crossing', async () => {
  const { get, hud, state, replies, calls, travel } = await fixture(starter(4));
  state.character.milestones.dawnbreak_board_skiff = 1;
  replies.push(new Error('response lost'), { characters: [starter(5, { dawnbreak_board_skiff: 1 })] });
  hud.enter();
  await flush();
  assert.deepEqual(calls.slice(2).map(c => c.url), ['/api/quests/complete', '/api/auth/session']);
  assert.deepEqual(travel, []);
  assert.match(get('objectives').textContent, /Chapter 1.*The Other Half/);
});

test('a practice victory displays no regional seal and the hover explains the Ring', async () => {
  const { game, get, app, hud } = await island(2);
  Object.assign(game, { combat_stats: () => [1, 0], combat_revision: () => 1, patrol_hover: () => 6 });
  const frame = app.combatHud(game, () => {}, hud, { combat() {} });
  frame();
  assert.match(get('patrol-tip').textContent, /Hollow Echo.*Resonance Ring/);
  app.combatOutcome(['Turn', 'Continue'], 1, 0, 0, 0, false, 1, 5, 30);
  assert.equal(get('seal').hidden, true);
  assert.equal(get('coins').hidden, true);
  assert.match(get('xp').textContent, /Resonance Ring/);
  for (const [id,label] of [[11,'Rematch'],[14,'Cleared'],[15,'Rehearsal']]) {
    app.combatOutcome(['Turn', 'Continue'], 4, 0, 0, 0, false, 1, 5, 30, [], id);
    assert.ok(get('xp').textContent.endsWith(label));
  }
});

test('island preload and Atlas travel share one upload of each real GLB and atlas', async () => {
  const { get, game, app, uploads, travel, textures, zoneRequests } = await fixture(starter(5, { dawnbreak_board_skiff: 1 }));
  const preload = app.loadIsland(game);
  const passage = get('dawnbreak-route').click();
  assert.deepEqual(travel, []);
  await Promise.all([preload, passage]);
  assert.deepEqual(travel, [false]);
  assert.deepEqual(zoneRequests,['GET']);
  assert.deepEqual(textures,['foliage_atlas.png','bark_atlas.png'].map((file,i)=>
    [4+i,readFileSync(new URL('../../../assets/runtime/textures/'+file,import.meta.url)).length]));
  assert.deepEqual(uploads.toSorted(([a],[b])=>a-b), ['world_dawnbreak_v2.glb', 'dawnbreak_cast_pack.glb','dawnbreak_v2_foliage.glb','world_npcs_and_altars.glb'].map((file, i) =>
    [5 + i, readFileSync(new URL('../../../assets/runtime/' + file, import.meta.url)).length]));
});

test('all twelve island beacons follow prerequisites and direct errands back to residents', async () => {
  const { get, hud, state, visit, replies, calls } = await island(0);
  const pins = () => new Map(get('isle-quests').children.map(g =>
    [g.getAttribute('data-quest'), g.getAttribute('transform')]));
  assert.deepEqual([...pins().keys()], ['Q0.1']);
  const seen = new Set(pins().keys());
  for (let done = 1; done <= 4; done++) {
    state.character = starter(done);
    hud.render();
    for (const id of pins().keys()) seen.add(id);
  }
  assert.equal(seen.size, 12);
  assert.equal(pins().get('Q0.S1'), 'translate(157.5 602.5)');
  await visit(9);
  get('quest-action').click();
  assert.equal(get('quest-action').textContent, 'Accept & Track');
  const beforeAccept=calls.length;
  get('quest-action').click();
  assert.equal(calls.length,beforeAccept);
  assert.equal(get('story-code').textContent,'Q0.S1');
  state.character.milestones.dawnbreak_vane_braid = 1;
  hud.render();
  assert.equal(pins().get('Q0.S1'), 'translate(142.5 557.5)');
  await visit(9);
  get('quest-action').click();
  replies.push({character: starter(4, {'quest_done:Q0.S1': 1})});
  await get('quest-action').click();
  assert.equal(calls.at(-1).body.quest_id, 'Q0.S1');
  assert.equal(pins().has('Q0.S1'), false);
});

test('the Crypt gate separates rehearsal, three rooms and an authoritative clear', async () => {
  const { get, hud, state, visit, replies, calls, crypt, game } = await island(4);
  await visit(6);
  get('quest-action').click();
  assert.equal(get('quest-action').disabled, true);
  assert.equal(get('quest-lore').disabled, false);
  get('quest-lore').click();
  state.character.level = 4;
  await visit(6);
  get('quest-action').click();
  assert.equal(get('quest-action').disabled, false);
  const descents=[];
  game.descend=(mob,tier)=>descents.push([mob,tier]);
  replies.push({character_id:7,dungeons:[{mob:14,story:true,key:'key_silent_crypt',keys:0}],tonics:[],tiers:[]});
  await get('quest-action').click();
  assert.match(get('gate-tiers').textContent,/Story Mode.*Free/);
  get('gate-tiers').firstElementChild.click();
  assert.deepEqual(descents,[[14,0]]);
  assert.deepEqual(crypt, [true]);
  assert.equal(calls.at(-1).url,'/api/dungeons?character_id=7');
  state.character.milestones.dawnbreak_crypt_won = 1;
  hud.render();
  await visit(6);
  get('quest-action').click();
  replies.push({character: starter(4, {'quest_done:Q0.C': 1})});
  await get('quest-action').click();
  assert.equal(calls.at(-1).body.quest_id, 'Q0.C');
  assert.deepEqual(crypt, [true]);
});

test('renewable resources cannot stand in for the three protected sample bits', async () => {
  const {get, state, hud} = await island(1, {dawnbreak_gathered_sites: 8, dawnbreak_sample_mask: 4});
  state.character.inventory = {mat_ley_herb: 1, mat_tide_pearl: 1, mat_amber_shard: 1};
  hud.render();
  assert.match(get('objectives').textContent, /Gather 3 materials \(1\/3\)/);
});
