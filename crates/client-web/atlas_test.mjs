import { test } from 'node:test';
import assert from 'node:assert/strict';
import { setImmediate as flush } from 'node:timers/promises';
import { fixture, hero, quests, read, catalog } from './test/fixture.mjs';

const island=JSON.parse(read('../../assets/runtime/dawnbreak_v2_meta.json'));
const xy=(x,z)=>({x,z});
const stone=(region_id,x,z)=>({region_id,space:'Exterior',x,z});
const book={
  zones:[],waystones:[stone(0,-1.75,-4.68),stone(1,19,3),stone(2,-3,-18)],
  workshops:[{key:'smith',station_id:4,x:35,z:-46,space:'Dawnbreak'}],
  workshop_recipes:[{station_id:4,profession_id:0,minimum_level:2,output:'helm_sun_crest'}],
  professions:['Runesmith'],recipes:[],items:catalog.items,
  family_territories:[{space:'Dawnbreak',family_id:'hollow',pack_id:6,...xy(1,-13)},
    {space:'Dawnbreak',family_id:'echo',pack_id:6,...xy(1,-13)},
    {space:'Exterior',family_id:'hollow',pack_id:2,...xy(-4,1)}],
  families:[{id:'hollow',name:'Hollows'},{id:'echo',name:'Echoes'}],
  monsters:[{name:'Echo Wisp',id:4,kind:4},{name:'Hollow Echo',id:3,kind:3},{id:11,kind:11,name:'Latchback'}],
  packs:[{id:6,members:[{kind:3,level:3},{kind:4,level:2}],recommended_seats:2}],
  dungeons:[{id:14,name:'Silent Crypt',level_range:[8,12]}]
};
const first={...quests[0],target_coords:{space:'Dawnbreak',x:-64.25,z:38.75}};
const api={'/api/quests':{quests:[first],npcs:island.npcs,workshops:[]},'/api/zone-meta/dawnbreak':island,
  '/api/catalog':catalog,'/api/encyclopedia':book};
async function setup(space=2,overrides={}) {
  const calls=[];
  const f=await fixture(hero,space,catalog,undefined,{fetch:async(url,opt)=>{
    calls.push([url,opt?.method]);
    return Response.json(api[url] ?? {});
  },...overrides});
  const {get,hud,game,app,env}=f;
  get('char-modal').close();
  app.worldWindows(game,app.worldOverlays(game,hud,{close(){}}),assert.fail,hud);
  const stage=get('chart-stage'), panel=get('poi-card');
  Object.assign(stage,{clientWidth:840,clientHeight:740,getBoundingClientRect:()=>({left:35,top:15})});
  get('player').setAttribute('transform',space===2?'translate(840 740) rotate(45)':'translate(540 1040) rotate(270)');
  game.region=()=>0;
  hud.atlas.open();
  const frame=(now=performance.now())=>hud.atlas.frame(now);
  frame();
  await flush();
  frame();
  const press=code=>env.window.onkeydown({code,key:code,target:env.document.body,preventDefault(){},stopImmediatePropagation(){}});
  const pick=key=>get('chart-marks').children.find(b=>b.dataset.id===key && !b.hidden);
  function pointer(type,x,y,id=1,target=stage) {
    stage['on'+type]({type,target,pointerId:id,clientX:x+35,clientY:y+15,button:0});
  }
  return {...f,stage,panel,frame,press,pointer,pick,calls};
}

test('island, isometric continent and shrine round-trip even under zoom and letterboxing',async()=>{
  const {app:{project,unproject,toViewport,zoomBox,readPin},get}=await setup();
  const close=(a,b)=>assert.ok(Math.abs(a-b)<1e-8,a+' vs '+b);
  const [x,y]=project('continent',xy(0,0));
  close(x,513.2);
  close(y,501.28);
  assert.equal(project('shrine',xy(0,NaN)),undefined);
  assert.equal(unproject('continent',Infinity,1),undefined);
  assert.equal(project('unknown',xy(1,1)),undefined);
  assert.deepEqual(readPin('dawnbreak',get('player')),{x:0,z:0,angle:45});
  for(const [chart,box] of [['dawnbreak',[0,0,1680,1480]],['continent',[-130,-145,1940,1330]],['shrine',[465,-415,1590,1325]]]) {
    const zoom=zoomBox(box,box,project(chart,xy(0,0)),5);
    close(box[2]/zoom[2],3.8);
    const view=toViewport(zoom,719,546);
    for(let i=-40;i<=40;i++) {
      const p=xy(i*.5,i*.33),uv=project(chart,p);
      const r=unproject(chart,...view.uv(view.xy(uv)));
      close(r.x,p.x);
      close(r.z,p.z);
    }
    const full=zoomBox(box,zoom,[0,0],.1);
    full.forEach((v,i)=>close(v,box[i]));
  }
});

test('north-up octagonal clamp, coincident arrival and the independent brass compass',async()=>{
  const {app:{radial,bearing,bus},get,frame,stage}=await setup();
  assert.equal(bearing(xy(0,0),xy(0,0)),'Arrived');
  assert.equal(bearing(xy(3,4),xy(6,0)),'NE · 5 m');
  for(let i=0;i<360;i++) {
    const r=radial(Math.sin(i)*80,Math.cos(i)*80,22);
    assert.ok(r.outside);
    const x=Math.abs(r.x),z=Math.abs(r.y);
    assert.ok(Math.abs(Math.max(x,z,(x+z)/Math.SQRT2)-89)<1e-8);
  }
  assert.equal(get('radar-rim').querySelectorAll('text').map(t=>t.textContent).join(''),'NESW');
  assert.match(get('radar-hero').getAttribute('transform'),/rotate\(45\)/);
  assert.equal(get('radar-goal').getAttribute('visibility'),'visible');
  const bearingLabel=get('radar-bearing');
  assert.match(bearingLabel.textContent,/SW · 75 m/);
  const accessible=()=>assert.equal(bearingLabel.getAttribute('aria-label'),
    bearingLabel.title+' · '+bearingLabel.textContent);
  accessible();
  const box=get('island-chart').getAttribute('viewBox'), before=get('minimap').getAttribute('viewBox');
  get('radar-in').click();
  frame();
  assert.notEqual(get('minimap').getAttribute('viewBox'),before);
  assert.equal(get('island-chart').getAttribute('viewBox'),box);
  bus.emit('ListenerChanged',xy(-64.25,38.75));
  frame();
  assert.match(bearingLabel.textContent,/Arrived/);
  accessible();
  assert.equal(get('radar-goal').getAttribute('visibility'),'hidden');
  assert.ok(stage.querySelector('.tracked'));
});

test('click sets one ground pin, drag and pinch do not move it, clear never walks or changes a quest',async()=>{
  const {stage,game,frame,pointer,get,app:{bus}}=await setup();
  game.walk_to_world=assert.fail;
  const click=(x,y)=>{pointer('pointerdown',x,y);pointer('pointerup',x,y);frame();};
  click(435,350);
  assert.match(get('chart-distance').textContent,/NE · 5 m/);
  const zoom=()=>{
    get('chart-in').click();
    frame(performance.now()+220);
  };
  zoom();
  assert.equal(get('chart-reset').textContent,'125%');
  const box=get('island-chart').getAttribute('viewBox');
  pointer('pointerdown',10,10);
  pointer('pointermove',80,70);
  pointer('pointerup',80,70);
  assert.notEqual(get('island-chart').getAttribute('viewBox'),box);
  pointer('pointerdown',400,300);
  pointer('pointerdown',440,300,2);
  pointer('pointermove',580,300,2);
  pointer('pointerup',580,300,2);
  pointer('pointercancel',400,300);
  assert.equal(get('chart-reset').textContent,'380%');
  frame();
  assert.match(get('chart-distance').textContent,/NE · 5 m/);
  get('atlas-tab').click();
  frame();
  assert.equal(get('chart-clear').hidden,true);
  get('local-tab').click();
  frame();
  assert.equal(get('chart-reset').textContent,'380%');
  assert.match(get('chart-distance').textContent,/5 m/);
  bus.emit('ListenerChanged',xy(3,-4));
  frame();
  assert.match(get('chart-distance').textContent,/Arrived/);
  get('chart-clear').click();
  frame();
  assert.equal(get('chart-clear').hidden,true);
  assert.match(get('chart-objective').textContent,/Two Knocks/);
  get('chart-reset').click();
  frame();
  assert.ok(stage.querySelector('.tracked'));
  stage.onkeydown({target:stage,key:'Enter',preventDefault(){},stopPropagation(){}});
  frame();
  assert.match(get('chart-distance').textContent,/SW · 5 m/);
});

test('a cyan pin remains locatable with quests filtered and a moving target never drags the pin',async()=>{
  const {frame,get,pointer,pick,game,app:{bus}}=await setup();
  pointer('pointerdown',425,305);
  pointer('pointerup',425,305);
  get('chart-layers').children[0].click();
  frame();
  assert.ok(pick('waypoint')?.group.members.some(p=>p.pack===6));
  assert.equal(get('radar-bearing').hidden,false);
  assert.match(get('radar-bearing').textContent,/◆ N · 13 m/);
  game.patrol_position=()=>[5,-8];
  game.patrol_info=()=>'Hollow Echo';
  get('chart-layers').children[0].click();
  bus.emit('ObjectiveChanged',{site:'ring',quest:'Q0.1',goal:'Win the ring'});
  const start=performance.now();
  frame(start);
  await flush();
  frame(start+250);
  assert.match(get('radar-bearing').textContent,/★ NE · 9 m/);
  game.patrol_position=()=>[-6,8];
  frame(start+500);
  assert.match(get('radar-bearing').textContent,/★ SW · 10 m/);
  const star=pick('tracked-Q0.1');
  assert.equal(star.group.point.x,-6);
  assert.equal(star.group.point.z,8);
  assert.match(get('chart-distance').textContent,/N · 13 m/);
  game.patrol_position=()=>[];
  frame(start+750);
  assert.match(get('radar-bearing').textContent,/★ N · 13 m/);
});

test('all seven filters share per-character state, hide the track, and locate re-enables it',async()=>{
  const storage=new Map();
  const {get,hud,press,frame,state,app}=await setup(2,{localStorage:{
    getItem:k=>storage.get(k),setItem:(k,v)=>storage.set(k,v)}});
  const layers=get('chart-layers'), quick=get('radar-filters');
  assert.deepEqual(layers.children.map(b=>b.dataset.layer),['quest','way','work','npc','monster','dungeon','place']);
  assert.equal(get('territories').children.length,1);
  get('radar-layers').click();
  assert.equal(quick.hidden,false);
  quick.children[4].click();
  layers.children[0].click();
  frame();
  assert.equal(quick.children[0].getAttribute('aria-pressed'),'false');
  assert.equal(layers.children[4].getAttribute('aria-pressed'),'false');
  assert.equal(get('territories').children.length,0);
  assert.equal(get('radar-bearing').hidden,true);
  press('Escape');
  assert.ok(quick.hidden);
  assert.ok(get('map').classList.contains('visible'));
  hud.atlas.locateQuest({...first.target_coords,name:first.title});
  frame();
  assert.equal(quick.children[0].getAttribute('aria-pressed'),'true');
  hud.atlas.enter();
  assert.equal(layers.children[4].getAttribute('aria-pressed'),'false');
  state.character={...hero,char_id:81};
  hud.atlas.enter();
  assert.equal(layers.children[4].getAttribute('aria-pressed'),'true');
  assert.ok(storage.has('solvane.layers.'+hero.realm_id+'.'+hero.char_id));
  app.bus.emit('ZoneChanged',{local_map_id:'continent',space:0});
  frame();
  assert.equal(get('radar-pips').children.some(p=>p.getAttribute('data-layer')==='npc'),false);
});

test('overlapping marks preserve the tracked star, territory portraits, focus and explicit Set Waypoint',async()=>{
  const {app,frame,get,pick,press,panel,game,calls}=await setup();
  const star=pick('tracked-Q0.1');
  assert.ok(star.group.members.some(p=>p.resident==='elder_bellkeeper'));
  star.click();
  assert.match(panel.textContent,/Two Knocks/);
  panel.querySelector('.poi-neighbors').children[1].click();
  assert.match(panel.textContent,/District|Two Knocks/);
  const pack=pick('monster-6');
  pack.onpointerenter({pointerType:'mouse'});
  assert.equal(panel.querySelectorAll('figure').length,0);
  press('Escape');
  assert.equal(panel.hidden,true);
  game.patrol_position=()=>[5,-8];
  frame(performance.now()+500);
  assert.equal(pack.group.point.live,true);
  pack.onfocus();
  assert.match(panel.textContent,/Hollows · Echoes/);
  assert.deepEqual(panel.querySelectorAll('figcaption').map(label=>label.textContent),['Hollow Echo','Echo Wisp']);
  assert.equal(panel.querySelectorAll('figure').length,2);
  panel.querySelector('.poi-actions').lastElementChild.click();
  frame();
  assert.match(get('chart-distance').textContent,/9 m/);
  assert.equal(calls.some(([,method])=>method==='POST'),false);
  game.patrol_position=()=>[];
  frame(performance.now()+1000);
  assert.deepEqual([pack.group.point.x,pack.group.point.z],[1,-13]);
  assert.match(get('chart-distance').textContent,/9 m/);
  assert.equal(app.cluster([first,first],()=>[10,20],100,100)[0].members.length,2);
});

test('attuned waystones delegate one guarded intent, retry after rejection and close on authority',async()=>{
  const {get,frame,pick,panel,game}=await setup(0);
  let region=0,calls=0;
  const stone=pick('way-1'), warp=get('warp1');
  game.region=()=>region;
  warp.onclick=()=>{calls++;warp.hidden=true;get('map').classList.toggle('visible',false);};
  stone.click();
  const fast=panel.querySelector('.fast-travel');
  assert.ok(fast.disabled);
  get('stone1').setAttribute('class','lit');
  frame();
  assert.ok(fast.disabled);
  warp.hidden=false;
  frame();
  assert.equal(fast.disabled,false);
  game.online=()=>false;
  fast.click();
  assert.equal(calls,0);
  game.online=()=>true;
  fast.click();
  fast.click();
  frame();
  assert.equal(calls,1);
  assert.match(panel.textContent,/Travel requested/);
  warp.hidden=false;
  frame(performance.now()+500);
  assert.equal(get('map').classList.contains('visible'),true);
  assert.equal(fast.disabled,false);
  fast.click();
  region=1;
  frame();
  assert.equal(calls,2);
  assert.equal(get('map').classList.contains('visible'),false);
});

test('the guild chart contains the entire walk grid and follows a player upstairs',async()=>{
  const {app,get,frame,hud}=await setup(1);
  const hall=JSON.parse(read('../../assets/runtime/continent_meta.json')).interior_shrine;
  const [id,...bounds]=app.charts.shrine;
  assert.equal(get(id).hidden,false);
  assert.deepEqual(get(id).getAttribute('viewBox').split(' ').map(Number),bounds);
  const view=app.toViewport(bounds,840,740);
  const locations=[hall.spawn,hall.exit_door,hall.map_table_pos,xy(.25,1.75),xy(-9.75,1.25),
    xy(9.75,1.25),xy(-4.75,-3.75),xy(4.75,-3.75),xy(.25,-8.75)];
  for(const [i,surface] of hall.surfaces.entries()) {
    if(!surface) continue;
    locations.push(xy(hall.origin_x+(i%hall.grid_width+.5)*hall.cell_size,
      hall.origin_z+(Math.floor(i/hall.grid_width)+.5)*hall.cell_size));
  }
  for(const point of locations) {
    const [x,y]=view.xy(app.project('shrine',point));
    assert.ok(x>0 && x<840 && y>0 && y<740,JSON.stringify(point));
    const actual=app.unproject('shrine',...view.uv([x,y]));
    assert.ok(app.metres(point,actual)<1e-8);
  }
  const gallery=xy(.25,-8.75);
  const [x,y]=app.project('shrine',gallery).map(Math.round);
  get('player').setAttribute('transform','translate('+x+' '+y+') rotate(180)');
  frame();
  assert.ok(app.metres(app.readPin('shrine',get('player')),gallery)<.015);
  const [left,top,w,h]=get('minimap').getAttribute('viewBox').split(' ').map(Number);
  assert.equal(left+w/2,x);
  assert.equal(top+h/2,y);
  hud.atlas.locateQuest({...hall.map_table_pos,name:'Map Table'});
  assert.equal(get('shrine-goal').getAttribute('transform'),'translate(1260 300)');
  assert.equal(get('shrine-goal').getAttribute('visibility'),'visible');
});
