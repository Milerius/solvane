// Run after cargo build -p server-zone, like live_contracts.mjs. It reads the
// real ledger, the five packs and the whole Encyclopedia with the client code.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { server } from './live_zone.mjs';
import { fixture } from './fixture.mjs';

// The fixture replaces both timers, but the server's fetch still needs them.
const timers = { setTimeout, clearTimeout };

test('the real ledger, packs and guide fit the client and no link is a dead end', async t => {
  const fetch = await server(t);
  const json = async (path, token) => {
    const reply = await fetch('/api/' + path, token && { headers: { Authorization: 'Bearer ' + token } });
    assert.equal(reply.status, 200, path);
    return reply.json();
  };
  const guest = await (await fetch('/api/auth/guest', { method: 'POST' })).json(), hero = guest.characters[0];
  const [catalog, guide, book] = await Promise.all([json('catalog'), json('encyclopedia'),
    json('successes?character_id=' + hero.char_id, guest.session_token)]);
  const f = await fixture(hero, 2, catalog, undefined, timers), { app, get, hud, prestige, replies } = f;
  assert.equal(app.readPrestige(book, hero.char_id), book);
  assert.equal(book.successes.length, 90);
  assert.equal(book.successes.reduce((n, s) => n + s.points, 0), 2650);
  assert.deepEqual([book.ladder.rungs.length, book.titles.length, book.ornaments.length, book.trivet_hats.length], [13, 30, 14, 5]);
  assert.deepEqual(book.ornaments.map(o => o.id).sort(), [...app.ornamentIds].sort());
  assert.deepEqual(book.trivet_hats.map(o => o.id).sort(), [...app.hatIds].sort());
  for (const code of ['en', 'fr', 'es', 'pt', 'ja']) {
    const pack = await json('lore/pack/' + code);
    assert.equal(pack.sites.length, 16);
    for (const s of book.successes) assert.ok(pack.successes[s.id]?.name && pack.successes[s.id].description, code + ' ' + s.id);
    for (const id of book.categories) assert.ok(pack.categories[id], code + ' ' + id);
    for (const row of book.titles) assert.ok(pack.titles[row.id], code + ' ' + row.id);
    for (const r of book.ladder.rungs) if (r.reserved) assert.ok(pack.keepsakes[r.reserved], code + ' ' + r.reserved);
    for (const site of pack.sites) {
      assert.ok(pack.places[site.id], code + ' ' + site.id);
      for (const id of site.docs) assert.ok(pack.docs[id], code + ' ' + id);
    }
  }
  assert.deepEqual(guide.monsters.filter(m => m.is_boss).map(m => m.name).sort(), ['Bell-Archon', 'Latchback']);

  // Every page filed gives the crawler every link there is.
  prestige.book = { ...book, discovered_lore_ids: Object.keys((await json('lore/pack/en')).docs) };
  get('char-modal').close();
  await hud.prestige.refresh();
  replies.push(guide);
  get('encyclopedia-modal').showModal();
  await hud.encyclopedia();
  const results = get('guide-results'), seen = new Set(), counts = {};
  const pending = [...guide.monsters.map(m => ['bestiary', m.id]), ...guide.families.map(m => ['bestiary', m.id]),
    ...guide.items.map(i => ['items', i.id]), ...guide.panoplies.map(p => ['items', p.id ?? p.name]),
    ...guide.workshop_recipes.map(r => ['recipes', r.recipe_id ?? r.output]), ...guide.zones.map(z => ['zones', z.id]),
    ...Object.keys(hud.prestige.pack.docs).map(id => ['lore', id])];
  while (pending.length) {
    const [tab, id] = pending.pop(), key = tab + '/' + id;
    if (seen.has(key)) continue;
    seen.add(key);
    counts[tab] = (counts[tab] ?? 0) + 1;
    assert.equal(hud.encyclopedia.target(tab, id), true, 'dead end: ' + key);
    const page = tab === 'bestiary' ? results.querySelector('.beast-dossier') : results.querySelector('.located');
    assert.doesNotMatch(page.textContent, /undefined|NaN|\[object/, key);
    if (tab === 'bestiary') for (const el of page.querySelectorAll('.drop-rate')) assert.match(el.textContent, /^[\d.]+%$/, key);
    for (const l of page.querySelectorAll('.link-chip')) if (l.dataset.tab) pending.push([l.dataset.tab, l.dataset.target]);
  }
  t.diagnostic(seen.size + ' records followed ' + JSON.stringify(counts));
});
