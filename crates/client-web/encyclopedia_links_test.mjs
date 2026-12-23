import { test } from 'node:test';
import assert from 'node:assert/strict';
import { fixture, hero, helm, herb, read } from './test/fixture.mjs';
import { sheet } from './test/prestige_book.mjs';

const beast = { kind: 0, family_id: 'clockwork', zone_id: 'valdoria', level_range: [15, 25], hp: 120, follower_hp: 90, ai_archetype: 'Brute',
  lore: 'Broken Chorus', resists: { solar: 10, tide: 0, gale: -5, root: 0 }, spells: [], is_boss: false, drops: [] };
const guide = {
  families: [{ id: 'clockwork', name: 'Clockwork Belfry Wardens', zone_id: 'valdoria', panoply_ids: ['vanguard'] },
    { id: 'archmonsters', name: 'Archmonsters' }],
  monsters: [
    { ...beast, id: 1, name: 'Bell Hound', drops: [{ percent: 25, condition: 'win', item_id: herb.id }, { chance_bp: 250, condition: 'final', item_id: helm.id },
      { condition: 'tier3_unowned', item_id: helm.id }] },
    { ...beast, id: 11, kind: 11, name: 'Latchback', is_boss: true, lore_blurb: 'It keeps one hand on the latch.', behavior_note: 'Step wide.' },
    { ...beast, id: 12, kind: 12, name: 'Bell-Archon', is_boss: true },
    { ...beast, id: 13, kind: 12, name: 'Bronze Clerk' }],
  packs: [{ id: 16, zone_id: 'valdoria', level: 20, base_xp: 90, sunmarks: 9, dungeon: true, members: [{ kind: 12, room: 3 }] }],
  items: [helm, herb], professions: ['Harvester', 'Alchemist', 'Artificer', 'Runesmith'],
  panoplies: [{ id: 'vanguard', name: 'Vanguard', pieces: [helm.id], two_piece: { lock: 4 }, three_piece: { dodge: 5 } }],
  workshops: [{ key: 'forge', station_id: 2, x_mm: 1000, z_mm: 2000 }], recipes: [],
  workshop_recipes: [{ recipe_id: 'make_helm', output: helm.id, station_id: 2, profession_id: 2, minimum_level: 2, xp: 4, ingredients: [[herb.id, 3]] }],
  zones: [{ id: 'valdoria', name: 'Valdoria', level_range: [15, 25] }, { id: 'dawnbreak', name: 'Dawnbreak Isle', level_range: [1, 9] }],
  districts: [], dungeons: [{ id: 16, zone_id: 'valdoria', name: 'Clockwork Belfry', level_range: [20, 25], rooms: ['Spire Crown'], base_xp: 10,
    rare_pool: [helm.id], tiers: [{ tier: 3, enemy_pct: 150, reward_pct: 200, objective_pct: 250, tokens: 1 }] }]
};

async function open() {
  const f = await fixture(hero), { get, hud, replies, prestige } = f;
  get('char-modal').close();
  prestige.book = sheet({ found: ['era_1', 'L01'] });
  await hud.prestige.refresh();
  replies.push(guide);
  get('encyclopedia-modal').showModal();
  await hud.encyclopedia();
  const results = get('guide-results');
  return { ...f, results, go: hud.encyclopedia.target,
    tab: () => get('guide-tabs').children.findIndex(b => b.getAttribute('aria-pressed') === 'true'),
    links: tab => results.querySelectorAll('.link-chip').filter(l => l.dataset.tab === tab) };
}

test('boss badges follow the server flag and never a kind number', async () => {
  const { go, results } = await open();
  const rank = id => { go('bestiary', id); return results.querySelector('.beast-frame').dataset.rank; };
  assert.equal(rank(11), 'boss');
  assert.match(results.querySelector('.beast-dossier').textContent, /Boss.*Latchback.*hand on the latch.*Step wide/);
  assert.equal(rank(12), 'boss');
  assert.equal(rank(13), 'wild', 'kind 12 without the flag stays wild');
  assert.equal(results.querySelectorAll('.boss-star').length, 2);
  assert.doesNotMatch(read('static/js/ui/bestiary.js'), /kind\s*===\s*1[12]/);
});

test('each drop has a clear rate and no undefined percentage reaches the page', async () => {
  const { go, results, app } = await open();
  go('bestiary', 1);
  const rates = results.querySelectorAll('.drop-rate').map(el => el.textContent);
  assert.deepEqual(rates, ['25%', '2.5%', 'Rate unavailable']);
  for (const tab of ['bestiary', 'items', 'recipes', 'zones', 'lore']) {
    go(tab, 'nothing');
    assert.doesNotMatch(results.textContent, /undefined|NaN|\[object/, tab);
  }
  assert.equal(app.rate({ chance_bp: 0 }), 'Rate unavailable');
});

test('a link opens its tab, clears conflicting filters and search, scrolls to the card and pulses it', async () => {
  const f = await open(), { go, get, results, tab } = f;
  get('guide-tabs').children[1].click();
  const box = get('guide-filters').querySelectorAll('input')[1];
  box.checked = true;
  box.onchange();
  get('guide-query').value = 'nothing like this';
  get('guide-query').oninput();
  assert.match(results.textContent, /No matches/);
  let scrolled = 0;
  const proto = Object.getPrototypeOf(Object.getPrototypeOf(results)) === Object.prototype ? Object.getPrototypeOf(results) : results.constructor.prototype;
  proto.scrollIntoView = () => { scrolled++; };
  assert.equal(go('items', helm.id), true);
  assert.equal(tab(), 1);
  assert.equal(get('guide-query').value, '');
  assert.ok(get('guide-filters').querySelectorAll('input').every(input => !input.checked));
  const target = results.querySelector('.located');
  assert.equal(target.dataset.item, helm.id);
  assert.equal(results.querySelectorAll('.located').length, 1);
  assert.equal(scrolled, 1);
  delete proto.scrollIntoView;
  assert.equal(go('items', 'no_such_item'), false);
  assert.equal(go('nowhere', 1), false);
});

test('every cross-reference on all five tabs lands on a real card', async () => {
  const f = await open(), { go, results, hud } = f, seen = new Set();
  const pending = [['bestiary', 1], ['bestiary', 12], ['items', helm.id], ['recipes', 'make_helm'], ['zones', 'valdoria'], ['lore', 'era_1'], ['lore', 'L01']];
  while (pending.length) {
    const [tab, id] = pending.pop(), key = tab + '/' + id;
    if (seen.has(key)) continue;
    seen.add(key);
    assert.equal(go(tab, id), true, 'dead end: ' + key);
    for (const l of results.querySelectorAll('.link-chip')) if (l.dataset.tab) {
      const id = l.dataset.target;
      pending.push([l.dataset.tab, /^\d+$/.test(id) ? Number(id) : id]);
    }
  }
  for (const tab of ['bestiary', 'items', 'recipes', 'zones', 'lore']) assert.ok([...seen].some(k => k.startsWith(tab + '/')), tab);
  assert.ok(seen.has('zones/16'), 'monster to dungeon');
  assert.ok(seen.has('items/vanguard') || seen.has('items/' + helm.id));
  assert.ok(hud.prestige.pack.docs);
});

test('links chain from beast to spoil to recipe, and Back retraces each step', async () => {
  const { go, get, results, tab, links } = await open(), back = get('guide-back');
  assert.equal(back.hidden, true);
  go('bestiary', 1);
  results.querySelector('.drop-link').click();
  assert.equal(results.querySelector('.located').dataset.item, herb.id);
  const recipe = links('recipes')[0];
  recipe.click();
  assert.equal(tab(), 2);
  assert.equal(results.querySelector('.located').dataset.recipe, 'make_helm');
  back.click();
  assert.equal(results.querySelector('.located').dataset.item, herb.id);
  back.click();
  assert.equal(tab(), 0);
  assert.equal(results.querySelector('.beast-dossier').querySelector('h3').textContent, 'Bell Hound');
});

test('a link from a closed guide opens it first, and an unreachable guide leaves a way out', async () => {
  const { hud, get, replies, prestige } = await fixture(hero);
  get('char-modal').close();
  prestige.book = sheet({ found: ['L01'] });
  await hud.prestige.refresh();
  replies.push(Error('offline'));
  assert.equal(await hud.encyclopedia.target('lore', 'L01'), false);
  assert.match(get('guide-results').textContent, /Archives unavailable/);
  get('encyclopedia-modal').close();
  replies.push(guide);
  assert.equal(await hud.encyclopedia.target('lore', 'L01'), true);
  assert.equal(get('encyclopedia-modal').open, true);
  assert.equal(get('guide-results').querySelector('.located').dataset.lore, 'L01');
});
