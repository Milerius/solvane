import { actQuests, loadGuide, loadIslandMeta, loadMainlandMeta } from '../api.js?v=32';
import { bus, fighting, get, sessionState } from '../state.js?v=32';
import { chartLens, charts, chartScale, finitePoint, project, readPin, spaces } from './cartography.js?v=32';
import { chartMarks } from './chart_marks.js?v=32';
import { compass, mapFilters } from './compass.js?v=32';
import { buildPoints, refreshPositions, travelState } from './poi.js?v=32';
import { destination, objectiveMarker } from './navigation.js?v=32';
import { available } from './island.js?v=32';
import { drawContinent } from './continent.js?v=32';
import { blockingDialog } from './atelier_wm.js?v=32';

export function survey(game,visible,locate,recipes) {
  const panel=get('map'), clear=get('chart-clear'), playerPin=get('player');
  const filtered=new Map();
  function enabled(key) {
    if(!filtered.has(key)) filtered.set(key,points.filter(p=>p.chart===key && filters.active.has(p.layer)));
    return filtered.get(key);
  }
  const pinFor=key=>waypoint?.chart===key?waypoint:undefined;
  const lens=chartLens(pin,()=>marks.hide());
  const marks=chartMarks(game,lens,{pin,travel,recipes,local:()=>local,pending:()=>pending,crossing});
  const filters=mapFilters(clearLayers), radar=compass(locateBearing);
  let local,listener,objective,tracked,waypoint,pending,island,mainland,book,loading;
  let points=[],dirty=true,ticket=0,refreshAt=0,retryAt=0,routeDirty=false;
  function crossing() {
    if(local==='shrine') return 'Exit the shrine';
    return local==='dawnbreak'?'Board at Sky-Pier':'Board at Valdoria bridge';
  }
  function clearLayers() {
    filtered.clear();
    marks.clear();
    radar.clear();
  }
  function rebuild() {
    dirty=true;
    refreshAt=0;
  }
  function enter() {
    ticket++;
    listener=tracked=waypoint=pending=objective=undefined;
    local=undefined;
    retryAt=0;
    lens.clear();
    filters.enter(sessionState.character);
    filters.close();
    clearLayers();
    rebuild();
  }
  function select(key,here,focus) {
    if(!Object.hasOwn(charts,key)) return;
    if(local!==here) {
      local=here;
      tracked=listener=pending=undefined;
      ticket++;
      routeDirty=true;
      clearLayers();
      rebuild();
    }
    filters.close();
    marks.clear();
    lens.select(key,focus);
  }
  function pin(p) {
    if(!finitePoint(p)) return;
    waypoint={x:p.x,z:p.z,chart:lens.key,zone:p.zone,id:'waypoint',name:'Waypoint',layer:'pin'};
    marks.clear();
    bus.emit('AudioCue','ui_bell_confirm');
  }
  clear.onclick=()=>{waypoint=undefined;marks.clear();};
  function locateBearing() {
    if(!game.online() || fighting() || blockingDialog() || !get('combat-result').hidden) return;
    const dest=filters.active.has('quest') && tracked || waypoint;
    if(dest?.chart===local) locate(dest);
  }
  function travel(p) {
    if(pending || !panel.classList.contains('visible') || travelState(game,p.stone,local)) return;
    const button=get('warp'+p.stone);
    pending={id:p.stone,button,start:performance.now()};
    button.click();
    // The existing Rust handler closes the overlay on submission. Keep this
    // inspection in place until the room confirms a region or allows a retry.
    visible(true);
  }
  function confirmTravel(now) {
    if(!pending) return;
    const {id,button,start}=pending;
    if(game.region?.()===id) {
      visible(false);
      pending=undefined;
      return;
    }
    if(!game.online() || (!button.hidden && now-start>250)) {
      pending=undefined;
      if(panel.classList.contains('visible')) marks.focusTravel();
    }
  }
  function load(now) {
    if(loading || now<retryAt) return;
    const jobs=[];
    if(!book) jobs.push(loadGuide().then(data=>{book=data;}));
    if(!island && local==='dawnbreak') jobs.push(loadIslandMeta().then(data=>{island=data;}));
    if(!mainland && (local==='continent' || lens.key==='continent')) jobs.push(loadMainlandMeta().then(data=>{
      mainland=data;
      if(drawContinent(data)) bus.emit('ChartFitted');
    }));
    if(!jobs.length) return;
    loading=Promise.allSettled(jobs).then(results=>{
      loading=undefined;
      if(results.some(r=>r.status==='rejected')) retryAt=now+15000;
      rebuild();
    });
  }
  function resolve() {
    routeDirty=false;
    const token=++ticket;
    const hero=sessionState.character;
    const q=actQuests.find(q=>q.id===objective?.quest);
    tracked=undefined;
    rebuild();
    if(!q || !available(q,hero)) return;
    const {site,goal}=objective;
    function set(point,refined) {
      if(token!==ticket || !finitePoint(point)) return;
      const name=refined && spaces[q.target_coords?.space]!==local && point.name || q.title;
      tracked={name,x:point.x,z:point.z,chart:local,layer:'quest',id:'tracked-'+q.id,tracked:true,follow:objectiveMarker(site),
        q,quest:q.id,summary:goal || q.summary};
      rebuild();
    }
    if(spaces[q.target_coords?.space]===local) set(q.target_coords,false);
    // A changed step can target a harvest stand, a moving pack, a turn-in or a crossing.
    if(site) void destination(game,q,site,hero).then(p=>set(p,true)).catch(()=>{});
  }
  function locateObjective() {
    if(!tracked) return;
    filters.apply('quest',true);
    locate(tracked);
  }
  get('chart-objective').onclick=locateObjective;
  bus.on('ObjectiveChanged',next=>{objective=next;routeDirty=true;ticket++;});
  // Called inside WASM. Defer all game queries until its borrow is released.
  bus.on('ListenerChanged',p=>{if(finitePoint(p)) listener=p;});
  function frame(time) {
    if(!Object.hasOwn(charts,local) || document.hidden || fighting() ||
      document.body.matches('.fitting,.walking,.arriving') || get('npc-modal').open || get('quest-modal').open) return;
    confirmTravel(time);
    load(time);
    if(routeDirty) resolve();
    if(dirty) {
      points=buildPoints(island,book,sessionState.character,tracked,mainland);
      dirty=false;
      clearLayers();
      document.body.dataset.cartography='ready';
    }
    if(time>=refreshAt) {
      if(refreshPositions(points,game,local)) filtered.delete(local);
      refreshAt=time+190;
    }
    const here=readPin(local,playerPin);
    const player=listener?{x:listener.x,z:listener.z,angle:here?.angle ?? 0}:here;
    const goal=filters.active.has('quest') ? tracked : undefined;
    const near=enabled(local);
    if(player) radar.frame(local,player,near,goal,pinFor(local));
    if(!panel.classList.contains('visible')) return;
    lens.frame(time);
    const same=lens.key===local;
    marks.frame(same?player:null,same?near:enabled(lens.key),same && goal,pinFor(lens.key));
  }
  function reveal(layer) {
    if(!filters.active.has(layer)) filters.apply(layer,true);
  }
  return {enter,select,frame,reveal,escape:()=>filters.escape() || marks.hide(true),close:()=>marks.hide()};
}

export function focusBox(chart,p) {
  const pair=project(chart,p) ?? (chart==='dawnbreak'?[840,740]:[464,611]);
  // 45 m of coast, or the closest view the lens allows on a larger map.
  const width=Math.max(606,1358*chartScale('continent')/30);
  const [w,h]=chart==='dawnbreak'?[1320,1163]:[width,width*931/1358];
  return {pair,box:[pair[0]-w/2,pair[1]-h/2,w,h]};
}
