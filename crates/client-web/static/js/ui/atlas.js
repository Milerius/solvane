import { districtGuide } from './island.js?v=30';
import { loadGuide } from '../api.js?v=30';
import { bus, get, node, set, tr } from '../state.js?v=30';
import { ui } from './catalog.js?v=30';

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
        pin.append(node('b',z.name),node('small',band),node('span',pin.title));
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

export function createAtlas(game, travel) {
  const map = get('map'), local = get('local-tab'), world = get('atlas-tab');
  const route = get('dawnbreak-route');
  let zone, activeTab, target;
  function center(pack) {
    const isle=pack.zone_id==='dawnbreak', chart=get(isle?'island-chart':'diamond');
    const [x,z]=pack.goal?[pack.goal.x,pack.goal.z]:game.patrol_position?.(pack.id) ?? [];
    const u=x ?? pack.x_mm/1000, v=z ?? pack.z_mm/1000;
    let point;
    if(Number.isFinite(u) && Number.isFinite(v)) {
      // Project the same world metres as the player marker through the atlas transform.
      const a=540+30*u,b=1040+30*v;
      point=isle?[840+10*u,740+10*v]:[841+.51*a-.58*b,-48+.32*a+.362*b];
    } else point=isle?[840,740]:[464,611];
    const [cx,cy]=point, [w,h]=isle?[1320,1163]:[1358,931];
    chart.setAttribute('viewBox',[cx-w/2,cy-h/2,w,h].join(' '));
    const marker=get(isle?'isle-pack-pin':'atlas-pack-pin');
    marker.setAttribute('transform','translate('+cx+' '+cy+')');
    marker.setAttribute('visibility','visible');
    set('map-title',pack.goal?.name ?? 'Pack '+pack.id+' · '+({dawnbreak:'Dawnbreak Isle',valdoria:'Valdoria',solmere:'Solmere',aethelwood:'Aethelwood'})[pack.zone_id]);
  }
  function resetChart() {
    get('diamond').setAttribute('viewBox','-130 -145 1940 1330');
    get('island-chart').setAttribute('viewBox','0 0 1680 1480');
    for(const id of ['isle-pack-pin','atlas-pack-pin','shrine-goal']) get(id).setAttribute('visibility','hidden');
  }
  const guide=districtGuide();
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
    get('routes').hidden = !mainland;
    if(mainland && map.classList.contains('visible')) void chartRoutes();
    local.setAttribute('aria-pressed', String(activeTab === 'local'));
    world.setAttribute('aria-pressed', String(activeTab === 'world'));
    [local.textContent, world.textContent] = labels[get('language').value] ?? labels.en;
    set('map-title', mainland ? ui('atlas') : shrine ? tr('shrine_interior_title') : 'Dawnbreak Isle');
    if(pack) {
      if(!mainland) guide();
      center(pack);
    }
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
    if(!open && target) select('local');
    map.classList.toggle('visible', open);
    for (const id of ['regions', 'map-view']) get(id).setAttribute('aria-expanded', String(open));
  }

  bus.on('ZoneChanged', changeZone);
  local.onclick = () => select('local');
  world.onclick = () => select('world');
  get('language').addEventListener('change', () => { if (zone) select(activeTab); });
  get('close').onclick = () => visible(false);
  route.onclick = () => travel(zone.local_map_id === 'dawnbreak');

  return {
    get activeTab() { return activeTab; },
    locateQuest(goal) {
      changeZone(readZone(game));
      if(zone.local_map_id==='shrine') {
        const marker=get('shrine-goal');
        marker.setAttribute('transform','translate('+(1260+53*goal.x)+' '+(300+53*goal.z)+')');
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
}
