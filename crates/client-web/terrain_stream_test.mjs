// The page hydrates one compact map per zone from the room's own server. The
// published engine embeds none of them (see test/wasm_smoke.mjs).
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { setImmediate as flush } from 'node:timers/promises';

const maps=['continent','shrine','dawnbreak'];
const streams=maps.map(name=>readFileSync(new URL('../../assets/runtime/terrain/'+name+'.terrain',import.meta.url)));
const page=readFileSync(new URL('static/js/main.js',import.meta.url),'utf8');
let revision=0;

// The checksum and refusal rules of the engine, without its decoder.
async function setup(t,serve=space=>new Response(streams[space])) {
  const calls=[], ready=new Set(), saved=globalThis.fetch;
  t.after(()=>{globalThis.fetch=saved});
  globalThis.fetch=async url=>{
    calls.push(url);
    return serve(maps.findIndex(name=>url.includes('/'+name)),calls.length);
  };
  class Game {
    static terrain_key(space) {return streams[space].readUInt32LE(20)}
    static load_terrain(space,bytes) {
      assert.ok(bytes instanceof Uint8Array);
      if(!streams[space].equals(bytes)) return false;
      ready.add(space);
      return true;
    }
    zone=0;
    missing_terrain() {return ready.has(this.zone)?undefined:this.zone}
  }
  const terrain=await import('./static/js/terrain.js?case='+revision++);
  return {...terrain,Game,calls,ready};
}

test('each map is requested once, under the checksum of this build',async t=>{
  const {loadTerrain,Game,calls,ready}=await setup(t);
  await Promise.all([0,1,2,0,2].map(space=>loadTerrain(Game,space)));
  await loadTerrain(Game,1);
  assert.deepEqual([...ready],[0,1,2]);
  assert.deepEqual(calls,maps.map((name,i)=>
    '/api/zone-terrain/'+name+'?v='+streams[i].readUInt32LE(20).toString(16).padStart(8,'0')));
  for(const url of calls) assert.match(url,/\?v=[0-9a-f]{8}$/);
});

test('an unavailable, truncated or foreign map is refused and can be retried',async t=>{
  const broken=[()=>new Response('',{status:503}),()=>{throw new TypeError('offline')},
    ()=>new Response(streams[2].subarray(0,900)),()=>new Response(streams[0])];
  const {loadTerrain,Game,calls,ready}=await setup(t,(space,n)=>broken[n-1]?.() ?? new Response(streams[space]));
  for(const _ of broken) await assert.rejects(loadTerrain(Game,2));
  assert.equal(ready.size,0);
  await loadTerrain(Game,2);
  assert.ok(ready.has(2));
  assert.equal(calls.length,broken.length+1);
});

test('a crossing hydrates the new zone and an outage retries without flooding',async t=>{
  let offline=true;
  const {followTerrain,loadTerrain,Game,calls,ready}=await setup(t,
    space=>space===2 && offline?new Response('',{status:502}):new Response(streams[space]));
  const warnings=[], warn=console.warn;
  console.warn=(...text)=>warnings.push(text);
  t.after(()=>{console.warn=warn});
  await loadTerrain(Game,0);
  const game=new Game(), frame=followTerrain(game);
  for(let time=0;time<1000;time+=16) frame(time);
  assert.equal(calls.length,1,'the mainland is already here');
  game.zone=2;
  for(let time=1000;time<2900;time+=16) {frame(time);await flush();}
  assert.equal(calls.length,2,'one request per retry window');
  assert.equal(warnings.length,1);
  offline=false;
  frame(3100);
  await flush();
  await flush();
  assert.ok(ready.has(2));
  for(let time=3200;time<9000;time+=16) frame(time);
  assert.equal(calls.length,3);
});

test('boot hydrates the mainland before the engine lays out its scene',()=>{
  const loaded=page.indexOf('loadTerrain(Game,0)'), scene=page.indexOf('Game.new_backdrop(');
  assert.ok(loaded>0 && loaded<scene);
  assert.doesNotMatch(page,/collision/);
  const session=readFileSync(new URL('static/js/session.js',import.meta.url),'utf8');
  assert.match(session,/followTerrain\(game\)/);
});
