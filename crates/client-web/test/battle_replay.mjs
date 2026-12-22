// Feed recorded server frames to the published binary under WebGPU and check the
// tactical layer it paints above. render3d/fx/tests.rs keeps the frames in step
// with the protocol.
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
const rows=String(readFileSync(new URL('battle_frames.txt',import.meta.url))).trim().split('\n');

class Message extends Event {
  constructor(row) { super('message'); this.data=Uint8Array.from(Buffer.from(row,'hex')).buffer; }
}

export function replayBattle(game,api,gl,time) {
  const connect=globalThis.connectWorld, socket={close() {},send() {},readyState:1};
  Object.assign(globalThis,{MessageEvent:Message,connectWorld:()=>socket});
  game.set_studio(false,new Uint8Array(),new Uint8Array(),0,0);
  game.enter_world('Mira',new Uint8Array(12),api.starter_equipment(0));
  const seen=new Map();
  function draw(count=1) {
    seen.clear();
    for(let i=0;i<count;i++) {
      gl.effects=[];
      game.frame(time+=16);
      for(const [mode,ink] of gl.effects) {
        assert.ok(ink,'effect '+mode+' paints color');
        seen.set(mode,(seen.get(mode)??0)+1);
      }
    }
  }
  const total=(...modes)=>modes.reduce((n,mode)=>n+(seen.get(mode)??0),0);
  const [welcome,placed,cast]=rows.map(row=>new Message(row));
  socket.onmessage(welcome);
  draw();
  assert.ok(!total(14,15),'no board in the field');
  socket.onmessage(placed);
  draw();
  assert.deepEqual([total(14,15),total(45),total(46)],[167,1,1],'floor, pillar and pit');
  assert.deepEqual([total(20,21,22,23),total(24,25,26,27)],[1,2],'team rings');
  assert.ok(total(0),'contact shadow');
  socket.onmessage(cast);
  let struck, extra=0;
  for(let i=0;i<60 && struck===undefined;i++,extra++) {
    draw();
    const data=Array.from(game.combat_floaters());
    for(let j=0;j<data.length;j+=5) if((data[j+2]&255)===0) struck=data[j+2]>>8;
  }
  assert.equal(struck,1,'a damage number names its recipient');
  socket.onmessage(cast);
  draw(120);
  const spells=[...seen.keys()].filter(mode=>mode===29 || mode>=30 && mode<40 || mode>=50 && mode<54);
  assert.ok(spells.includes(29) && spells.length>1,'projectile and impact, saw '+[...seen.keys()]);
  globalThis.connectWorld=connect;
  return 122+extra; // Frames drawn.
}
