// Execute the published binary (including the GLB reader, ECS schedule and draw
// paths) in Node. This records WebGL calls, it cannot validate GPU rasterization.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { gpuHost } from './gpu_device.mjs';
import { borrowFrames, replayBattle } from './battle_replay.mjs';
import { replaySpines } from './spine_replay.mjs';
import { replayHall } from './guild_replay.mjs';
import { replayMounts } from './mount_replay.mjs';
import { once } from 'node:events';
import { output, read, asset, classes, slots, binary, terrain, gl, components, checkPiece, upload, bootstrap } from './wasm_host.mjs';

async function run(bytes,label) {
  const {game,api}=await bootstrap(bytes,label);
  upload(game,9,'nature_foliage_pack.glb');
  gl.upload=0;
  ['transit_and_interior','solmere_chunk','aethelwood_chunk','heroes_pack','world_dawnbreak_v2',
    'dawnbreak_cast_pack','dawnbreak_v2_foliage'].forEach((pack,i)=>game.stream(i+1,asset(pack+'.glb')));
  assert.equal(gl.calls['u:pbr'],3,'world, actors and foliage reserve the Fast array');
  for(const key of Object.keys(gl.calls)) gl.calls[key]=0;
  gl.lookups=gl.pinReads=0;
  const summary=[];
  let time=16;
  for(const [id,hero] of classes.entries()) {
    if(!hero) continue;
    const appearance=new Uint8Array(12);
    appearance[0]=id;
    const outfits=slots.map((slot,i)=>{const a=new Uint8Array(4);a[slot]=4+i;return a});
    for(const [i,gear] of outfits.entries()) {
      game.set_studio(true,appearance,gear,0,i%3);
      gl.draws=[];
      game.frame(time+=16);
      summary.push(checkPiece(i,2,hero+' studio'));
    }
    game.set_studio(false,new Uint8Array(),new Uint8Array(),0,0);
    game.enter_world('Mira',appearance,api.starter_equipment(id));
    for(const [i,gear] of outfits.entries()) {
      game.wearables(gear);
      assert.deepEqual(game.equipment(),gear);
      gl.draws=[];
      game.frame(time+=16);
      summary.push(checkPiece(i,2,hero+' field'));
      gl.draws=[];
      game.draw_portrait(gear,.4,time/1000);
      assert.ok(gl.draws.some(([file])=>file===10+id),hero+' body');
      checkPiece(i,1,hero+' portrait');
      summary.push(gl.draws);
    }
    game.leave_world();
  }
  await replayMounts({game,api,gl,output,time});
  game.free();
  return summary;
}
test('published WASM mounts every signature on all rigs in the Studio, world and paperdoll',async()=>{
  const result=await run(binary,'published');
  assert.equal(result.length,108);
  assert.equal(gl.linked,8);
  const calls=gl.calls;
  assert.equal(calls.bufferData,0,'no dynamic buffer allocation in the frame loop');
  assert.ok(calls['u:u_lanterns[0]']>0 && calls['u:u_sight']>0);
  const draws=calls.drawElements+calls.drawArrays+calls.drawArraysInstanced;
  const submissions=calls.uniforms+calls.bindVertexArray+calls.useProgram+calls.enable+calls.disable+calls.depthMask;
  console.log('Frame submissions',JSON.stringify(calls));
  console.log(draws,'draws,',submissions,'state and uniform calls');
  console.log('Draw state',gl.trace());
  assert.equal(gl.lookups,0,'static HUD elements are bound at mount');
  assert.equal(gl.pinReads,0,'markers compare projected coordinates in Rust');
  console.log(gl.lookups,'WASM HUD lookups,',gl.pinReads,'marker transform reads');
  console.log(result.length,'draw traces,',gl.linked,'shader program pairs,',binary.length,'WASM bytes');
});

test('the published WASM embeds no map and hydrates each zone from its own exact stream',async()=>{
  const image=Buffer.from(binary);
  for(const stream of terrain) {
    // No 24-byte window of any payload survives in the module, in any segment.
    for(let i=24;i+24<=stream.length;i+=24) assert.equal(image.indexOf(stream.subarray(i,i+24)),-1);
  }
  const {game,api}=await bootstrap(binary,'terrain',undefined,undefined,[0]);
  const {Game}=api;
  assert.equal(game.missing_terrain(),undefined,'the backdrop stands on the mainland');
  for(const [space,stream] of terrain.entries()) {
    assert.equal(Game.terrain_key(space),stream.readUInt32LE(20));
    if(!space) continue;
    const flipped=Buffer.from(stream);
    flipped[400]^=1;
    for(const bad of [new Uint8Array(),stream.subarray(0,24),stream.subarray(0,-1),Buffer.concat([stream,Buffer.of(0)]),
      flipped,terrain[(space+1)%3]]) assert.equal(Game.load_terrain(space,bad),false);
    assert.ok(Game.load_terrain(space,stream));
    assert.ok(Game.load_terrain(space,stream),'a repeated download is harmless');
  }
  assert.equal(Game.load_terrain(3,terrain[1]),false,'unregistered space');
  game.enter_world('Mira',new Uint8Array(12),api.starter_equipment(0));
  game.frame(16);
  assert.equal(game.missing_terrain(),undefined);
  game.free();
});

for(const quality of ['low','cinema4k']) test(quality+' published WASM borrows its own frame, then replays resident gear on GL after device loss',async()=>{
  const {prepareWebGPU}=await import(new URL('js/gpu/webgpu_bridge.js',output));
  const {boot,badge,calls,surface,lost}=gpuHost();
  let frames,renderer;
  const {game,api}=await bootstrap(binary,'webgpu-'+quality,async(api,memory)=>{
    renderer=await prepareWebGPU({...boot,search:'?quality=low',supported:api.supports_webgpu,
      load:async url=>new Response(read(url.slice(1).split('?')[0]))});
    assert.ok(renderer,badge.textContent);
    frames=borrowFrames(renderer,memory);
    return renderer;
  });
  const {sizes}=frames;
  assert.ok(await renderer.setQuality(quality),renderer.graphics().reason);
  assert.equal(calls.submit,1,'backdrop before login');
  const gear=Uint8Array.of(4,0,0,0);
  game.set_studio(true,new Uint8Array(12),gear,0,0);
  game.frame(16);
  assert.equal(badge.textContent,'WebGPU');
  assert.equal(calls.submit,2);
  assert.ok(calls.draws.some(([name])=>name==='hero'));
  assert.equal(gl.draws.length,0,'no duplicate GL world or studio geometry');
  const [frame,player,models,surfaces,bones,draws]=sizes[1];
  assert.deepEqual([frame,player],[480,16]);
  assert.equal(models/64,surfaces/160);
  assert.ok(bones>=24*64 && draws>0 && draws%24===0);
  let time=16;
  for(const [id,hero] of classes.entries()) {
    if(!hero) continue;
    const appearance=new Uint8Array(12);
    appearance[0]=id;
    for(const [i,slot] of slots.entries()) {
      const worn=new Uint8Array(4);
      worn[slot]=4+i;
      game.set_studio(true,appearance,worn,0,0);
      game.frame(time+=16);
      assert.deepEqual([...frames.body],[id]);
      assert.deepEqual(frames.outfit,components[i].map(([,count],p)=>[i,p,0,count,1,3]),hero+' piece '+i);
    }
  }
  assert.equal(calls.submit,38);
  if(quality==='cinema4k') assert.ok(calls.draws.some(([name])=>name==='cloak'));
  const total=38+replayBattle(game,api,gl,time,frames)+await replayMounts({game,api,gl,output,time:time+2000,native:()=>frames.last});
  assert.equal(badge.textContent,'WebGPU');
  assert.equal(renderer.graphics().mode,quality,renderer.graphics().reason);
  const completed=calls.passes.filter(label=>label==='AgX, FXAA and upscale');
  assert.equal(completed.length,quality==='cinema4k'?total-1:0,'grade every high-tier frame');
  assert.equal(calls.submit,total,'every overlay follows a native frame');
  assert.equal(gl.draws.length,0);
  assert.ok(gl.occluders>0,'field geometry only primes the overlay depth');
  game.leave_world();
  game.set_studio(true,Uint8Array.of(6,...new Uint8Array(11)),Uint8Array.of(0,0,9,0),0,0);
  lost.resolve({reason:'unknown'});
  await Promise.resolve();
  game.frame(time+=4000);
  checkPiece(5,2,'first fallback frame');
  assert.equal(surface.attached,false);
  assert.equal(badge.textContent,'WebGL2 · device lost');
  gl.draws=[];
  game.frame(time+=16);
  checkPiece(5,2,'pinned fallback');
  assert.equal(sizes.length,total+1);
  replayBattle(game,api,gl,time);
  assert.equal(calls.submit,total);
  game.free();
  assert.equal(calls.destroyed,1);
});
for(const quality of ['webgl2','low','cinema4k']) {
  test(quality+' replays continuous dungeons, gate motion and all three tactical modes',
    ()=>replaySpines(quality,bridge=>bootstrap(binary,'spine-'+quality,bridge),()=>gl,output,upload));
  test(quality+' published Guild Hall draws both flights and lights the entrance',async()=>{
    const start=makeBridge=>bootstrap(binary,'hall-'+quality,makeBridge);
    await replayHall(quality,start,()=>gl,output);
  });
}

test('native frames do not require a GL context, and losing both offers one retry',async()=>{
  const {prepareWebGPU}=await import(new URL('js/gpu/webgpu_bridge.js',output));
  const {boot,badge,calls,surface,lost}=gpuHost();
  let retries=0;
  const {game}=await bootstrap(binary,'native-only',async api=>{
    document.getElementById('world-canvas').getContext=()=>null;
    return prepareWebGPU({...boot,supported:api.supports_webgpu,onUnavailable:()=>retries++});
  });
  game.stream(7,asset('dawnbreak_v2_foliage.glb'));
  game.set_studio(true,new Uint8Array(12),Uint8Array.of(4,0,0,0),0,0);
  game.frame(16);
  assert.equal(gl.linked,0);
  assert.equal(calls.submit,2);
  assert.ok(calls.draws.some(([name])=>name==='hero'));
  assert.equal(badge.textContent,'WebGPU');
  lost.resolve({reason:'unknown'});
  await Promise.resolve();
  game.frame(32);
  game.frame(48);
  assert.equal(retries,1);
  assert.equal(calls.submit,2);
  assert.equal(surface.attached,false);
  assert.match(badge.textContent,/WebGL2 unavailable/);
  game.free();
});

async function checkArrival(game,receive,meta) {
  const {arrivalPose}=await import(new URL('js/ui/cinematics.js?v=32',output));
  const poi=meta.points_of_interest;
  const raise=(p,y)=>({...p,y:p.y+y});
  const samples=[
    [0,raise(poi.blossom_grove,4)],
    [1200,{x:-64,y:15.5,z:-13.5}], // Hub of the exported windmill sails.
    [2000,poi.waterfalls[0]],
    [2400,raise(poi.waterfalls[0],-5.6)],
    [3400,raise(poi.awakening_dais,1)],
    [4000,raise(meta.spawn,1.05)]
  ];
  for(const [t,p] of samples) {
    game.set_flyover(...arrivalPose(t));
    await receive(t===4000);
    const vp=gl.uniforms.get('skyView');
    const clip=[0,1,2,3].map(i=>vp[i]*p.x+vp[i+4]*p.y+vp[i+8]*p.z+vp[i+12]);
    const [x,y,z]=clip.map(n=>n/clip[3]);
    assert.ok(clip[3]>0 && Math.abs(z)<1 && Math.abs(x)<.90 && Math.abs(y)<.82,
      'arrival '+t+'ms, NDC '+[x,y,z]);
    if(t===4000) assert.ok(Math.hypot(x,y)<.015);
  }
}

async function checkElder(game,receive,meta) {
  const uniforms=gl.uniforms;
  const {x,z}=meta.npcs.find(n=>n.key==='elder_bellkeeper').stand;
  const arrived=()=>game.story_near(Math.round(x*1000),Math.round(z*1000));
  assert.equal(arrived(),false);
  assert.ok(game.walk_to_world(x,z));
  while(!arrived()) await receive();
  assert.ok(game.telemetry()[4]>0);
  game.focus_speaker(4);
  game.set_npc_mouth(4,1);
  game.set_npc_mouth(20,0);
  gl.modes.clear();
  const swoop=performance.now();
  while(performance.now()-swoop<620) await receive(false);
  assert.ok(gl.modes.has(19),'speaking elder submitted');
  assert.equal(uniforms.get('keeper')[3],1);
  assert.ok(Math.abs(uniforms.get('u_cam_pos')[1]-meta.npcs[0].stand.y-1.45)<.25);
  game.set_npc_mouth(4,.25);
  await receive(false);
  assert.equal(uniforms.get('keeper')[3],.25);
  game.focus_speaker(255);
  const released=performance.now();
  while(performance.now()-released<420) await receive(false);
  assert.equal(uniforms.get('keeper')[3],0);
  assert.ok(uniforms.get('u_cam_pos')[1]>meta.npcs[0].stand.y+2);
  game.reduced_motion(true);
  game.focus_speaker(4);
  game.set_npc_mouth(4,.5);
  await receive();
  assert.equal(uniforms.get('keeper')[3],.5);
  assert.ok(uniforms.get('u_cam_pos')[1]>meta.npcs[0].stand.y+2);
  game.focus_speaker(255);
  game.reduced_motion(false);
}

// Opt in with LIVE_ZONE=1 after building the authoritative server. Wait for
// actual room packets rather than advancing prediction on synthetic timers.
if(process.env.LIVE_ZONE) test('a server-confirmed guest keeps the mesh en route to the Elder and mounts each signature in combat',async t=>{
  const {server}=await import('./live_zone.mjs');
  // Node's WebSocket has no browser HTTPS Origin. Use the loopback development
  // listener with a real guest session. The signed HTTP tests run in prod mode.
  const fetch=await server(t,'dev'), {game}=await bootstrap(binary,'socket');
  const guest=await fetch('/api/auth/guest',{method:'POST'});
  const {characters:[char],session_token:token}=await guest.json();
  const url=new URL('/ws/world',guest.url);
  url.protocol='ws:';
  let socket;
  globalThis.connectWorld=()=>socket=new WebSocket(url,['world.v8','session.'+token]);
  t.after(()=>{game.leave_world();game.free()});
  upload(game,7,'monsters_pack.glb');
  upload(game,8,'world_npcs_and_altars.glb');
  ['world_dawnbreak_v2','dawnbreak_cast_pack','dawnbreak_v2_foliage'].forEach((pack,i)=>game.stream(i+5,asset(pack+'.glb')));
  gl.upload=0;
  const meta=await (await fetch('/api/zone-meta/dawnbreak')).json();
  assert.equal(char.worn[0],'helm_thistledown');
  const gear=Uint8Array.from(char.equipment_bytes);
  game.enter_world(char.name,Uint8Array.from(char.appearance_bytes),gear);
  const signal=AbortSignal.timeout(75000);
  await once(socket,'open',{signal});
  assert.equal(socket.protocol,'world.v8');
  gear[0]=4;
  game.wearables(gear);
  async function receive(expectHero=true) {
    await once(socket,'message',{signal});
    gl.draws=[];
    game.frame(performance.now());
    assert.ok(game.online(),'lost room connection');
    assert.equal(game.space(),2);
    assert.deepEqual(game.equipment(),gear);
    if(expectHero) assert.ok(gl.draws.some(([file,mesh])=>file===17 && mesh===components[0][0][0]),'cap draw');
  }
  await receive();
  const uniforms=gl.uniforms;
  const day=uniforms.get('u_light'),ground=uniforms.get('u_cam_pos');
  game.set_environment(930,3,.75,true);
  game.set_flyover(-48,9,-25,.41,.8,31,1);
  await receive(false);
  assert.deepEqual(uniforms.get('climate'),[930,3,.75,1]);
  assert.notDeepEqual(uniforms.get('u_light'),day);
  assert.ok(uniforms.get('u_cam_pos')[1]>ground[1]+5);
  game.set_environment(NaN,0,1,false);
  game.set_flyover(0,0,0,0,0,1,0);
  await receive();
  assert.deepEqual(uniforms.get('climate'),[930,3,.75,1]);
  game.set_environment(470,0,0,false);
  for(const [phase,code] of [[90,1],[680,2],[470,0]]) {
    game.set_environment(phase,code,1,phase===90);
    await receive();
    assert.deepEqual(uniforms.get('climate'),[phase,code,1,Number(phase===90)]);
  }
  await checkArrival(game,receive,meta);
  await checkElder(game,receive,meta);
  console.log('Room sky, light matrix, flyover, speech mode, aperture and release OK');
  const ring=meta.monster_patrol_anchors.find(n=>n.key==='hollow_echo').stand;
  assert.ok(game.walk_to_world(ring.x,ring.z));
  const near=()=>game.story_near(Math.round(ring.x*1000),Math.round(ring.z*1000));
  while(!near()) await receive();
  const button=document.getElementById('interact');
  while(button.getAttribute('data-pack')!=='6') await receive();
  button.onclick(new Event('click'));
  while(!game.combat_stats()[2]) await receive();
  assert.equal(game.encounter_id(),6);
  // Change only the local mesh selection. No gear intent is sent in battle.
  for(const [i,slot] of slots.entries()) {
    const view=new Uint8Array(4); view[slot]=4+i; game.wearables(view);
    gl.draws=[]; game.frame(performance.now());
    checkPiece(i,2,'Hollow Echo');
  }
  game.wearables(gear); assert.deepEqual(game.equipment(),gear);
  assert.ok(gl.calls.bufferSubData>0 && gl.calls.drawElementsInstanced>0);
  console.log(gl.calls.bufferSubData,'botanical updates for',gl.calls.drawElementsInstanced,'instanced draws');
  assert.ok(gl.calls.uploadBytes>0 && gl.calls.uploadBytes<gl.calls.fullBytes,'partial foliage uploads');
  console.log(gl.calls.uploadBytes,'bytes uploaded vs',gl.calls.fullBytes,'for the same full prefixes');
});
