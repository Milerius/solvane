// Earned ornaments and titles over the heads of other players (ADR-0042).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { fixture, css, lorePack } from './test/fixture.mjs';

const pieces = ['left-wing', 'right-wing', 'crest', 'pendant', 'ribbon'];

async function plaza() {
  const f = await fixture(), pack = lorePack('en');
  f.get('char-modal').close();
  const code = (kind, id) => pack[kind + '_ids'].indexOf(id) + 1;
  const crowd = { rows: [] };
  f.game.peer_plates = () => crowd.rows.map(r => r.join(' ') + '\n').join('');
  return { ...f, pack, code, crowd, layer: f.get('peer-plates'), paint: () => f.hud.peers() };
}

test('a neighbor wears the five-piece ornament and the title they earned', async () => {
  const { layer, paint, code, crowd } = await plaza();
  crowd.rows = [['18446744073709551615', 400, 220, code('ornament', 'wet_step'), code('title', 'good_neighbor'), 'Ada of the Long Road']];
  paint();
  assert.equal(layer.children.length, 1);
  const plate = layer.children[0];
  assert.equal(plate.dataset.ornament, 'wet_step');
  assert.deepEqual(plate.querySelectorAll('g').map(g => g.getAttribute('data-piece')).filter(Boolean).sort(), [...pieces].sort());
  assert.match(plate.textContent, /Ada of the Long Road.*Good Neighbor/);
  assert.match(plate.style.transform, /translate\(400px,220px\)/);
  crowd.rows[0][1] = 410;
  paint();
  assert.equal(layer.children[0], plate, 'moving does not redraw the art');
  assert.match(plate.style.transform, /translate\(410px,220px\)/);
});

test('either socket works alone and a change redraws only that neighbor', async () => {
  const { layer, paint, code, crowd } = await plaza();
  crowd.rows = [['8', 100, 100, 0, code('title', 'skyfarer'), 'Bo'], ['9', 200, 100, code('ornament', 'six_seams'), 0, 'Cy']];
  paint();
  const [bo, cy] = layer.children;
  assert.equal(bo.dataset.ornament, undefined);
  assert.match(bo.textContent, /Bo.*Skyfarer/);
  assert.equal(cy.dataset.ornament, 'six_seams');
  assert.equal(cy.querySelectorAll('small').length, 0);
  crowd.rows[1][3] = code('ornament', 'second_leaf');
  paint();
  assert.equal(layer.children[0], bo);
  assert.equal(layer.children.find(p => p.textContent.includes('Cy')).dataset.ornament, 'second_leaf');
  assert.equal(layer.children.length, 2);
  crowd.rows.shift();
  paint();
  assert.equal(layer.children.length, 1);
  assert.match(layer.textContent, /Cy/);
});

test('every code of the catalog resolves and a newer one stays a plain name', async () => {
  const { layer, paint, pack, crowd, app } = await plaza();
  assert.deepEqual([...pack.ornament_ids].sort(), [...app.ornamentIds].sort());
  assert.deepEqual([...pack.title_ids].sort(), Object.keys(pack.titles).sort());
  for (const [i, id] of pack.title_ids.entries()) {
    crowd.rows = [['8', 1, 1, 0, i + 1, 'Bo']];
    paint();
    assert.equal(layer.children[0].querySelector('small').textContent, pack.titles[id]);
  }
  crowd.rows = [['8', 1, 1, 250, 250, 'Bo']];
  paint();
  assert.equal(layer.textContent, 'Bo');
});

test('peer plates leave in combat, dialogs and maps, and follow the language', async () => {
  const { layer, paint, code, crowd, env, get, app, hud } = await plaza();
  crowd.rows = [['8', 100, 100, 1, code('title', 'skyfarer'), 'Bo']];
  paint();
  const first = layer.children[0];
  for (const state of ['combat', 'fitting', 'arriving']) {
    env.document.body.classList.toggle(state, true);
    paint();
    assert.equal(layer.children.length, 0, state);
    env.document.body.classList.toggle(state, false);
    paint();
    assert.equal(layer.children.length, 1);
  }
  get('quest-modal').showModal();
  paint();
  assert.equal(layer.children.length, 0);
  get('quest-modal').close();
  paint();
  const english = layer.children[0];
  assert.notEqual(english, first);
  get('language').value = 'fr';
  hud.prestige.sheet();
  await new Promise(setImmediate);
  await new Promise(setImmediate);
  paint();
  assert.match(layer.textContent, new RegExp(lorePack('fr').titles.skyfarer));
  assert.ok(app);
});

test('worn plates share no class with the health plates of a fight', async () => {
  const { app } = await plaza();
  const worn = app.nameplate({ ornament: 'wet_step', name: 'Bo', title: 'Skyfarer' });
  assert.equal(worn.className, 'worn-plate');
  // The fight stylesheet hides every small text of its own plates.
  assert.match(css, /\.nameplate small\{[^}]*display:none/);
  const shared = css.split('/* Five-piece nameplates.')[1];
  assert.doesNotMatch(shared, /\.nameplate[^-]/);
  assert.match(css, /#peer-plates,#join-bubbles\{[^}]*pointer-events:none/);
  assert.match(css, /body:is\(\.combat,\.fitting,\.arriving\) :is\([^)]*#peer-plates/);
});
