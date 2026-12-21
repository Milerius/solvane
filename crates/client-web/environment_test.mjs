import { test } from 'node:test';
import assert from 'node:assert/strict';
import { setImmediate as flush } from 'node:timers/promises';
import { fixture, hero } from './test/fixture.mjs';

const sky = (day = 995, override = false) => ({
  tick: 25082, day_phase_permille: day, phase: day > 800 ? 'LanternNight' : 'Dawn',
  sun_elevation_deg: -17, lanterns_on: true, override_active: override,
  weather_by_zone: Object.fromEntries(['valdoria','solmere','aethelwood','dawnbreak'].map((key,i) =>
    [key, {kind:['SunlitBreeze','MorningMist','PetalGusts','AlpineRain'][i],intensity_permille:810}]))
});

test('server keys, weather codes and shortest midnight arc with a clear crossover', async () => {
  const {app} = await fixture();
  const a = app.readForecast(sky(), 'valdoria');
  const b = app.readForecast(sky(5,true), 'dawnbreak');
  assert.equal(app.sampleSky(a,b,600).day,0);
  assert.equal(app.sampleSky(a,b,600).strength,0);
  assert.equal(app.sampleSky(a,b,1201).strength,.81);
  assert.equal(app.sampleSky(a,b,2000).code,3);
  assert.equal(app.sampleSky(a,b,2000).lamps,true);
  for (const bad of [NaN,-1,1000,undefined,'1']) assert.throws(() => app.readForecast({...sky(),day_phase_permille:bad},'valdoria'));
  assert.throws(() => app.readForecast(sky(),'ocean'));
  const invalid = sky();
  invalid.weather_by_zone.valdoria.intensity_permille = 1111;
  assert.throws(() => app.readForecast(invalid,'valdoria'));
});

test('polls every 15 seconds, uses local weather, posts F3 overrides then re-reads immediately', async () => {
  const {hud,game,app,replies,calls,get} = await fixture();
  const phases = [];
  game.set_environment = (...p)=>phases.push(p);
  const reads = () => calls.filter(c=>c.url==='/api/environment').length;
  replies.push(sky());
  hud.sky.frame(0);
  await flush();
  hud.sky.frame(1);
  assert.deepEqual(phases[0].slice(1),[0,.81,true]);
  app.bus.emit('RegionChanged',1);
  for (const t of [5,1250,14999]) hud.sky.frame(t);
  assert.equal(phases.at(-1)[1],2);
  assert.equal(reads(),1);
  assert.equal(calls.find(c=>c.url==='/api/environment').auth,undefined);
  replies.push(sky(1));
  hud.sky.frame(15000);
  await flush();
  assert.equal(reads(),2);
  app.bus.emit('ZoneChanged',{local_map_id:'dawnbreak'});
  assert.equal(get('crowd-presets').children.length,5);
  for (const [id,i,body] of [['sky-time',3,{time:'night'}],['sky-weather',3,{weather:'rain'}],['sky-time',4,{reset:true}]]) {
    const n=reads();
    replies.push(sky(930,true),sky(930,true));
    await get(id).children[i].click();
    assert.deepEqual(calls.at(-1).body,body);
    assert.equal(calls.at(-1).url,'/api/dev/environment');
    hud.sky.frame(16000);
    await flush();
    hud.sky.frame(17500);
    assert.equal(reads(),n+1);
    assert.deepEqual(phases.at(-1),[930,3,.81,true]);
  }
});

test('a weather-only preview keeps the clock moving across biome changes between polls',async()=>{
  const {hud,game,app,replies}=await fixture();
  const frames=[],weather={...sky(245,true),tick:7056};
  assert.throws(()=>app.readForecast({...weather,tick:-1},'valdoria'));
  game.set_environment=(...args)=>frames.push(args);
  replies.push(weather);
  hud.sky.frame(0);
  await flush();
  hud.sky.frame(8640);
  assert.equal(frames.at(-1)[0],248);
  app.bus.emit('RegionChanged',1);
  hud.sky.frame(8641);
  hud.sky.frame(11520);
  assert.ok(Math.abs(frames.at(-1)[0]-249)<1e-6);
  assert.equal(frames.at(-1)[1],2);
});

test('a partial sky snapshot survives a zone change and refreshes once without blocking frames',async()=>{
  const {hud,game,app,get,replies,calls}=await fixture();
  const frames=[],partial=sky();
  delete partial.weather_by_zone.dawnbreak;
  game.set_environment=(...args)=>frames.push(args);
  replies.push(partial,sky(90,true));
  hud.sky.frame(0);
  await flush();
  hud.sky.frame(1);
  app.bus.emit('ZoneChanged',{local_map_id:'dawnbreak'});
  hud.sky.frame(2);
  assert.match(get('forecast').textContent,/Retrying/);
  for(let t=3;t<50;t++) hud.sky.frame(t);
  await flush();
  hud.sky.frame(1300);
  assert.equal(calls.filter(c=>c.url==='/api/environment').length,2);
  assert.deepEqual(frames.at(-1),[90,3,.81,true]);
});

test('a late poll cannot undo a preview, 403 disables only sky controls, disconnect resets',async()=>{
  const {get,hud,game,replies} = await fixture();
  let resolve;
  replies.push(new Promise(r=>resolve=r),sky(930,true));
  hud.sky.frame(0);
  await get('sky-time').children[3].click();
  resolve(sky(10));
  await flush();
  assert.match(get('forecast').textContent,/Lantern Night/);
  replies.push(Object.assign(Error('production'),{status:403}));
  await get('sky-time').children[4].click();
  assert.ok(get('sky-weather').children.every(b=>b.disabled));
  assert.ok(!get('crowd-presets').children[1].disabled);
  game.online = () => false;
  hud.sky.frame(32000);
});

test('the four-second arrival sweeps over the terraces and returns to a live hero exactly once',async()=>{
  const {app,hud,game,get,env} = await fixture({...hero,milestones:{}},2);
  const poses=[];
  game.set_flyover = (...v)=>poses.push(v);
  hud.arrival.enter();
  app.bus.emit('ZoneChanged',{local_map_id:'dawnbreak'});
  assert.equal(hud.arrival.active(),true);
  for(let t=0;t<=4000;t+=20) hud.arrival.frame(730+t);
  assert.equal(poses.length,201);
  assert.ok(poses.every(v=>v.every(Number.isFinite)));
  assert.ok(poses[0][2]<-40 && poses[100][0]<-60 && poses.at(-1)[2]>40);
  assert.ok(poses.slice(1).every((v,i)=>v[6]<=poses[i][6] && poses[i][6]-v[6]<.022));
  assert.equal(poses.at(-1)[6],0);
  assert.equal(get('arrival-flight').hidden,true);
  hud.arrival.enter();
  app.bus.emit('ZoneChanged',{local_map_id:'dawnbreak'});
  assert.equal(hud.arrival.active(),false);
  app.worldKeys(game,{},assert.fail,assert.fail,assert.fail,hud);
  for(const key of ['Escape','Space']) {
    get('replay-arrival').click();
    hud.arrival.frame(500);
    assert.equal(poses.at(-1)[6],1);
    env.window.onkeydown({code:key,preventDefault(){},stopImmediatePropagation(){}});
    assert.equal(poses.at(-1)[6],0);
    assert.equal(hud.arrival.active(),false);
  }
  app.bus.emit('ZoneChanged',{local_map_id:'continent'});
  assert.equal(get('replay-arrival').hidden,true);
});

test('a failing presentation hook cannot starve the heartbeat or its siblings',async t=>{
  const {app} = await fixture();
  const queue=[],ticks=[],errors=[];
  globalThis.requestAnimationFrame = fn=>queue.push(fn);
  t.mock.method(console,'error',(...args)=>errors.push(args));
  const fail={frame(){throw Error('optional display layer')}};
  const noop=()=>{};
  app.startFrames({frame:t=>ticks.push(t)}, {sky:fail,arrival:fail,preview:{frame:noop},story:{frame:noop},glyphs:noop},noop,noop);
  for (const t of [7,15,2500,5010]) queue.shift()(t);
  assert.deepEqual(ticks,[7,15,2500,5010]);
  assert.equal(errors.length,2);
  assert.equal(queue.length,1);
});
