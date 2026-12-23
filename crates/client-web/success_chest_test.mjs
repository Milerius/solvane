import { test } from 'node:test';
import assert from 'node:assert/strict';
import { setImmediate as flush } from 'node:timers/promises';
import { fixture, hero } from './test/fixture.mjs';
import { paid, sheet } from './test/prestige_book.mjs';

async function chest(book) {
  let expire;
  const f = await fixture(hero, 0, undefined, undefined, { setTimeout: fn => { expire = fn; return 1; } });
  f.get('char-modal').close();
  f.prestige.book = book;
  await f.hud.prestige.refresh();
  await flush();
  return { ...f, expire: () => expire(), posts: () => f.prestige.calls.filter(c => c.method === 'POST') };
}

test('the docked chest counts waiting receipts and Trivet props the lid in the worn hat', async () => {
  const f = await chest(sheet()), { get, hud, prestige } = f;
  const prop = () => get('chest-art').firstElementChild.getAttribute('data-prop');
  assert.equal(get('quick-claim-chest').hidden, false);
  assert.equal(get('chest-count').hidden, true);
  assert.equal(prop(), 'none');
  // Before Trivet has turned up, a brass tack does the work.
  prestige.book = sheet({ ready: ['crypt'] });
  await hud.prestige.refresh();
  assert.equal(prop(), 'tack');
  prestige.book = sheet({ ready: ['crypt', 'belfry'], reach: ['dossier_trivet'], open: ['teapot_lid'], wear: { trivet_hat: 'teapot_lid' } });
  await hud.prestige.refresh();
  assert.equal(prop(), 'trivet');
  assert.equal(get('chest-art').querySelectorAll('g').find(g => g.getAttribute('data-hat')).getAttribute('data-hat'), 'teapot_lid');
  assert.equal(get('chest-count').textContent, '2');
  assert.equal(get('quick-claim-chest').getAttribute('aria-label'), 'Success chest. Waiting: 2');
});

test('one Claim pays one row, Claim All pays the rest, and both use the authenticated route once', async () => {
  const f = await chest(sheet({ ready: ['crypt', 'belfry', 'ladder_50'], points: 55 }));
  const { get, state, prestige, posts, game } = f, wallets = [];
  game.wallet = coins => wallets.push(coins);
  get('quick-claim-chest').click();
  assert.equal(get('quick-claim-drawer').hidden, false);
  assert.equal(get('drawer-list').children.length, 3);
  assert.match(get('drawer-list').textContent, /Silent Crypt.*20 pts.*Keeper of Silence.*Belfry Archon.*50 point milestone.*Road Sleeper/);
  assert.doesNotMatch(get('drawer-list').textContent, /undefined|NaN|null/);
  assert.equal(get('drawer-claim').textContent, 'Claim All (3)');

  const wait = Promise.withResolvers();
  prestige.replies.push(wait.promise);
  const first = get('drawer-list').children[0].querySelector('button'), pending = first.click();
  await flush();
  first.click();
  assert.equal(get('drawer-claim').disabled, true);
  wait.resolve(paid(sheet({ ready: ['belfry', 'ladder_50'], paid: ['crypt'], points: 55 }), ['crypt'], { points: 20, xp: 100, sunmarks: 25 }));
  await pending;
  assert.deepEqual(posts().map(c => [c.url, c.auth, c.body]),
    [['/api/successes/claim', 'Bearer test', { character_id: 7, id: 'crypt' }]]);
  assert.equal(state.character.kamas, 50);
  assert.match(get('drawer-note').textContent, /Silent Crypt.*\+100 XP.*\+25 Sunmarks/);

  prestige.replies.push(paid(sheet({ paid: ['crypt', 'belfry', 'ladder_50'], points: 55 }), ['belfry', 'ladder_50'], { points: 35, xp: 100, sunmarks: 175 }));
  await get('drawer-claim').click();
  assert.deepEqual(posts().at(-1).body, { character_id: 7, claim_all: true });
  assert.deepEqual(wallets, [50n, 200n]);
  assert.equal(get('drawer-claim').disabled, true);
  assert.match(get('drawer-list').textContent, /lid is down/);
  assert.equal(get('chest-count').hidden, true);
});

test('a lost or refused claim says so, reads the truth again and pays nothing locally', async () => {
  const f = await chest(sheet({ ready: ['crypt'] })), { get, state, prestige, replies, posts, game } = f;
  get('quick-claim-chest').click();
  prestige.replies.push(Error('lost'));
  replies.push({ characters: [{ ...hero, kamas: 50 }] });
  prestige.book = sheet({ paid: ['crypt'], points: 20 });
  await get('drawer-claim').click();
  // It had settled before the reply was lost: the wallet follows the server.
  assert.equal(state.character.kamas, 50);
  assert.equal(get('drawer-claim').disabled, true);
  assert.match(get('drawer-note').textContent, /Nothing was lost/);

  prestige.book = sheet({ ready: ['belfry'] });
  await f.hud.prestige.refresh();
  prestige.replies.push({ refused: 409, reason: 'success_locked' });
  await get('drawer-claim').click();
  assert.equal(state.character.kamas, 50);
  prestige.replies.push(paid({ ...sheet(), character_id: 9 }, ['belfry'], { points: 1, xp: 1, sunmarks: 1 }));
  await get('drawer-claim').click();
  assert.equal(state.character.kamas, 50);
  const sent = posts().length;
  game.online = () => false;
  await get('drawer-claim').click();
  assert.equal(posts().length, sent);
  assert.match(get('drawer-note').textContent, /Reconnect/);
  // Offline or not, the drawer always closes.
  assert.equal(f.hud.chest.escape(), true);
  assert.equal(get('quick-claim-drawer').hidden, true);
});

test('a toast announces only new receipts, never old ones, and hides by itself', async () => {
  const f = await chest(sheet({ ready: ['crypt'] })), { get, hud, prestige, app } = f, toast = get('world-success-toast');
  const cues = [];
  app.bus.on('AudioCue', cue => cues.push(cue));
  hud.chest.frame();
  assert.equal(toast.hidden, true);
  prestige.book = sheet({ ready: ['crypt', 'belfry'] });
  await hud.prestige.refresh();
  hud.chest.frame();
  assert.equal(toast.hidden, false);
  assert.match(get('success-news').textContent, /Success earned.*Belfry Archon.*35 pts/);
  assert.deepEqual(cues, ['ui_bell_confirm']);
  prestige.replies.push(paid(sheet({ ready: ['crypt'], paid: ['belfry'] }), ['belfry'], { points: 35, xp: 100, sunmarks: 25 }));
  await get('success-news-claim').click();
  assert.deepEqual(f.posts().at(-1).body, { character_id: 7, id: 'belfry' });
  f.expire();
  assert.equal(toast.hidden, true);
  hud.chest.frame();
  assert.equal(toast.hidden, true);
});

test('quiet beats, combat and open windows hold the celebration until the hero has walked away', async () => {
  const f = await chest(sheet()), { get, hud, prestige, app, env } = f;
  const toast = get('world-success-toast'), chestButton = get('quick-claim-chest'), body = env.document.body;
  const at = (x, z) => app.bus.emit('ListenerChanged', { x, z, yawRad: 0 });
  at(1, 1);
  app.bus.emit('QuestCompleted', 'Q3.1');
  assert.equal(body.dataset.quietSceneHold, 'true');
  prestige.book = sheet({ ready: ['crypt'] });
  await hud.prestige.refresh();
  at(3, 1);
  hud.chest.frame();
  assert.equal(toast.hidden, true);
  assert.equal(chestButton.classList.contains('glow'), false);
  assert.equal(get('chest-count').textContent, '1');
  at(4.5, 1);
  body.classList.toggle('combat', true);
  hud.chest.frame();
  assert.equal(toast.hidden, true);
  body.classList.toggle('combat', false);
  get('quest-modal').showModal();
  hud.chest.frame();
  assert.equal(toast.hidden, true);
  get('quest-modal').close();
  hud.chest.frame();
  assert.equal(body.dataset.quietSceneHold, undefined);
  assert.equal(toast.hidden, false);
  assert.equal(chestButton.classList.contains('glow'), true);
  // A later beat puts an open toast and drawer away at once.
  app.bus.emit('QuietScene', true);
  hud.chest.frame();
  assert.equal(toast.hidden, true);
});

test('an unreachable ledger leaves a working chest with a retry, and a new hero starts clean', async () => {
  const f = await fixture(), { get, hud, prestige, state } = f;
  assert.equal(get('quick-claim-chest').hidden, false);
  get('quick-claim-chest').click();
  assert.match(get('drawer-list').textContent, /Progress unavailable.*Try again/);
  prestige.book = sheet({ ready: ['crypt'] });
  await get('drawer-list').querySelector('button').click();
  assert.equal(get('chest-count').textContent, '1');
  prestige.book = null;
  state.character = { ...hero, char_id: 8 };
  hud.enter();
  assert.equal(get('chest-count').hidden, true);
  assert.equal(get('quick-claim-drawer').hidden, true);
  await flush();
  for (const bad of [{ character_id: 9 }, { points: -1 }, { titles: [{ id: 'x' }] }, { ladder: {} }, { active_title_id: 4 }, { unclaimed: [1] }]) {
    assert.throws(() => f.app.readPrestige({ ...sheet(), ...bad }, 7));
  }
});
