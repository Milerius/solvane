// Ride through the published binary on either renderer: the lazy pack, a
// Stables preview, then a replicated mount under the hero and under a peer.
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
const rows=String(readFileSync(new URL('battle_frames.txt',import.meta.url))).trim().split('\n');
const SEAT=512, PARTS=4;

class Message extends Event {
  constructor(row) { super('message'); this.data=Uint8Array.from(Buffer.from(row,'hex')).buffer; }
}

export async function replayMounts({game,api,gl,output,time,native}) {
  const calls={...gl.calls}, {lookups,pinReads}=gl, connect=globalThis.connectWorld, message=globalThis.MessageEvent, socket={close() {},send() {},readyState:1};
  const {installMounts,previewMount}=await import(new URL('js/mounts.js?v=32',output));
  // Published imports carry a content hash. Share the state of the mount module.
  const [,state]=/from '\.\/(state\.js[^']*)'/.exec(String(readFileSync(new URL('js/mounts.js',output))));
  const {sessionState}=await import(new URL('js/'+state,output));
  const pose=globalThis.mountPose, poses=new Map();
  assert.equal(typeof pose,'function');
  globalThis.mountPose=(...args)=>{
    const kind=pose(...args);
    if(kind) poses.set(kind,args[5].slice());
    return kind;
  };
  Object.assign(globalThis,{MessageEvent:Message,connectWorld:()=>socket});
  game.leave_world();
  game.set_studio(false,new Uint8Array(),new Uint8Array(),0,0);
  game.enter_world('Mira',new Uint8Array(12),api.starter_equipment(0));
  socket.onmessage(new Message(rows[0]));
  let frames=0;
  // Mount meshes of one frame. GL paints every part in color and in shadow.
  function draw() {
    poses.clear();
    gl.draws=[];
    game.frame(time+=16);
    frames++;
    const gpu=native?.();
    if(!gpu) return tally(gl.draws.filter(([file])=>file===18).map(([,part])=>Math.floor(part/PARTS)),2*PARTS);
    const [,,models,surfaces,bones,commands]=gpu, n=models.length/16, seen=[];
    for(let i=0;i<commands.length;i+=6) {
      if(commands[i]>>>16!==34) continue;
      const part=commands[i]&255;
      const mesh=commands[i]>>>8&255, at=commands[i+3], out=poses.get(mesh+1), base=surfaces[40*at+12]*16;
      assert.deepEqual(bones.subarray(base,base+SEAT),out.subarray(0,SEAT),'palette '+mesh);
      // The rider follows its animal, with the hips on the animated socket.
      const row=(k,j)=>[0,1,2,3].map(c=>models[4*(c*n+j)+k]), seat=[...out.subarray(SEAT+12,SEAT+16)];
      if(part===PARTS-1) for(const k of [0,1,2]) {
        const saddle=row(k,at).reduce((sum,v,c)=>sum+v*seat[c],0);
        assert.ok(Math.abs(row(k,at+1)[3]-saddle)<1e-3,'hips on saddle '+mesh);
      }
      seen.push(mesh);
    }
    return tally(seen,PARTS);
  }
  function tally(list,times) {
    const kinds=[...new Set(list)].sort();
    for(const kind of kinds) assert.equal(list.filter(mesh=>mesh===kind).length,times,'parts of mount '+kind);
    return kinds;
  }
  assert.deepEqual(draw(),[],'on foot before the pack arrives');
  const bytes=installMounts(new Uint8Array(readFileSync(new URL('assets/mounts_pack.glb',output))));
  const {images,meshes}=JSON.parse(new TextDecoder().decode(bytes.subarray(20,20+new DataView(bytes.buffer).getUint32(12,true))));
  assert.ok(meshes.every(mesh=>mesh.primitives.length===PARTS));
  gl.upload=18;
  gl.next=0;
  game.stream_textured(18,bytes,images.map(()=>new ImageBitmap()));
  gl.upload=0;
  assert.deepEqual(draw(),[],'an empty saddle stays empty');
  sessionState.character={char_id:3};
  for(const kind of [1,2,3]) {
    previewMount(kind);
    assert.deepEqual(draw(),[kind-1],'preview '+kind);
    assert.equal(game.mounted(),0,'a preview is not a ride');
  }
  previewMount(0);
  assert.deepEqual(draw(),[]);
  socket.onmessage(new Message(rows[3]));
  assert.equal(game.mounted(),3);
  assert.deepEqual(draw(),[1,2],'the hero and a peer ride different mounts');
  socket.onmessage(new Message(rows[0]));
  assert.equal(game.mounted(),0);
  assert.deepEqual(draw(),[]);
  sessionState.character=null;
  game.leave_world();
  Object.assign(globalThis,{connectWorld:connect,mountPose:pose,MessageEvent:message});
  Object.assign(gl,{lookups,pinReads});
  Object.assign(gl.calls,calls); // The caller measures its own frames.
  return frames;
}
