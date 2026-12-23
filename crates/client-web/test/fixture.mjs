import { registerHooks } from 'node:module';
import { after, afterEach } from 'node:test';
import { sections } from '../static/js/templates.js';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { setImmediate as flush } from 'node:timers/promises';
export const { stands } = JSON.parse(readFileSync(new URL('./quest_catalog.json', import.meta.url), 'utf8'));

const read = file => readFileSync(new URL('../' + file, import.meta.url), 'utf8');
const html = read('index.html').replace(/<template id="slot-(\w+)"><\/template>/g, (_, id) => sections[id]);
const css = [...html.matchAll(/href="\.\/(css\/\w+\.css)\?v=32"/g)].map(([, file]) => read('static/' + file)).join('\n');
const labels = new Map([...read('../i18n/locales/en.ftl').matchAll(/^(\w+) = (.*)$/gm)]
  .map(([, key, value]) => [key, value]));
// Each fixture boots a separate ES module graph. Only the generated WASM
// bindings are mocked. Node links and evaluates the actual production imports.
let fixtureId = 0;
const staticRoot = new URL('../static/js/', import.meta.url).href;
const hooks = registerHooks({
  resolve(specifier, context, next) {
    if (specifier.endsWith('/client_web.js?v=32')) {
      const mock = `export const {translate, swatches, class_spell_previews} = globalThis;
        export const starter_equipment = () => new Uint8Array(4), class_spell_name_key = () => '';`;
      return { shortCircuit: true, url: 'data:text/javascript,' + encodeURIComponent(mock) + '#' + fixtureId };
    }
    const result = next(specifier, context);
    if (result.url.startsWith(staticRoot)) result.url += '#' + fixtureId;
    return result;
  }
});
after(() => hooks.deregister());

const originalGlobals = new Map();
afterEach(async () => {
  // Let background reads settle while their document still exists.
  for (let i = 0; i < 3; i++) await flush();
  for (const [key, descriptor] of originalGlobals) {
    if (descriptor) Object.defineProperty(globalThis, key, descriptor);
    else delete globalThis[key];
  }
  originalGlobals.clear();
});

async function loadFrontend(env) {
  for (const key of Object.keys(env)) {
    if (!originalGlobals.has(key)) originalGlobals.set(key, Object.getOwnPropertyDescriptor(globalThis, key));
  }
  // Node's lazy localStorage setter retains its value even after restoring
  // the accessor. Shadow it so each test gets its own character filters.
  Object.defineProperties(globalThis, Object.getOwnPropertyDescriptors(env));
  fixtureId++;
  const modules = ['state', 'terrain', 'mounts', 'ui/stables', 'api', 'assets', 'session', 'ui/bestiary', 'ui/hud', 'ui/character', 'ui/combat',
    'ui/order_profile', 'ui/spell_rules', 'ui/spell_grid', 'ui/spell_art', 'ui/spell_rehearsal',
    'ui/compass', 'ui/continent', 'ui/poi', 'ui/chart_marks', 'ui/cartography', 'ui/deck', 'ui/paperdoll', 'ui/dungeon_room', 'ui/dungeon', 'ui/formation', 'ui/targets', 'ui/packs', 'ui/timeline', 'ui/plates', 'ui/states', 'ui/inspection', 'ui/fight_controls', 'ui/cinematics', 'ui/environment', 'ui/achievements', 'ui/success_cards', 'ui/ornaments', 'ui/prestige', 'ui/success_chest', 'ui/wardrobe', 'ui/nameplate', 'ui/peer_plates', 'ui/join_bubbles', 'ui/grimoire', 'ui/library', 'ui/links', 'ui/speech', 'audio/voices', 'audio/deck', 'ui/navigation', 'ui/items', 'ui/dialogue','ui/mainland', 'ui/fitting', 'ui/windows', 'ui/auth', 'ui/atelier_wm', 'ui/catalog', 'ui/atelier_copy', 'ui/turntable', 'ui/wearables', 'ui/characteristics', 'ui/codex', 'ui/inventory', 'ui/sets', 'ui/social_auth', 'auth/privy'];
  const loaded = await Promise.all(modules.map(file => import(staticRoot + file + '.js?v=32')));
  return Object.assign({}, ...loaded);
}

// Only the element operations used by the HUD. Build the tree from the real markup
// so missing bindings and misplaced elements fail the same tests as bad receipts.
class Element {
  children = [];
  dataset = {};
  style = { setProperty(key, value) { this[key] = value; } };
  attributes = {};
  className = '';
  classList = {
    contains: key => this.className.split(' ').includes(key),
    toggle: (key, on) => {
      const names = new Set(this.className.split(' '));
      if (on) names.add(key);
      else names.delete(key);
      this.className = [...names].join(' ');
    }
  };
  matches(selector) { return selector.split(',').some(s => s.startsWith('.') && this.classList.contains(s.slice(1))); }
  constructor(tag) { this.tag = tag; if(tag==='dialog') this.open=false; }
  show() { this.open=true; }
  setPointerCapture(id) { this.captured=id; }
  closest(selector) { return selector===this.tag?this:this.parentElement?.closest(selector); }
  get firstElementChild() { return this.children[0]; }
  get lastElementChild() { return this.children.at(-1); }
  get textContent() { return this.children.map(el => el.textContent ?? el).join(''); }
  set textContent(value) { this.replaceChildren(...(value === '' ? [] : [String(value)])); }
  appendChild(item) { this.append(item); return item; }
  prepend(...items) { this.children.unshift(...items); }
  append(...items) {
    for (const item of items) {
      if (item instanceof Element) {
        item.remove();
        item.parentElement = this;
      }
      this.children.push(item);
    }
  }
  remove() {
    const siblings = this.parentElement?.children;
    if (siblings?.includes(this)) siblings.splice(siblings.indexOf(this), 1);
    this.parentElement = null;
  }
  insertBefore(el, next) {
    el.remove();
    el.parentElement = this;
    this.children.splice(this.children.indexOf(next), 0, el);
  }
  after(el) { this.parentElement.append(el); }
  set innerHTML(content) { parseElements(this, content); }
  replaceChildren(...items) { this.children = items; }
  setAttribute(name, value) { this.attributes[name] = String(value); }
  hasAttribute(name) {return this.attributes[name] !== undefined;}
  getAttribute(name) { return this.attributes[name]; }
  removeAttribute(name) { delete this.attributes[name]; }
  toggleAttribute(name, on) { this[name] = on; }
  addEventListener(name, fn) { this['on' + name] = fn; }
  focus() {}
  contains(el) { return el===this || [...this.descendants()].includes(el); }
  close() { this.open = false; }
  showModal() { this.open = true; }
  click() { if (!this.disabled) return this.onclick?.(); }
  *descendants() {
    for (const child of this.children) {
      if (!(child instanceof Element)) continue;
      yield child;
      yield* child.descendants();
    }
  }
  querySelectorAll(selector) {
    return [...this.descendants()].filter(el => {
      if (selector === '.panel-heading button[data-label="close"]') return el.tag==='button' && el.dataset.label==='close';
      if (selector === 'dialog[open]:not(.atelier-panel)') return el.tag==='dialog' && el.open && !el.classList.contains('atelier-panel');
      if (selector === 'dialog.ledger') return el.tag==='dialog' && el.getAttribute('class')?.split(' ').includes('ledger');
      if (selector === '[data-caption]') return el.dataset.caption !== undefined;
      if (selector === '[data-socket]') return el.dataset.socket !== undefined;
      if (selector.startsWith('button[aria-controls="')) return el.tag==='button' && el.getAttribute('aria-controls')===selector.split('"')[1];
      if (selector === 'button:not([hidden])') return el.tag === 'button' && !el.hidden;
      if (selector.startsWith('.')) return el.classList.contains(selector.slice(1));
      return el.tag === selector;
    });
  }
  querySelector(selector) { return this.querySelectorAll(selector)[0]; }
}

function parseElements(root, content, ids = new Map()) {
  const stack = [root];
  for (const [, end, tag, attrs] of content.matchAll(/<(\/?)([\w-]+)([^>]*)>/g)) {
    if (end) { stack.pop(); continue; }
    const el = new Element(tag);
    stack.at(-1).append(el);
    for (const [, key, value] of attrs.matchAll(/([\w-]+)="([^"]*)"/g)) {
      if (key === 'class') el.className=value;
      if (key === 'id') {
        el.id=value;
        assert.ok(!ids.has(value), 'Duplicate HUD id ' + value);
        ids.set(value, el);
      }
      if (key.startsWith('data-')) el.dataset[key.slice(5)] = value;
      el.setAttribute(key, value);
    }
    el.hidden = /\shidden\b/.test(attrs);
    if (!attrs.endsWith('/') && !['input', 'br', 'img', 'hr'].includes(tag)) stack.push(el);
  }
}

// Panels mount ids of their own after boot and replace them on every paint.
function mounted(body, id) {
  const el = [...body.descendants()].find(el => el.id === id);
  if (el) Object.defineProperty(el, 'isConnected', { configurable: true, get: () => [...body.descendants()].includes(el) });
  return el;
}

function markup() {
  const ids = new Map(), body = new Element('body');
  parseElements(body, html.split('<body data-screen="auth">')[1].split('<script')[0], ids);
  body.dataset.screen = 'world';
  ids.get('language').value = 'en';
  return { body, querySelector: selector => selector.startsWith('dialog[open]') ?
    [...ids.values()].find(el => el.tag === 'dialog' && el.open && (!selector.includes(':not') || !el.classList.contains('atelier-panel'))) : body.querySelector(selector),
    getElementById: id => ids.get(id) ?? mounted(body, id), createElement: tag => new Element(tag),
    createElementNS: (_, tag) => new Element(tag),
    querySelectorAll: selector => selector.startsWith('#mmorpg-dock') ? ids.get('mmorpg-dock').children : body.querySelectorAll(selector) };
}

const helm = { id: 'helm_sun_crest', kind: 'gear', slot: 'head', name: 'Sun-Crested Helm',
  rarity: 'common', piece_index: 1, stats: { max_hp: 15, lock: 4 }, drop_region: 'Valdoria',
  desc: 'A bronze crest worn by the shrine guard.' };
const crown = { ...helm, id: 'helm_astral_crown', name: 'Astral Crown', rarity: 'rare',
  piece_index: 2, stats: { max_hp: 10, tide_pct: 6, dodge: 4 }, drop_region: 'Solmere',
  desc: 'Pearls trace the stars above Solmere.' };
const herb = { id: 'mat_ley_herb', kind: 'material', slot: null, name: 'Ley Herb', rarity: 'common',
  piece_index: 0, stats: {}, desc: 'Picked along the shrine paths.', drop_region: 'Valdoria' };
const recipe = { id: 'sun_charm', name_key: 'recipe_sun_charm', region: 'Valdoria',
  seal_cost: 1, kamas_cost: 20, stat_bonuses: { max_hp: 20, damage_pct: 5, lock: 0, dodge: 0 } };
const catalog = { items: [helm, crown, herb, { ...helm, id: 'unowned', piece_index: 3 }], recipes: [recipe] };
const hero = {
  char_id: 7, name: 'Mira', realm_id: 'orelia', appearance_bytes: Array(12).fill(0),
  equipment: [1, 0, 0, 0], equipment_bytes: [1, 0, 0, 0], equipment_items: [helm.id, null, null, null],
  level: 2, xp: 5, kamas: 25, seals: [1, 0, 0], unlocked_charms: [], milestones: { battle_wins: 1 },
  inventory: { [helm.id]: 1, [crown.id]: 1, [herb.id]: 3, unowned: 0 }, last_drop_item: null,
  allocated_stats: { unspent_points: 1, vitality: 1, power: 1, dodge: 0, lock: 0, solar: 2, tide: 0, gale: 0, root: 0 },
  stats: { max_hp: 172, damage_pct: 1, ap: 6, mp: 3, lp: 6, lock: 34, dodge: 25,
    solar_pct: 4, tide_pct: 0, gale_pct: 0, root_pct: 0 }
};

const quests = [
  ['Q0.1', 'Two Knocks on Limestone', 'elder_bellkeeper', 'Elder Bellkeeper', 10],
  ['Q0.2', 'Threads of the Morning', 'elder_bellkeeper', 'Elder Bellkeeper', 20],
  ['Q0.3', 'The Faultless Echo', 'elder_bellkeeper', 'Elder Bellkeeper', 45, 25],
  ['Q0.4', 'Your Own Answer', 'tally_forge', 'Initiate Tally Forge', 25],
  ['Q0.5', 'The Lantern Below', 'dawn_skiff', 'Dawn-Skiff', 0],
  ['Q0.C', 'The Silent Crypt', 'crypt_gate', 'Silent Crypt Gate', 0],
  ['Q0.S1', 'Wind in the Wheat', 'miller', 'Miller', 20, 5],
  ['Q0.S2', 'Roots Against the Current', 'herbalist', 'Herbalist', 20, 5],
  ['Q0.S3', 'The Unmarked Turn', 'forester', 'Woodsman', 20, 5],
  ['Q0.S4', 'A Lift for Limestone', 'smith', 'Forewoman', 20, 5],
  ['Q0.S5', 'A Moving Target', 'drill_guide', 'Instructor', 20, 5],
  ['Q0.S6', 'A Light for Late Sails', 'innkeeper', 'Innkeeper', 20, 5],
  ['Q1.1', 'The Other Half', 'bellkeeper', 'Bellkeeper', 200],
  ['Q1.S1', 'A Thumb for Sunday', 'bellkeeper', 'Bellkeeper', 60, 8],
  ['Q2.1', 'A Boatful of Stars', 'ferrymaster', 'Ferrymaster', 400, 10]
].map(([id, title, npc_id, npc_name, xp_reward, sunmarks_reward = 0]) => ({
  id, title, chapter: Number(id[1]), npc_id, npc_name, xp_reward, sunmarks_reward,
  region: ['Dawnbreak Isle', 'Valdoria', 'Solmere'][id[1]], summary: 'Objective for ' + title,
  dialogue: [{ speaker: 'Elder', line: 'Feel those two knocks through your boots?' },
    { speaker: 'Elder', line: 'There should be a third.' }]
}));

const meta=JSON.parse(read('../../assets/runtime/dawnbreak_v2_meta.json'));
const receipts=['root_tonic','vane_braid','shrine_marker','lift_weight','lift_pin','lamp_wick','lamp_oil'];
const workshops=meta.workshops.map(({id,key})=>({id,key,milestone_id:'dawnbreak_'+receipts[id],
  resource:['ley_herb','sunwheat','windwood','limestone','dawn_ore','windwood','skyfin'][id]}));
const npcs=meta.npcs.map(({id,key})=>({id,key,name:quests.find(q=>q.npc_id===key)?.npc_name??key}));
for(const q of quests.filter(q=>q.chapter===0)) {
  const part=q.id.slice(3);
  q.optional=part==='C'||part.startsWith('S');
  q.prereq=part==='C'?'Q0.4':q.optional?'Q0.1':part==='1'?null:'Q0.'+(Number(part)-1);
  q.evidence=({C:['crypt_won'],S1:['vane_braid'],S2:['root_tonic'],S3:['shrine_marker'],
    S4:['lift_weight','lift_pin'],S5:['echo_wisp'],S6:['lamp_wick','lamp_oil']}[part]??[]).map(k=>['dawnbreak_'+k,1]);
}

// The served pack: a language laid over English, plus where each page is kept.
const overlay = (base, over) => {
  if (over === undefined) return base;
  if (!base || typeof base !== 'object') return over;
  return Array.isArray(base) ? base.map((row, i) => overlay(row, over[i])) :
    Object.fromEntries(Object.keys(base).map(key => [key, overlay(base[key], over[key])]));
};
const sites = [
  { id: 'ring_rail', space: 'Dawnbreak', x: 1.25, z: -13.25, reach: 3, docs: ['L01'] },
  { id: 'case_a', space: 'ShrineInterior', x: -11.25, z: -4.75, reach: 3, docs: ['L01', 'L02', 'L03'] },
  { id: 'lectern', space: 'ShrineInterior', x: -7.75, z: 1.25, reach: 3, docs: ['era_1', 'era_2', 'era_3', 'era_4'] },
  { id: 'wax_case', space: 'ShrineInterior', x: -7.75, z: -1.25, reach: 3, docs: ['dossier_trivet', 'dossier_comfort'] },
  { id: 'kitchen_hatch', space: 'ShrineInterior', x: -3.25, z: 8.25, reach: 3, docs: [] }
];
// The server lists the catalog in wire order, one-based on the wire.
const catalogRows = readFileSync(new URL('../../server-db/src/prestige/catalog.rs', import.meta.url), 'utf8');
const wireIds = name => [...catalogRows.split('pub const ' + name + ':')[1].split('];')[0].matchAll(/^\s+\("(\w+)"/gm)].map(m => m[1]);
function lorePack(code) {
  const file = lang => JSON.parse(read('../../data/lore/locales/' + lang + '.json'));
  return { ...overlay(file('en'), file(code)), untranslated: code === 'en' ? [] : ['era_1'], sites,
    title_ids: wireIds('TITLES'), ornament_ids: wireIds('ORNAMENTS') };
}

async function fixture(initial = hero, space = 0, items = catalog, spellbook, overrides = {}) {
  const document = markup(), calls = [], saves = [], observers = [], replies = [];
  const get = document.getElementById;
  // Prestige has its own queue, so the chest never eats another panel's reply.
  const prestige = { calls: [], replies: [], book: null };
  const travel = [], uploads = [], textures=[], zoneRequests=[], crypt=[];
  const game = { space: () => space,
    local_map_id: () => ['continent', 'shrine', 'dawnbreak'][game.space()],
    shows_world_atlas_toggle: () => game.space() !== 1, travel_dawnbreak: toMainland => travel.push(toMainland), online: () => true,
    stream_textured:(index,bytes)=>uploads.push([index,bytes.length]),
    stream_nature:(index,bitmap)=>textures.push([index,bitmap.size]),
    enter_crypt:rehearsal=>crypt.push(rehearsal), island_glyphs:()=>[], fight_bubbles:()=>[], peer_plates:()=>'',
    stream: (index, bytes) => uploads.push([index, bytes.length]),
    mounted:()=>0, toggle_mount:()=>{}, board_view: () => 0, patrol_hover: () => 255, label: key => labels.get(key), notify: () => {},
    save: (name, look, gear) => saves.push([name, [...look], [...gear]]), wallet() {} };
  const fetch = async (url, { method, headers, body }) => {
    if (url === '/api/zone-meta/belfry' || url === '/api/zone-meta/crypt') {
      zoneRequests.push([method,url]);
      return {ok:true,json:()=>JSON.parse(read(`../../assets/runtime/dungeon_${url.split('/').at(-1)}_meta.json`))};
    }
    if (url === '/api/zone-meta/dawnbreak') {
      zoneRequests.push(method);
      return {ok:true,json:()=>JSON.parse(read('../../assets/runtime/dawnbreak_v2_meta.json'))};
    }
    if (url === '/api/zone-meta/continent') return {ok:true,json:()=>JSON.parse(read('../../assets/runtime/continent_meta.json'))};
    if (url.startsWith('/assets/')) {
      const file = url.slice(8).split('?')[0];
      const bytes = readFileSync(new URL('../../../assets/runtime/' + file, import.meta.url));
      return { ok: true, arrayBuffer: () => Uint8Array.from(bytes).buffer };
    }
    if (url.startsWith('/api/lore/pack/')) return { ok: true, json: () => lorePack(url.split('/').at(-1)) };
    if (/^\/api\/(successes|prestige|lore)\b/.test(url)) {
      prestige.calls.push({ url, method, auth: headers.Authorization, body: body && JSON.parse(body) });
      const reply = await (prestige.replies.shift() ?? prestige.book);
      if (reply instanceof Error) throw reply;
      if (!reply || reply.refused) return { ok: false, status: reply?.refused ?? 503, text: () => reply?.reason ?? 'accounts_unavailable' };
      return { ok: true, json: () => structuredClone(reply) };
    }
    calls.push({ url, method, auth: headers.Authorization, body: body && JSON.parse(body) });
    const data = await (url === '/api/catalog' ? items : url === '/api/spells' ? spellbook : url === '/api/quests' ? { quests, stands, workshops, npcs, silent_crypt:{level:4,rehearsal_level:2} } : replies.shift());
    if (data instanceof Error) throw data;
    return { ok: !!data, json: () => structuredClone(data), status: 400, text: () => 'item_not_owned' };
  };
  const env = {
    createImageBitmap:async blob=>({size:blob.size,close(){}}),
    document, fetch, requestAnimationFrame:()=>{}, location: { search: '' }, innerWidth: 1200, translate: (_, key) => labels.get(key),
    swatches: () => new Uint8Array(672), class_spell_previews: () => new Uint8Array(),
    MutationObserver: class { constructor(fn) { this.observe = el => observers.push({ el, fn }); } },
    setTimeout: () => 1, clearTimeout() {}, window: new Element('window'), ...overrides
  };
  const app = await loadFrontend(env), state = app.sessionState;
  app.installItems(JSON.parse(read('../../assets/runtime/equipment_sets_meta.json')),
    JSON.parse(read('../../assets/runtime/item_icons_adr27_meta.json')));
  const gearMeta=JSON.parse(read('../../assets/runtime/equipment_act1_ext_meta.json'));
  app.installWearables(gearMeta,Object.values(gearMeta.items).map(({node:name})=>({name})));
  const character = structuredClone(initial);
  Object.assign(state, { token: 'test', account: { active_char_by_realm: {} }, characters: [character], character });
  await flush();
  const startup = calls.slice();
  Object.assign(app,await import(staticRoot + 'api.js?v=32'));
  const hud = app.worldHud(game, () => {});
  hud.enter();
  await flush();
  get('char-modal').show();
  return { get, hud, game, state, saves, startup, calls, observers, app, replies, env, travel, uploads, textures, zoneRequests, crypt, prestige };
}

export { fixture, lorePack, hero, helm, herb, crown, recipe, catalog, quests, read, html, css };
