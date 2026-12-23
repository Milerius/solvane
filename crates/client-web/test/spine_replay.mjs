// The protocol-models replay records two actual descents. Inspect the views
// borrowed by WebGPU, the encoded render passes, and the shared GL overlay.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { borrowFrames } from './battle_replay.mjs';
import { gpuHost } from './gpu_device.mjs';

const path='../../../testing/protocol-models/tests/replay/spine_frames.txt';
const visits=String(readFileSync(new URL(path,import.meta.url))).trim().split(/^\[/m).slice(1);
// The export places the Belfry facade. Without an entrance it stands at the arch.
const land=JSON.parse(readFileSync(new URL('../../../assets/runtime/continent_meta.json',import.meta.url)));
const belfry=land.sunken_belfry_entrance?.portal_pos??land.waystones[0];
const near=(x,y)=>assert.ok(Math.abs(x-y)<.0001,`expected ${y}, found ${x}`);

function state(gl,frames,id,calls) {
  const list=[];
  let arena,rows,fx,lights,cost;
  if(frames) {
    const [frame,,models,surfaces,,commands]=frames.last;
    assert.equal(frame.byteLength,480);
    arena=frame.slice(48,52);
    rows=frame.slice(52,84);
    lights=frame.slice(84,108);
    fx=frame.slice(116,120);
    const n=models.length/16;
    for(let i=0;i<commands.length;i+=6) {
      const file=commands[i]>>>16;
      if(file!==8 && file!==10 && file!==11) continue;
      assert.equal(file,id,'private scene isolation');
      const j=commands[i+3];
      const model=Array.from({length:16},(_,k)=>models[4*((k>>2)*n+j)+(k&3)]);
      list.push([surfaces[j*40+6],model]);
    }
    cost=calls.indexed.filter(([file])=>file==='GLB '+id).length;
  } else {
    arena=gl.uniforms.get('arena');
    rows=gl.uniforms.get('arenaRows[0]');
    lights=gl.uniforms.get('u_lanterns[0]');
    fx=gl.uniforms.get('u_combat_fx');
    const draws=gl.architecture.filter(([file])=>[108,110,111].includes(file));
    cost=draws.length;
    // The first pass draws the sole shadow caster, the shared masonry.
    assert.equal(draws.length,25);
    for(const [file,mode,model] of draws.slice(1)) {
      assert.equal(file,id+100,'private scene isolation');
      if(mode!==undefined) list.push([mode,model]);
    }
  }
  assert.equal(list.length,24,'all rooms, corridors, sea, stele and doors');
  for(const mode of [2,6,17,19,23,24,25,26]) assert.ok(list.some(([m])=>m===mode),'missing mode '+mode);
  assert.equal(list.filter(([m])=>m===19).length,4,'permanent resonators');
  assert.ok(cost>0 && cost+gl.grids.length<=32,'dungeon calls '+cost+' grid '+gl.grids.length);
  assert.equal(lights.length,24);
  for(let i=3;i<24;i+=4) assert.ok(lights[i]>.9);
  assert.ok(rows[15]>0,'positive eye depth');
  near(fx[3],1.15);
  return {arena,rows,lights,fx,cost,list};
}

function exterior(gl,frames,id) {
  const portals=[];
  if(frames) {
    const [,,models,surfaces,,commands]=frames.last;
    for(let i=0;i<commands.length;i+=6) {
      const file=commands[i]>>>16;
      assert.ok(file!==8 && file!==10,'no dungeon geometry outdoors');
      if(file!==11) continue;
      const j=commands[i+3];
      portals.push([surfaces[j*40+6],models[3*models.length/4+4*j]]);
    }
  } else {
    for(const [file,mode,model] of gl.architecture) {
      assert.ok(file!==108 && file!==110,'no dungeon geometry outdoors');
      if(file===111 && mode!==undefined) portals.push([mode,model[12]]);
    }
  }
  // GL records shadow and colour submissions. The GPU packet has one
  // command per mesh with a pass mask.
  const expected=frames?[6,17,25]:[6,6,17,17,25,25];
  assert.deepEqual(portals.map(([mode])=>mode).sort((a,b)=>a-b),expected,
    'one local entrance with two braziers and banners');
  for(const [,x] of portals) near(x,id===8?belfry.x:59);
}

function grid(gl,stage) {
  assert.equal(gl.grids.length,1,'one tactical draw');
  const [[count,values]]=gl.grids;
  assert.equal(values.length,count*4);
  const modes=values.filter((_,i)=>i%4===3).map(v=>v%64);
  const heights=values.filter((_,i)=>i%4===1);
  assert.deepEqual([43,47,49].map(m=>modes.filter(v=>v===m).length),[6,6,[3,4,8][stage-1]]);
  near(Math.min(...heights),[0,1,2.4][stage-1]);
  near(Math.max(...heights),[0,1,3][stage-1]);
  assert.ok(count>=148 && count<=169);
}

// The GPU packet addresses meshes. GL assigns a vertex array per primitive.
function actorMeshes(read,gpu) {
  const meshes=new Map();
  for(const [slot,file] of [[6,'dawnbreak_cast_pack'],[9,'act1_cast_pack'],
                            [7,'monsters_pack'],[8,'world_npcs_and_altars']]) {
    const bytes=read('assets/'+file+'.glb');
    const {meshes:parts}=JSON.parse(bytes.subarray(20,20+bytes.readUInt32LE(12)));
    const textured=slot===7 || slot===8;
    const key=gpu?(textured?16+slot:slot):(textured?slot:100+slot);
    meshes.set(key,parts.flatMap(m=>gpu?[m.name]:m.primitives.map(()=>m.name)));
  }
  return meshes;
}

function checkCast(gl,frames,meshes,id,stage,walking) {
  const records=frames?Array.from(frames.last[5]).filter((_,i)=>i%6===0)
    .map(k=>[k>>>16,(k>>>8)&255]):gl.draws;
  const actors=records.map(([asset,i])=>meshes.get(asset)?.[i]).filter(n=>n?.startsWith('Mob_'));
  const rooms=id===8?[['BronzeSentinel'],['TideLurker','ThornStalker'],['BellArchon_Boss']]:
    [['ThornWisp'],['TideSentinel'],['BellArchon']];
  // Each courtyard fills up to four, five, then six bodies with onlookers.
  // They share three textured meshes and never enter the fight.
  const crowd=id===8?['BellHound','ThornWisp','TideSentinel','BellHound','ThornWisp']:
    ['TideSentinel','ThornWisp','TideSentinel','ThornWisp','BellHound'];
  const onlookers=id===8?[2,3,5]:[3,3,5];
  const visible=[stage,...(walking && stage<3?[stage+1]:[])].flatMap(room=>
    [...rooms[room-1],...(walking?crowd.slice(0,onlookers[room-1]):[])]);
  assert.deepEqual(new Set(actors),new Set(visible.map(name=>'Mob_'+name)),
    walking?'current and adjacent patrols with their onlookers':'active encounter cast');
}

function exercise(game,gl,frames,calls,id,send,advance,meshes) {
  const inspect=()=>state(gl,frames,id,calls);
  for(let stage=1;stage<=3;stage++) {
    send(stage+'-floor');
    advance(2);
    const floor=inspect();
    checkCast(gl,frames,meshes,id,stage,true);
    assert.equal(gl.grids.length,0);
    if(stage===1) assert.ok(floor.lights.some((v,i)=>i%4===2 && Math.abs(v+8.42)<.001),'lit north gate');
    send(stage+'-place');
    advance(5);
    const placing=inspect();
    checkCast(gl,frames,meshes,id,stage,false);
    assert.ok(placing.fx[0]>0 && placing.fx[0]<1,'fade in');
    assert.ok(placing.fx[1]>.4 && placing.fx[1]<1);
    advance(6);
    near(inspect().fx[0],1);
    advance(11);
    const {arena,fx,rows}=inspect();
    near(fx[1],.4);
    near(fx[2],0);
    assert.ok(rows[31]>0,'active fighter eye depth');
    near(arena[2],[0,-19,-40][stage-1]);
    grid(gl,stage);
    for(const style of [1,2,0]) {
      const code=game.board_view(0);
      advance(1);
      const packet=inspect();
      near(packet.fx[2],style);
      assert.equal(code%3,style);
      grid(gl,stage);
    }
    send(stage+'-active');
    advance(3);
    for(const [duration,opacity] of [[22,0],[2,1],[22,.4]]) {
      game.board_view(1);
      advance(duration);
      near(inspect().fx[1],opacity);
    }
    send(stage+'-clear');
    advance(3);
    const retiring=inspect();
    assert.ok(retiring.fx[0]>0 && retiring.fx[0]<1,'fade out');
    near(retiring.fx[1],1);
    near(retiring.arena[3],-1);
    assert.equal(gl.grids.length,0);
    advance(22);
    const clear=inspect();
    near(clear.fx[0],0);
    const gate=[-7.2,-27.2,-48.5][stage-1];
    const leaves=packet=>packet.list.filter(([m,t])=>m===17 && Math.abs(t[14]-gate)<.01);
    const opening=leaves(retiring),open=leaves(clear);
    assert.equal(open.length,2,'two leaves');
    for(let k=0;k<2;k++) {
      const start=leaves(floor)[k][1], end=open[k][1];
      assert.ok(Math.abs(start[0])>.9 && Math.abs(end[0])<.2);
      assert.notDeepEqual(opening[k][1],end);
    }
    if(stage<3) for(let j=1;j<=6;j++) {
      send(stage+'-step-'+j);
      advance(4);
      inspect();
    }
  }
  send('reveal');
  advance(2);
  inspect();
  send('exit');
  advance(2);
}

export async function replaySpines(quality,start,context,output,upload) {
  const read=file=>readFileSync(new URL(file,output));
  let frames,renderer,calls,clock=0;
  async function bridge(api,memory) {
    const {prepareWebGPU}=await import(new URL('js/gpu/webgpu_bridge.js',output));
    const host=gpuHost();
    calls=host.calls;
    renderer=await prepareWebGPU({...host.boot,search:'?quality=low',supported:api.supports_webgpu,
      load:async url=>new Response(read(url.slice(1).split('?')[0]))});
    assert.ok(renderer,host.badge.textContent);
    frames=borrowFrames(renderer,memory);
    return renderer;
  }
  const {game,api}=await start(quality==='webgl2'?undefined:bridge);
  const gl=context(), connect=globalThis.connectWorld;
  function advance(n) {
    for(let i=0;i<n;i++) {
      gl.grids=[];
      gl.architecture=[];
      gl.draws=[];
      if(calls) calls.indexed=[];
      game.frame(clock+=50);
    }
    if(renderer) assert.equal(renderer.graphics().mode,quality);
  }
  try {
    if(renderer) assert.ok(await renderer.setQuality(quality),renderer.graphics().reason);
    upload(game,7,'monsters_pack.glb');
    upload(game,8,'world_npcs_and_altars.glb');
    for(const [slot,file] of [[6,'dawnbreak_cast_pack'],[8,'dungeon_belfry'],[9,'act1_cast_pack'],
                               [10,'dungeon_crypt'],[11,'dungeon_entrances']]) {
      gl.upload=100+slot;
      gl.next=0;
      game.stream(slot,read('assets/'+file+'.glb'));
    }
    gl.upload=0;
    const meshes=actorMeshes(read,!!renderer);
    for(const visit of visits) {
      const [tag,...lines]=visit.trim().split('\n'), id=tag==='belfry]'?8:10;
      const packets=new Map(lines.map(row=>row.split(' ')));
      const socket={close(){},send(){},readyState:1};
      const send=key=>socket.onmessage(new MessageEvent('message',{
        data:Uint8Array.from(Buffer.from(packets.get(key),'hex')).buffer
      }));
      globalThis.connectWorld=()=>socket;
      game.enter_world('Mage',new Uint8Array(12),api.starter_equipment(0));
      send('welcome');
      advance(2);
      exterior(gl,frames,id);
      exercise(game,gl,frames,calls,id,send,advance,meshes);
      game.leave_world();
    }
  } finally {
    globalThis.connectWorld=connect;
    game.free();
  }
}
