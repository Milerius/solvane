import { test } from 'node:test';
import assert from 'node:assert/strict';
import { setImmediate as flush } from 'node:timers/promises';
import { fixture, hero, lorePack, css } from './test/fixture.mjs';
import { sheet } from './test/prestige_book.mjs';

const pieces = ['left-wing', 'right-wing', 'crest', 'pendant', 'ribbon'];
const parts = svg => svg.querySelectorAll('g').map(g => g.getAttribute('data-piece')).filter(Boolean).sort();

test('all fourteen ornaments have five distinct pieces and match the served catalog', async () => {
  const { app } = await fixture(), pack = lorePack('en'), seen = new Set();
  assert.deepEqual([...app.ornamentIds].sort(), Object.keys(pack.ornaments).sort());
  assert.deepEqual([...app.hatIds].sort(), Object.keys(pack.trivet_hats).sort());
  for (const id of app.ornamentIds) {
    const art = app.ornament(id);
    assert.deepEqual(parts(art), [...pieces].sort(), id);
    assert.equal(art.getAttribute('aria-hidden'), 'true');
    for (const name of ['left-wing', 'crest', 'pendant']) {
      const piece = art.querySelectorAll('g').find(g => g.getAttribute('data-piece') === name);
      assert.ok(piece.children.length, id + ' ' + name);
      seen.add(name + piece.children.map(p => p.getAttribute('d')).join());
    }
    for (const path of art.querySelectorAll('path')) {
      assert.match(path.getAttribute('d'), /^M[-\d. a-zA-Z]+$/, id);
      assert.doesNotMatch(path.getAttribute('d'), /undefined|NaN/);
    }
  }
  assert.equal(seen.size, 42, 'every wing, crest and pendant is its own drawing');
  assert.equal(app.ornament('made_up'), undefined);
  for (const hat of app.hatIds) assert.equal(app.trivet(hat).getAttribute('data-hat'), hat);
  assert.equal(app.trivet(null).getAttribute('data-hat'), undefined);
});

test('the ladder shows thirteen rungs with exact points, rewards and claims, and pays from its row', async () => {
  const { get, hud, prestige, replies, app } = await fixture();
  prestige.book = sheet({ points: 120, ready: ['ladder_100'], paid: ['ladder_50'] });
  await hud.prestige.refresh();
  get('achievements-modal').showModal();
  replies.push({ character_id: 7, active_title: null, points: 0, titles: [], achievements: [] }, { monsters: [], families: [] });
  void hud.achievements(1);
  await flush();
  const rungs = get('success-ladder').querySelectorAll('.rung');
  assert.equal(get('success-register').hidden, true);
  assert.deepEqual(rungs.map(r => r.dataset.state), ['claimed', 'ready', ...Array(11).fill('locked')]);
  assert.match(rungs[0].textContent, /50 pts.*\+150 Sunmarks.*Road Sleeper/);
  assert.match(rungs[12].textContent, /2500 pts.*Off Duty/);
  assert.equal(rungs[1].querySelector('svg').getAttribute('data-ornament'), 'second_leaf');
  assert.match(get('success-ladder').textContent, /120 Success Points.*80 points to the next milestone/);
  assert.equal(get('success-ladder').querySelector('.road-row').dataset.success, 'crypt');
  assert.match(get('success-ladder').textContent, /Farther along the road/);
  assert.doesNotMatch(get('success-ladder').textContent, /undefined|NaN/);
  prestige.replies.push({ refused: 503 });
  await rungs[1].querySelector('.claimable').click();
  assert.deepEqual(prestige.calls.find(c => c.method === 'POST').body, { character_id: 7, id: 'ladder_100' });
  assert.match(get('ladder-note').textContent, /Nothing was lost/);
  assert.ok(app);
});

test('the wardrobe previews anything, wears only what is unlocked and updates every plate', async () => {
  const { get, hud, prestige, replies, state } = await fixture();
  const open = ['skyfarer', 'wet_step', 'thimble'];
  prestige.book = sheet({ open });
  await hud.prestige.refresh();
  get('achievements-modal').showModal();
  replies.push({ character_id: 7, active_title: null, points: 0, titles: [], achievements: [] }, { monsters: [], families: [] });
  void hud.achievements(2);
  await flush();
  const wardrobe = get('success-wardrobe');
  const pick = id => wardrobe.querySelectorAll('.cosmetic').find(el => el.dataset.cosmetic === id);
  const wear = slot => wardrobe.querySelectorAll('button').find(el => el.id === 'wear-' + slot);
  const posts = () => prestige.calls.filter(c => c.method === 'POST');
  assert.equal(wardrobe.querySelectorAll('.cosmetic').length, 30 + 14 + 5);
  pick('second_leaf').click();
  assert.equal(wardrobe.querySelector('.worn-plate').dataset.ornament, 'second_leaf');
  assert.equal(wear('ornament').disabled, true);
  assert.equal(posts().length, 0);
  pick('wet_step').click();
  prestige.replies.push(sheet({ open, wear: { ornament: 'wet_step' } }));
  await wear('ornament').click();
  assert.deepEqual([posts()[0].url, posts()[0].body], ['/api/prestige/equip', { character_id: 7, slot: 'ornament', id: 'wet_step' }]);
  assert.equal(state.character.active_ornament_id, 'wet_step');
  assert.equal(get('sheet-plate').hidden, false);
  assert.equal(get('sheet-plate').querySelector('.worn-plate').dataset.ornament, 'wet_step');
  pick('skyfarer').click();
  prestige.replies.push(sheet({ open, wear: { ornament: 'wet_step', title: 'skyfarer' } }));
  await wear('title').click();
  assert.equal(state.character.active_title, 'Skyfarer');
  assert.match(get('hero-plate').textContent, /Mira.*Skyfarer/);
  prestige.replies.push(sheet({ open, wear: { title: 'skyfarer' } }));
  await wear('ornament').click();
  assert.deepEqual(posts().at(-1).body, { character_id: 7, slot: 'ornament', id: null });
  assert.equal(get('sheet-plate').hidden, true);
  // A refused change keeps what was worn.
  pick('thimble').click();
  prestige.book = sheet({ open, wear: { title: 'skyfarer' } });
  prestige.replies.push({ refused: 403, reason: 'cosmetic_locked' });
  await wear('trivet_hat').click();
  assert.equal(state.character.active_trivet_hat_id, null);
  assert.match(get('wardrobe-note').textContent, /could not be changed/);
});

test('the overworld nameplate disappears in combat, dialogs and maps and follows zoom', async () => {
  const worn = { ...hero, active_title: 'Skyfarer', active_ornament_id: 'wet_step', active_trivet_hat_id: 'cork' };
  const { get, hud, env, app } = await fixture(worn), plate = get('hero-plate'), body = env.document.body;
  get('char-modal').close();
  hud.plates.frame();
  assert.equal(plate.hidden, false);
  assert.match(plate.textContent, /Mira.*Skyfarer/);
  assert.ok(plate.querySelectorAll('svg').some(el => el.getAttribute('data-hat') === 'cork'));
  const home = parseFloat(plate.style.top);
  assert.ok(home > 20 && home < 50, plate.style.top);
  get('world-canvas').onwheel({ deltaY: -400, deltaMode: 0 });
  hud.plates.frame();
  assert.ok(parseFloat(plate.style.top) < home, 'closer camera lifts the plate');
  for (const state of ['combat', 'fitting', 'arriving']) {
    body.classList.toggle(state, true);
    hud.plates.frame();
    assert.equal(plate.hidden, true, state);
    body.classList.toggle(state, false);
  }
  get('quest-modal').showModal();
  hud.plates.frame();
  assert.equal(plate.hidden, true);
  get('quest-modal').close();
  hud.plates.frame();
  assert.equal(plate.hidden, false);
  // The stylesheet repeats the rule, so a stalled frame loop cannot leave it up.
  assert.match(css, /body:is\(\.combat,\.fitting,\.arriving\) :is\(#hero-plate/);
  assert.ok(app.headLine(7.5, .6) < app.headLine(25, .6));
});

test('a title from the road passes the register, an unearned register title does not', async () => {
  const { app } = await fixture();
  const row = { id: 'skiff', category: 'exploration', name: 'Skiff', description: 'Sail', xp: 1, sunmarks: 1, points: 10,
    claimed: false, unlocked_at: null, title: 'Skyfarer' };
  const ledger = { character_id: 7, points: 0, titles: [], achievements: [row], active_title: 'Road Sleeper' };
  assert.equal(app.readLedger(ledger, 7, ['Road Sleeper']), ledger);
  assert.throws(() => app.readLedger(ledger, 7));
  assert.throws(() => app.readLedger({ ...ledger, active_title: 'Skyfarer' }, 7, ['Skyfarer']));
});
