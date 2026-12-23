// The mainland chart takes its frame, land, districts and landmarks from the
// published map, so a larger export needs no change to the page.
import test from 'node:test';
import assert from 'node:assert/strict';
import { setImmediate as flush } from 'node:timers/promises';
import { fixture, hero, quests, read, catalog } from './test/fixture.mjs';

const exported=JSON.parse(read('../../assets/runtime/continent_meta.json'));
// The first export's frame and anchors, whatever map is committed today.
const at=(x,z)=>({x,y:0,z});
const today={...exported,grid_width:96,grid_depth:84,origin_x:-14,origin_z:-31,
  surfaces:exported.surfaces.slice(0,96*84),regions:exported.regions.slice(0,96*84),
  region_centers:[{region:0,...at(0,0)},{region:1,...at(24,2)},{region:2,...at(-4,-22)}],
  waystones:[{region:0,...at(-1.75,-4.68)},{region:1,...at(17.05,-.87)},{region:2,...at(.85,-26.7)}],
  points_of_interest:{solmere_abbey_terrace:at(18.25,1.75),aethelwood_ritual_circle:at(-5.75,-18.75),
    valdoria_waystone_arch:at(-1.75,-4.68),canopy_pivot:[1,2,3],lantern_positions:[[1,2,3]]},districts:undefined};
const island=JSON.parse(read('../../assets/runtime/dawnbreak_v2_meta.json'));
// 240 m by 210 m, every cell of today's map five times over in each direction.
function grand() {
  const [w,d]=[480,420], source=i=>Math.floor(Math.floor(i/w)/5)*96+Math.floor(i%w/5);
  const spread=list=>Array.from({length:w*d},(_,i)=>list[source(i)]);
  const names=['harbor','plaza','belfry','causeway','abbey','quay','glades','orchard','spring'];
  return {...today,grid_width:w,grid_depth:d,origin_x:-98,origin_z:-134,
    surfaces:spread(today.surfaces),regions:spread(today.regions),
    region_centers:[{region:0,...at(-15.75,18.25)},{region:1,...at(76.25,14.25)},{region:2,...at(-22.75,-78.75)}],
    waystones:[{region:0,...at(7.25,-12.75)},{region:1,...at(65.25,14.25)},{region:2,...at(-22.75,-69.75)}],
    points_of_interest:{valdoria_market_plaza:at(-30,40),solmere_reed_marshes:at(60.25,36.25),
      Bridge_Valdoria_Solmere:at(41.25,14.25),waterfall:at(-45,-1),valdoria_waterfall:at(-45,-1),valdoria_waystone_arch:at(7.25,-12.75),
      canopy_pivot:[1,2,3],lantern_positions:[[1,2,3]]},
    districts:names.map((id,i)=>({id,region:Math.floor(i/3),name:'The '+id,level_range:[15+3*i,18+3*i],
      center:at(-80+24*i,-100+20*i)}))};
}
const stone=(region_id,{x,z})=>({region_id,space:'Exterior',x,z});
async function setup(meta,space=0) {
  const calls=[];
  const book={zones:[],waystones:(meta.waystones ?? []).map(w=>stone(w.region,w)),items:[],recipes:[]};
  let serve=meta;
  const f=await fixture(hero,space,catalog,undefined,{fetch:async(url,options)=>{
    calls.push([url,options?.cache]);
    if(url==='/api/zone-meta/continent') return serve?Response.json(serve):new Response('',{status:503});
    return Response.json({'/api/encyclopedia':book,'/api/catalog':catalog,'/api/quests':{quests,npcs:island.npcs},
      '/api/zone-meta/dawnbreak':island}[url] ?? {});
  }});
  const {get,hud,game,app}=f;
  Object.assign(get('chart-stage'),{clientWidth:970,clientHeight:665,getBoundingClientRect:()=>({left:0,top:0})});
  game.region=()=>0;
  const frame=(now=performance.now())=>hud.atlas.frame(now);
  hud.atlas.open();
  const settle=async now=>{frame(now);for(let i=0;i<4;i++) await flush();frame(now);};
  const marks=()=>get('chart-marks').children.filter(b=>!b.hidden).flatMap(b=>b.group.members);
  await settle();
  return {...f,frame,settle,marks,calls,app,publish:next=>{serve=next}};
}
const near=(a,b)=>a.forEach((v,i)=>assert.ok(Math.abs(v-b[i])<1e-6,a+' vs '+b));

test('the first 96x84 export keeps the drawn chart and adds its landmarks',async()=>{
  const {app,get,marks,calls}=await setup(today);
  near(app.project('continent',at(0,0),true),[540,1040]);
  assert.equal(app.chartScale('continent'),30);
  assert.equal(get('drawn-lands').getAttribute('visibility'),undefined);
  assert.equal(get('fitted-lands').children.length,0);
  const ids=marks().map(p=>p.id);
  for(const id of ['way-0','way-1','way-2','place-solmere_abbey_terrace','place-aethelwood_ritual_circle']) assert.ok(ids.includes(id),id);
  // A stone already marks its arch, and the pivot of a tree is not a place.
  assert.equal(ids.some(id=>/waystone_arch|canopy|lantern/.test(id)),false);
  // The browser may keep the document but has to ask whether it changed.
  assert.deepEqual(calls.filter(([url])=>url.endsWith('/continent')),[['/api/zone-meta/continent','no-cache']]);
});

test('a 480x420 export refits land, names, districts and compass',async()=>{
  const meta=grand();
  const {app,get,marks,frame}=await setup(meta);
  near(app.project('continent',at(0,0),true),[708,914]);
  assert.equal(app.chartScale('continent'),6);
  for(const [x,z] of [[-98,-134],[142,-134],[-98,76],[142,76]]) {
    const [u,v]=app.project('continent',at(x,z),true);
    assert.ok(u>=120 && u<=1560 && v>=110 && v<=1370);
    const back=app.unproject('continent',...app.project('continent',at(x,z)));
    near([back.x,back.z],[x,z]);
  }
  assert.equal(get('drawn-lands').getAttribute('visibility'),'hidden');
  assert.match(get('fitted-lands').children[0].getAttribute('transform'),/^translate\(120 110\) scale\(3\)$/);
  // Every land cell is painted exactly once above the coast line.
  const cells=get('fitted-lands').querySelectorAll('path').filter(p=>p.dataset.surface ?? p.getAttribute('data-surface'))
    .flatMap(p=>[...p.getAttribute('d').matchAll(/h(\d+)v1/g)]).reduce((n,[,run])=>n+ +run,0);
  assert.equal(cells,meta.surfaces.filter(s=>s!==4).length);
  const titles=get('region-callouts').querySelectorAll('text');
  assert.equal(titles.length,3);
  for(const text of titles) {
    const region=['region_valdoria','region_solmere','region_aethelwood'].indexOf(text.dataset.key);
    near([+text.getAttribute('x'),+text.getAttribute('y')],app.project('continent',meta.region_centers[region]).map(Math.round));
  }
  assert.equal(get('region-leaders').getAttribute('visibility'),'hidden');
  const rows=marks(), harbor=rows.find(p=>p.id==='place-harbor');
  assert.equal(rows.filter(p=>/^place-(harbor|plaza|belfry|causeway|abbey|quay|glades|orchard|spring)$/.test(p.id)).length,9);
  assert.equal(harbor.name,'The harbor');
  assert.equal(harbor.summary,'Valdoria district · Lv 15 to 18');
  const plaza=rows.find(p=>p.id==='place-valdoria_market_plaza');
  assert.deepEqual([plaza.name,plaza.summary],['Market Plaza','Valdoria · Landmark']);
  assert.equal(rows.find(p=>p.id==='place-Bridge_Valdoria_Solmere').name,'Valdoria to Solmere Bridge');
  assert.deepEqual(rows.filter(p=>/waterfall/.test(p.id)).map(p=>p.name),['Waterfall']);
  // The compass shows the same 22 m as on the isle.
  app.bus.emit('ListenerChanged',at(10,-20));
  frame();
  const [x,y,w]=get('minimap').getAttribute('viewBox').split(' ').map(Number);
  near([w/2/6],[22*106/89]);
  near([x+w/2,y+w/2],[708+6*10,914-6*20]);
});

test('attuned stones of a large map are one click away',async()=>{
  const {get,frame,marks,game}=await setup(grand());
  let sent=0;
  get('warp2').onclick=()=>{sent++;};
  get('warp2').hidden=false;
  get('stone2').setAttribute('class','lit');
  frame();
  const stone=get('chart-marks').children.find(b=>!b.hidden && b.group.members.some(p=>p.id==='way-2'));
  stone.click();
  const card=get('poi-card');
  if(stone.group.point.id!=='way-2') card.querySelector('.poi-neighbors').children[stone.group.members.findIndex(p=>p.id==='way-2')].click();
  assert.match(card.textContent,/Aethelwood Waystone/);
  assert.equal(card.querySelector('.fast-travel').disabled,false);
  card.querySelector('.fast-travel').click();
  assert.equal(sent,1);
  assert.equal(game.region(),0);
  assert.ok(marks().length>9);
});

test('an unavailable or malformed map keeps the drawn chart and is asked for again',async()=>{
  for(const broken of [null,{},{...today,grid_width:-1},{...today,surfaces:[1]}]) {
    const {app,get,settle,marks,publish,calls}=await setup(broken ?? {waystones:today.waystones});
    if(!broken) assert.equal(marks().some(p=>p.layer==='place'),false);
    assert.equal(app.chartScale('continent'),30);
    assert.equal(get('fitted-lands').children.length,0);
    const count=()=>calls.filter(([url])=>url.endsWith('/continent')).length;
    assert.equal(count(),1);
    publish(grand());
    await settle(performance.now()+16_000);
    assert.equal(count(),2);
    assert.equal(app.chartScale('continent'),6);
  }
});

test('the isle asks for the mainland only once its World Atlas is open',async()=>{
  const {get,settle,calls,app}=await setup(grand(),2);
  const asked=()=>calls.some(([url])=>url.endsWith('/continent'));
  assert.equal(asked(),false);
  get('atlas-tab').click();
  await settle();
  assert.equal(asked(),true);
  assert.equal(app.chartScale('continent'),6);
});
