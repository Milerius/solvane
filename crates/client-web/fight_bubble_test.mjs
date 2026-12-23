// Group fight bubbles over open-world battles that still take allies (ADR-0042).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { fixture, css, html, read } from './test/fixture.mjs';

/** One pack in its placement phase, seen by a hero who is not part of it. */
async function road(over = {}) {
  const f = await fixture(), { game, get } = f;
  get('char-modal').close();
  const fight = { rows: [[19, 640, 300, 1, 268]], joinable: true, engaged: [], near: true, names: 0 };
  Object.assign(game, {
    fight_bubbles: () => Int32Array.from(fight.rows.flat()),
    patrol_info: id => { fight.names++; return 'Pack ' + id + '\nTide-Sentinel 3 2\nChalk Beetle 2 8\n30 5'; },
    pack_status: id => id === 255 ? [] : [id, 0, 1, 268, +fight.joinable, 0, 0, 0, +fight.near],
    engage: id => { fight.engaged.push(id); return fight.near; }, ...over
  });
  const layer = get('join-bubbles'), wheel = f.app.packWheel(game, () => {});
  return { ...f, fight, layer, wheel, paint: () => f.hud.fights() };
}

test('a joinable fight shows its pack, level, allies, countdown and one join button', async () => {
  const { layer, paint, fight } = await road();
  paint();
  assert.equal(layer.children.length, 1);
  const bubble = layer.children[0];
  assert.equal(Number(bubble.dataset.mob), 19);
  assert.match(bubble.textContent, /Pack 19.*Lv\. 5.*1\/4.*27s.*Join Fight/);
  assert.equal(bubble.querySelectorAll('svg').length, 1, 'crossed swords');
  assert.equal(bubble.querySelectorAll('button').length, 1);
  assert.match(bubble.style.transform, /translate\(640px,300px\)/);
  assert.equal(bubble.querySelector('button').getAttribute('aria-label'), 'Join Fight · Pack 19 · Lv. 5 · Allies 1/4');
  // Position and clock move on their own. The words are written once.
  fight.rows = [[19, 700, 310, 1, 42]];
  paint();
  assert.equal(layer.children[0], bubble);
  assert.match(bubble.style.transform, /translate\(700px,310px\)/);
  assert.match(bubble.textContent, /5s/);
  assert.equal(fight.names, 1);
  fight.rows = [[19, 700, 310, 3, 42]];
  paint();
  assert.match(bubble.textContent, /3\/4/);
  assert.match(bubble.querySelector('button').getAttribute('aria-label'), /Allies 3\/4/);
});

test('several fights keep their own bubbles and each one leaves with its fight', async () => {
  const { layer, paint, fight, env, get } = await road();
  fight.rows = [[0, 100, 100, 1, 300], [20, 500, 200, 2, 90]];
  paint();
  const ids = () => layer.children.map(b => Number(b.dataset.mob));
  assert.deepEqual(ids(), [0, 20]);
  const second = layer.children[1];
  fight.rows.shift();
  paint();
  assert.deepEqual(ids(), [20]);
  assert.equal(layer.children[0], second);
  for (const state of ['combat', 'fitting', 'arriving']) {
    env.document.body.classList.toggle(state, true);
    paint();
    assert.equal(layer.children.length, 0, state);
    env.document.body.classList.toggle(state, false);
    paint();
    assert.equal(layer.children.length, 1);
  }
  get('map').classList.toggle('visible', true);
  paint();
  assert.equal(layer.children.length, 0);
  get('map').classList.toggle('visible', false);
  fight.rows = [];
  paint();
  assert.equal(layer.children.length, 0, 'the fight has started');
});

test('Join Fight sends the join from where the hero stands or walks up first', async () => {
  const { layer, paint, fight, wheel } = await road();
  paint();
  layer.children[0].querySelector('button').click();
  assert.deepEqual(fight.engaged, []);
  wheel(false, 1000);
  assert.deepEqual(fight.engaged, [19], 'the very next frame');
  wheel(false, 5000);
  assert.deepEqual(fight.engaged, [19], 'once');
  fight.near = false;
  layer.children[0].querySelector('button').click();
  const start = performance.now();
  wheel(false, start);
  wheel(false, start + 500);
  assert.equal(fight.engaged.length, 3, 'still walking');
  // The last seat went to somebody else. Never start a private fight instead.
  fight.joinable = false;
  wheel(false, start + 1000);
  fight.near = fight.joinable = true;
  wheel(false, start + 1500);
  assert.equal(fight.engaged.length, 3);
});

test('the reach panel leaves joining to the bubble and keeps spectating', async () => {
  const { paint, game, get, app, fight } = await road();
  game.public_round = () => [];
  let watch = 1;
  game.pack_status = () => [19, 0, 1, 268, 1, watch, 0, 0, 1];
  paint();
  const panel = get('fight-bubble'), labels = () => panel.querySelectorAll('button').map(b => b.textContent);
  app.fightBubble(game)(false);
  assert.deepEqual(labels(), ['Spectate']);
  watch = 0;
  app.fightBubble(game)(false);
  assert.equal(panel.hidden, true);
  // Behind the camera there is no bubble, so the panel offers the seat itself.
  fight.rows = [];
  paint();
  app.fightBubble(game)(false);
  assert.deepEqual(labels(), ['Join Fight']);
});

test('only the button takes the pointer and every language has its words', () => {
  assert.match(html, /<div id="join-bubbles"/);
  assert.match(css, /#peer-plates,#join-bubbles\{[^}]*pointer-events:none/);
  const rules = [...css.matchAll(/([^{}]*join-bubble[^{}]*)\{([^}]*pointer-events:auto[^}]*)\}/g)].map(m => m[1].trim());
  assert.deepEqual(rules, ['.join-bubble button']);
  assert.match(css, /body:is\(\.combat,\.fitting,\.arriving\) :is\([^)]*#join-bubbles/);
  const words = ['en', 'fr', 'es', 'pt', 'ja'].map(code => {
    const file = read('../i18n/locales/' + code + '.ftl');
    return ['fight_join', 'fight_allies'].map(key => new RegExp('^' + key + ' = (.+)$', 'm').exec(file)?.[1]);
  });
  assert.ok(words.flat().every(Boolean));
  assert.equal(new Set(words.map(w => w[0])).size, 5);
});
