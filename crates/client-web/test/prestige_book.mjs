// A prestige sheet with the shape and ids the server publishes (ADR-0040).
import { hero, lorePack } from './fixture.mjs';

const pack = lorePack('en');
const row = (id, category, over) => ({ id, category, points: 20, xp: 100, sunmarks: 25, live: true, meta: false,
  complete: false, claimed: false, unlocked_at: null, titles: [], ornaments: [], ...over });
const rungs = [50, 100, 200, 350, 500, 750, 1000, 1250, 1500, 1750, 2000, 2250, 2500];
const reserved = { 200: 'apprentice_shawl', 500: 'your_own_answer', 1000: 'six_seam_skins', 1500: 'boatful_of_stars', 2250: 'loose_day_coat' };
const titles = { 50: 'road_sleeper', 1000: 'known_in_three_kitchens', 2500: 'off_duty' };
const ornaments = { 100: 'second_leaf', 2500: 'cup_under_the_table' };
const hats = { 350: 'thimble', 750: 'acorn_cap', 1250: 'cork', 1750: 'teapot_lid', 2000: 'captains_mustache' };

/** @param points the ladder total
 *  @param ready success ids earned and unpaid
 *  @param open cosmetic ids already unlocked */
export function sheet({ points = 0, ready = [], paid = [], open = [], wear = {}, found = [], reach = [] } = {}) {
  const successes = [
    row('skiff', 'library', { titles: ['skyfarer'] }),
    row('crypt', 'dungeons', { titles: ['keeper_of_silence'] }),
    row('belfry', 'dungeons', { points: 35, titles: ['chimebreaker'] }),
    row('meta_valdoria', 'chronicles', { live: false, meta: true, titles: ['half_the_bridge'], ornaments: ['wet_step'] })
  ].map(s => ({ ...s, complete: ready.includes(s.id) || paid.includes(s.id), claimed: paid.includes(s.id) }));
  const own = kind => Object.keys(pack[kind]).map(id => ({ id, unlocked: open.includes(id),
    source: kind === 'trivet_hats' ? 'ladder_350' : { skyfarer: 'skiff', wet_step: 'meta_valdoria', second_leaf: 'ladder_100' }[id] ?? 'crypt',
    ...kind === 'titles' ? { name: pack.titles[id] } : {} }));
  return {
    character_id: hero.char_id, points, categories: Object.keys(pack.categories), successes,
    claimed_success_ids: paid, unclaimed: ready,
    ladder: { points, next: rungs.find(n => n > points) ?? null, max: 2500, rungs: rungs.map(n => ({
      id: 'ladder_' + n, points: n, sunmarks: n === 50 ? 150 : 0, reserved: reserved[n] ?? null,
      reached: points >= n, claimed: paid.includes('ladder_' + n),
      titles: [titles[n]].filter(Boolean), ornaments: [ornaments[n]].filter(Boolean), trivet_hats: [hats[n]].filter(Boolean) })) },
    titles: own('titles'), ornaments: own('ornaments'), trivet_hats: own('trivet_hats'),
    active_title_id: wear.title ?? null, active_ornament_id: wear.ornament ?? null, active_trivet_hat_id: wear.trivet_hat ?? null,
    discovered_lore_ids: found, reachable_lore_ids: reach
  };
}

/** The paid reply: a new sheet, what was granted and the hero after it. */
export function paid(next, newly_claimed, granted) {
  return { ...next, newly_claimed, granted, character: { ...hero, xp: hero.xp + granted.xp, kamas: hero.kamas + granted.sunmarks } };
}
