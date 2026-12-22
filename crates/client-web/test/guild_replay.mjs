// Feed a real Guild Hall login to the published binary on each graphics path.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { borrowFrames } from './battle_replay.mjs';
import { gpuHost } from './gpu_device.mjs';

function hallParts(bytes) {
  const {nodes,meshes,accessors}=JSON.parse(bytes.subarray(20,20+bytes.readUInt32LE(12)));
  const root=nodes.find(node=>node.name==='Interior_Shrine');
  const hall=[root,...root.children.map(i=>nodes[i])];
  assert.equal(hall.filter(n=>n.name.startsWith('Guild_Stair_')).length,2);
  assert.ok(hall.some(n=>n.name==='Continent_Map_Table'));
  // GL labels each VAO in upload order. Native commands use the mesh and primitive pair.
  let vao=0;
  const ids=meshes.map(m=>m.primitives.map(()=>vao++));
  return hall.flatMap(({mesh,name})=>meshes[mesh].primitives.map(({indices},i)=>({
    vao:ids[mesh][i], key:(1<<16)|(mesh<<8)|i, count:accessors[indices].count,
    mode:name==='Anim_Interior_Fire'?6:15
  })));
}

function nativeHall(parts,views) {
  const [frame,,,surfaces,,commands]=views;
  const draws=[];
  for(let i=0;i<commands.length;i+=6) {
    if(commands[i]>>>16!==1) continue;
    const mode=surfaces[commands[i+3]*40+6];
    draws.push([commands[i],commands[i+2],mode,commands[i+5]]);
  }
  assert.deepEqual(draws,parts.map(p=>[p.key,p.count,p.mode,3]),'interior color and shadow');
  return frame.slice(84,108); // FrameUniforms.lanterns
}

function glHall(parts,gl) {
  assert.ok(gl.modes.has(15) && gl.modes.has(6),'cutaway and animated fire');
  const draws=gl.draws.filter(([file])=>file===1).map(([,vao,n])=>[vao,n]);
  const hall=parts.map(p=>[p.vao,p.count]);
  assert.deepEqual(draws,[...hall,...hall],'interior shadow and color');
  return gl.uniforms.get('u_lanterns[0]');
}

export async function replayHall(quality,start,context,output) {
  const read=path=>readFileSync(new URL(path,output));
  const bytes=read('assets/transit_and_interior.glb');
  const {lantern_positions}=JSON.parse(read('assets/continent_meta.json')).interior_shrine;
  const login=readFileSync(new URL('guild_frame.txt',import.meta.url),'utf8').trim();
  const socket={close() {},send() {},readyState:1};
  let frames,renderer;
  async function bridge(api,memory) {
    const {prepareWebGPU}=await import(new URL('js/gpu/webgpu_bridge.js',output));
    const {boot,badge}=gpuHost();
    renderer=await prepareWebGPU({...boot,search:'?quality=low',supported:api.supports_webgpu,
      load:async url=>new Response(read(url.slice(1).split('?')[0]))});
    assert.ok(renderer,badge.textContent);
    frames=borrowFrames(renderer,memory);
    return renderer;
  }
  const {game,api}=await start(quality==='webgl2'?undefined:bridge);
  const connect=globalThis.connectWorld, gl=context();
  try {
    if(renderer) assert.ok(await renderer.setQuality(quality),renderer.graphics().reason);
    gl.upload=1;
    gl.next=0;
    game.stream(1,bytes);
    gl.upload=0;
    globalThis.connectWorld=()=>socket;
    game.enter_world('Mira',new Uint8Array(12),api.starter_equipment(0));
    socket.onmessage(new MessageEvent('message',{data:Uint8Array.from(Buffer.from(login,'hex')).buffer}));
    game.frame(16);
    gl.draws=[];
    gl.modes.clear();
    game.frame(32);
    assert.equal(game.local_map_id(),'shrine');
    assert.equal(game.story_near(0,0),false);
    assert.equal(document.getElementById('room').getAttribute('visibility'),'visible');
    if(renderer) assert.equal(renderer.graphics().mode,quality);
    const parts=hallParts(bytes);
    const lamps=frames?nativeHall(parts,frames.last):glHall(parts,gl);
    assert.equal(lamps.length,24);
    for(let i=0;i<24;i+=4) {
      assert.ok(lantern_positions.some(p=>p.every((v,k)=>Math.abs(lamps[i+k]-v)<.001)));
      assert.ok(lamps[i+3]>.9);
    }
    assert.ok(game.walk_to_world(.25,1.75),'Walk There accepts the Wave 33 table front');
  } finally {
    globalThis.connectWorld=connect;
    game.free();
  }
}
