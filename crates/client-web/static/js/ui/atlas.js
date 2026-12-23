import { project } from './cartography.js?v=32';
import { focusBox, survey } from './survey.js?v=32';
import { svg } from './gilded.js?v=32';
import { districtGuide } from './island.js?v=32';
import { loadGuide } from '../api.js?v=32';
import { bus, get, node, set, tr } from '../state.js?v=32';
import { ui } from './catalog.js?v=32';

// Read on entry, authoritative transitions and every open, including between frames.
export function readZone(game) {
  return {
    space: game.space(),
    audio_preset: game.audio_preset?.(),
    local_map_id: game.local_map_id(),
    shows_world_atlas_toggle: game.shows_world_atlas_toggle()
  };
}

const labels = {
  en: ['Local Map', 'World Atlas'], fr: ['Carte locale', 'Atlas du monde'],
  es: ['Mapa local', 'Atlas mundial'], pt: ['Mapa local', 'Atlas mundial'],
  ja: ['エリアマップ', '世界地図']
};

const seals={
  vaelen_koi:'M2 12Q11 2 17 10L22 6V18L17 14Q11 22 2 12Z M6 11H7M12 8Q10 12 12 16',
  coralis:'M12 22V12M6 22H18M5 15C0 15 1 7 6 8Q7 0 12 4Q17 0 18 8C23 7 24 15 19 15Z',
  rimehold:'M1 20L9 4L13 12L17 7L23 20Z M6 11L9 13L11 9M9 20L13 12',
  chorus_rift:'M10 2L5 12H11L8 22L20 9H14L18 2Z'
};
async function chartRoutes() {
  const frontier=get('frontier');
  if(frontier.children.length) return;
  try {
    const {zones}=await loadGuide();
    if(frontier.children.length) return;
    const pins=[];
    for(const z of zones) {
      const band='Lv '+z.level_range.join('-');
      const unlock=[z.unlock_quest,z.requires].filter(Boolean).join(' · ');
      if(z.charted_only) {
        const pin=node('button','','lock-seal');
        pin.title='Unlock · '+unlock;
        pin.setAttribute('aria-label',z.name+' · '+band+' · '+pin.title);
        const sigil=svg('svg',{viewBox:'0 0 24 24','aria-hidden':true});
        sigil.append(svg('path',{d:seals[z.id] ?? 'M3 4H21V20H3Z'}));
        pin.append(sigil,node('b',z.name),node('small',band),node('span',pin.title));
        pins.push(pin);
      } else {
        const index=['valdoria','solmere','aethelwood'].indexOf(z.id);
        const row=index<0?get('dawnbreak-route'):get('row'+index);
        row.dataset.band=band;
        if(unlock) row.title=unlock;
      }
    }
    frontier.replaceChildren(...pins);
  } catch {frontier.textContent='Island charts unavailable. Reopen to retry.'}
}

export function createAtlas(game, travel, recipes) {
  const map = get('map'), local = get('local-tab'), world = get('atlas-tab');
  const route = get('dawnbreak-route');
  let zone, activeTab, target;
  function center(pack) {
    const isle=pack.zone_id==='dawnbreak', chart=get(isle?'island-chart':'diamond');
    const [x,z]=pack.goal?[pack.goal.x,pack.goal.z]:game.patrol_position?.(pack.id) ?? [];
    const u=x ?? pack.x_mm/1000, v=z ?? pack.z_mm/1000;
    const {pair:[cx,cy],box}=focusBox(isle?'dawnbreak':'continent',{x:u,z:v});
    chart.setAttribute('viewBox',box.join(' '));
    const marker=get(isle?'isle-pack-pin':'atlas-pack-pin');
    marker.setAttribute('transform','translate('+cx+' '+cy+')');
    marker.setAttribute('visibility','visible');
    set('map-title',pack.goal?.name ?? 'Pack '+pack.id+' · '+({dawnbreak:'Dawnbreak Isle',valdoria:'Valdoria',solmere:'Solmere',aethelwood:'Aethelwood'})[pack.zone_id]);
    return box;
  }
  function resetChart() {
    get('diamond').setAttribute('viewBox','-130 -145 1940 1330');
    get('island-chart').setAttribute('viewBox','0 0 1680 1480');
    for(const id of ['isle-pack-pin','atlas-pack-pin','shrine-goal']) get(id).setAttribute('visibility','hidden');
  }
  const guide=districtGuide();
  const layer=survey(game,visible,goal=>controls.locateQuest(goal),station=>{
    visible(false);
    recipes(station);
  });
  // A waystone can open the same map straight from the Rust interaction handler.
  new MutationObserver(()=>{
    if(map.classList.contains('visible') && !get('routes').hidden) void chartRoutes();
  }).observe(map,{attributes:true,attributeFilter:['class']});

  function select(tab,pack) {
    target=pack;
    resetChart();
    const isle = zone.local_map_id === 'dawnbreak';
    const shrine = zone.local_map_id === 'shrine';
    const tabs = isle && zone.shows_world_atlas_toggle;
    activeTab = tabs && tab === 'world' ? 'world' : 'local';
    const mainland = pack ? pack.zone_id!=='dawnbreak' : zone.local_map_id === 'continent' || activeTab === 'world';
    map.dataset.activeTab = activeTab;
    get('map-tabs').hidden = !tabs || !!pack;
    get('island-map').hidden = mainland || !pack && !isle;
    get('local-player').setAttribute('visibility',isle?'visible':'hidden');
    get('shrine-chart').toggleAttribute('hidden', !shrine || !!pack);
    get('map-spread').hidden = !mainland;
    get('diamond').toggleAttribute('hidden', !mainland);
    get('atlas-player').setAttribute('visibility', isle || shrine ? 'hidden' : 'visible');
    get('districts').hidden=get('island-map').hidden;
    get('shrine-index').hidden=!shrine || !!pack;
    get('frontier').hidden=get('routes').hidden=!mainland;
    if(mainland && map.classList.contains('visible')) void chartRoutes();
    local.setAttribute('aria-pressed', String(activeTab === 'local'));
    world.setAttribute('aria-pressed', String(activeTab === 'world'));
    [local.textContent, world.textContent] = labels[get('language').value] ?? labels.en;
    set('map-title', mainland ? ui('atlas') : shrine ? tr('shrine_interior_title') : 'Dawnbreak Isle');
    if(pack && !mainland) guide();
    const key=mainland?'continent':shrine && !pack?'shrine':'dawnbreak';
    layer.select(key,zone.local_map_id,pack && center(pack));
    route.disabled = !mainland || shrine;
    route.textContent = isle ? 'Dawn-Skiff to Valdoria · Board at Sky-Pier' : 'Dawn-Skiff to Dawnbreak Isle';
    route.setAttribute('aria-label', route.textContent);
  }

  function changeZone(next) {
    zone = next;
    const isle = next.local_map_id === 'dawnbreak';
    document.body.dataset.space = String(zone.space);
    document.body.dataset.map = zone.local_map_id;
    set('radar-label', isle ? 'Dawnbreak Isle' : 'Atlas');
    if (isle) { set('location-name', 'Dawnbreak Isle'); guide(); }
    select('local');
  }

  function visible(open) {
    if(!open) layer.close();
    if(!open && target) select('local');
    map.classList.toggle('visible', open);
    for (const id of ['regions', 'map-view']) get(id).setAttribute('aria-expanded', String(open));
  }

  bus.on('ZoneChanged', changeZone);
  // A pack was centered before its map arrived.
  bus.on('ChartFitted', () => { if (target?.zone_id && map.classList.contains('visible')) select(activeTab, target); });
  local.onclick = () => select('local');
  world.onclick = () => select('world');
  get('language').addEventListener('change', () => { if (zone) select(activeTab); });
  get('close').onclick = () => visible(false);
  route.onclick = () => travel(zone.local_map_id === 'dawnbreak');

  const controls={
    enter:layer.enter,frame:layer.frame,escape:layer.escape,
    get activeTab() { return activeTab; },
    locateQuest(goal) {
      if(goal.layer!=='pin') layer.reveal('quest');
      changeZone(readZone(game));
      if(zone.local_map_id==='shrine') {
        const point=project('shrine',goal);
        if(!point) return;
        const marker=get('shrine-goal');
        marker.setAttribute('transform','translate('+point.join(' ')+')');
        marker.setAttribute('visibility','visible');
        target={goal};
        set('map-title',goal.name);
      } else {
        select('local',{goal,zone_id:zone.local_map_id});
      }
      visible(true);
      if(!get('routes').hidden) void chartRoutes();
    },
    locate(pack) {
      layer.reveal('monster');
      zone=readZone(game);
      select('world',pack);
      visible(true);
      if(!get('routes').hidden) void chartRoutes();
    },
    open() {
      if (!game.online()) return;
      changeZone(readZone(game));
      visible(true);
      if(!get('routes').hidden) void chartRoutes();
    }
  };
  return controls;
}
