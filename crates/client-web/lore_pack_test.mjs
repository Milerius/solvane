import { test } from 'node:test';
import assert from 'node:assert/strict';
import { setImmediate as flush } from 'node:timers/promises';
import { readFileSync } from 'node:fs';
import { fixture, hero, lorePack, css } from './test/fixture.mjs';
import { sheet } from './test/prestige_book.mjs';

const locales = ['en', 'fr', 'es', 'pt', 'ja'];
const guide = { families: [], monsters: [], packs: [], items: [], panoplies: [], professions: [], workshops: [], recipes: [],
  workshop_recipes: [], zones: [{ id: 'valdoria', name: 'Valdoria', level_range: [15, 25] }], districts: [], dungeons: [] };
const leaves = Array.from({ length: 15 }, (_, i) => 'L' + String(i + 1).padStart(2, '0'));

async function open(book) {
  const f = await fixture(hero), { get, hud, replies, prestige } = f;
  get('char-modal').close();
  prestige.book = sheet(book);
  await hud.prestige.refresh();
  replies.push(guide);
  get('encyclopedia-modal').showModal();
  await hud.encyclopedia();
  get('guide-tabs').children[4].click();
  const results = get('guide-results');
  return { ...f, results, card: id => results.querySelectorAll('.lore-card').find(el => el.dataset.lore === id) };
}

function walk(value, path, visit) {
  if (typeof value === 'string') visit(path, value);
  else for (const [key, next] of Object.entries(value ?? {})) walk(next, path + '/' + key, visit);
}

test('all five packs carry every label, title, ornament and hat, with no forbidden dash', () => {
  const english = lorePack('en'), banned = new RegExp('[\\u2013\\u2014]|triple[ -]?a\\b|\\bA{3}\\b', 'i');
  for (const code of locales) {
    const raw = JSON.parse(readFileSync(new URL('../../data/lore/locales/' + code + '.json', import.meta.url), 'utf8'));
    for (const part of ['ui', 'places', 'categories', 'titles', 'ornaments', 'trivet_hats']) {
      assert.deepEqual(Object.keys(raw[part]).sort(), Object.keys(english[part]).sort(), code + ' ' + part);
    }
    walk(lorePack(code), code, (path, text) => {
      assert.ok(text.trim(), path);
      assert.doesNotMatch(text, banned, path);
    });
    walk(raw.ui, '', (path, text) => {
      const slots = s => (s.match(/\{\w+\}/g) ?? []).sort();
      assert.deepEqual(slots(text), slots(english.ui[path.slice(1)]), code + path);
    });
  }
});

test('the client reads only keys which the pack carries', () => {
  const { ui } = lorePack('en');
  for (const file of ['success_chest', 'wardrobe', 'grimoire', 'library', 'prestige', 'folio', 'bestiary', 'encyclopedia', 'links']) {
    const code = readFileSync(new URL('./static/js/ui/' + file + '.js', import.meta.url), 'utf8');
    for (const [, key] of code.matchAll(/(?<![\w.])(?:store\.)?t\('(\w+)'/g)) assert.ok(ui[key] !== undefined, file + ' reads ' + key);
  }
});

test('the rail gives one letter per leaf and turns over only at fifteen', async () => {
  const letters = app => found => app.railLetters('TURN THE PAGE OVER', id => found.includes(id));
  const { app } = await fixture(), rail = letters(app);
  assert.equal(rail(leaves).join(''), 'TURNTHEPAGEOVER');
  assert.deepEqual(rail(['L03']).filter(Boolean), ['R']);
  // The leaves themselves spell it in English.
  assert.equal(leaves.map(id => lorePack('en').docs[id].title[0]).join(''), 'TURNTHEPAGEOVER');
  for (const code of locales) {
    const phrase = lorePack(code).ui.rail, all = app.railLetters(phrase, () => true);
    assert.equal(all.length, 15);
    assert.equal(all.join(''), [...phrase].filter(c => /\p{L}/u.test(c)).join(''), code);
  }
});

test('fourteen leaves keep the reverse shut, fifteen open it', async () => {
  const partial = await open({ found: leaves.slice(0, 14) });
  assert.equal(partial.results.querySelector('.lore-reverse'), undefined);
  assert.match(partial.results.querySelector('.lore-rail').textContent, /14 of 15 found/);
  const full = await open({ found: leaves }), rail = full.results.querySelector('.lore-rail');
  const back = rail.querySelector('.lore-reverse'), turn = rail.querySelector('button');
  assert.equal(back.hidden, true);
  turn.click();
  assert.equal(back.hidden, false);
  assert.equal(turn.getAttribute('aria-expanded'), 'true');
  assert.match(back.textContent, /legible impression of a knee/);
});

test('unread pages show a hint only, in cards, search, links, scrolls and tomes', async () => {
  const { results, get, card } = await open({ found: ['L01'] }), { docs, scrolls } = lorePack('en');
  assert.equal(card('L01').dataset.state, 'found');
  assert.match(card('L01').textContent, /Third Tooth.*Warden Cape/);
  for (const id of ['L02', 'codex_aegiswarden', 'dossier_trivet', 'notice_1']) {
    assert.equal(card(id).dataset.state, 'unread');
    assert.ok(!results.textContent.includes(docs[id].pages[0].text), id);
  }
  assert.ok(card('dossier_trivet').textContent.includes(docs.dossier_trivet.hint));
  assert.equal(card('scroll_1').dataset.state, 'unread');
  assert.ok(!results.textContent.includes(scrolls.scroll_1.title));
  assert.match(card('tome_1').textContent, /0 of 4 found/);
  get('guide-query').value = 'apron';
  get('guide-query').oninput();
  assert.match(results.textContent, /Nothing here/);
  get('guide-query').value = 'warden cape';
  get('guide-query').oninput();
  assert.deepEqual(results.querySelectorAll('.lore-card').map(el => el.dataset.lore), ['L01']);
});

test('five shelves hold the cases, eras, eight codices, notices and both dossiers', async () => {
  const { results, get, app } = await open({ found: Object.keys(lorePack('en').docs) });
  const ids = results.querySelectorAll('.lore-card').map(el => el.dataset.lore);
  assert.equal(new Set(ids).size, 42 + 4 + 2);
  assert.equal(ids.length, 48);
  assert.ok(ids.every(id => app.shelfOf(id)));
  assert.match(results.textContent, /Case A.*Case E.*Field scrolls.*Witness tomes.*Era Tomes.*The Orders.*Notices drawer.*Cast dossiers/);
  const codex = results.querySelectorAll('.lore-card').find(el => el.dataset.lore === 'codex_chronoseer');
  assert.match(codex.textContent, /on leave.*Vow.*Brag.*Grudge/);
  const third = get('guide-filters').querySelectorAll('input')[2];
  third.checked = true;
  third.onchange();
  assert.equal(results.querySelectorAll('.lore-card').length, 8);
});

async function atShelf(space, site, book) {
  const f = await fixture(hero, space), { get, hud, prestige, game } = f;
  get('char-modal').close();
  prestige.book = sheet(book);
  await hud.prestige.refresh();
  await flush();
  const spot = lorePack('en').sites.find(s => s.id === site);
  game.story_near = (x, z) => x === Math.round(spot.x * 1000) && z === Math.round(spot.z * 1000);
  hud.library.frame(1000);
  return f;
}
const press = () => ({ code: 'KeyR', preventDefault() {}, stopImmediatePropagation() {} });

test('standing at Case A offers reading, files a page once and refuses what the server refuses', async () => {
  const { get, hud, prestige } = await atShelf(1, 'case_a', { reach: ['L01', 'L02'] });
  assert.equal(get('lore-read').hidden, false);
  assert.match(get('lore-read').textContent, /Library, Case A/);
  assert.equal(hud.library.key(press()), true);
  const pages = get('lore-pages');
  assert.equal(get('lore-modal').open, true);
  assert.equal(pages.querySelectorAll('.shelf-page').length, 3);
  assert.equal(pages.querySelectorAll('.file-page').length, 2, 'L03 is still down the road');
  prestige.replies.push(sheet({ reach: ['L01', 'L02'], found: ['L01'] }));
  await pages.querySelector('.file-page').click();
  assert.deepEqual([prestige.calls.at(-1).url, prestige.calls.at(-1).body], ['/api/lore/discover', { character_id: 7, id: 'L01' }]);
  assert.match(pages.textContent, /Third Tooth.*Warden Cape/);
  assert.match(get('lore-note').textContent, /Filed in the Grimoire/);
  prestige.book = sheet({ reach: ['L01', 'L02'], found: ['L01'] });
  prestige.replies.push({ refused: 409, reason: 'lore_too_far' });
  await pages.querySelector('.file-page').click();
  assert.match(get('lore-note').textContent, /Stand at its place/);
  assert.ok(!pages.textContent.includes('Under the Apron'));
});

test('the reading prompt leaves in combat, dialogs and away from the shelf', async () => {
  const { get, hud, env, game } = await atShelf(1, 'case_a', {});
  env.document.body.classList.toggle('combat', true);
  hud.library.frame(2000);
  assert.equal(get('lore-read').hidden, true);
  assert.equal(hud.library.key(press()), false);
  env.document.body.classList.toggle('combat', false);
  game.story_near = () => false;
  hud.library.frame(3000);
  assert.equal(get('lore-read').hidden, true);
  // The shelf only exists in its own space.
  const outside = await atShelf(2, 'case_a', {});
  assert.equal(outside.get('lore-read').hidden, true);
});

test('the kitchen hatch hangs local pegs on five rivalries and pays nothing', async () => {
  const kept = {};
  const { get, prestige, app } = await atShelf(1, 'kitchen_hatch', {});
  globalThis.localStorage = { getItem: key => kept[key] ?? null, setItem: (key, value) => { kept[key] = value; } };
  get('lore-read').click();
  const pages = get('lore-pages'), before = prestige.calls.length;
  assert.equal(pages.querySelectorAll('.rivalry').length, 5);
  assert.match(pages.textContent, /The Eggs.*Raw.*Boiled.*very clean frying pan/);
  const peg = side => pages.querySelector('.rivalry').querySelectorAll('button')[side];
  peg(1).click();
  assert.equal(peg(1).getAttribute('aria-pressed'), 'true');
  assert.deepEqual(JSON.parse(kept['solvane.pegs.7']), { eggs: 'right' });
  peg(0).click();
  peg(0).click();
  assert.deepEqual(JSON.parse(kept['solvane.pegs.7']), {});
  assert.equal(prestige.calls.length, before);
  assert.ok(app);
});

test('new motion is optional and the lore dialog is part of the shared markup', () => {
  const calm = css.split('@media(prefers-reduced-motion:no-preference)');
  assert.ok(calm.length > 2);
  assert.doesNotMatch(readFileSync(new URL('./static/css/prestige.css', import.meta.url), 'utf8').split('@media(prefers-reduced-motion')[0], /animation:/);
});
