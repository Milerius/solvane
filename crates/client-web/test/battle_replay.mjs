// Feed recorded server frames to the published binary under WebGPU and check the
// tactical layer it paints above. render3d/fx/tests.rs keeps the frames in step
// with the protocol.
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
const rows=String(readFileSync(new URL('battle_frames.txt',import.meta.url))).trim().split('\n');

export function replayBattle(game,api,gl,time,frames) {
  const connect=globalThis.connectWorld, socket={close() {},send() {},readyState:1};
  const sound=globalThis.worldSound, notes=[], tags=new Set();
  globalThis.worldSound=(type,mask)=>{ if(type.startsWith('Spell')) notes.push([type,mask]); };
  globalThis.connectWorld=()=>socket;
  game.set_studio(false,new Uint8Array(),new Uint8Array(),0,0);
  game.enter_world('Mira',new Uint8Array(12),api.starter_equipment(0));
  const seen=new Map();
  let full=false;
  function draw(count=1) {
    seen.clear();
    for(let i=0;i<count;i++) {
      gl.effects=[];
      gl.spells=[];
      game.frame(time+=16);
      if(frames && full) {
        const mask=gl.spells[0]??[];
        assert.deepEqual(mask,[...frames.last[6]],'opaque grid reveals native coverage exactly');
        if(mask.length) assert.deepEqual(gl.spellBlend,[0,0x303]);
      } else if(frames) assert.equal(gl.spells.length,0,'native scene already paints the contacts');
      else assert.ok(gl.spells.length<=1,'batched WebGL contacts');
      const contacts=frames?.last[6]??gl.spells[0]??[];
      for(let j=0;j<contacts.length;j+=8) {
        assert.ok(contacts[j+3]>=0 && contacts[j+3]<=1);
        tags.add(contacts[j+7]);
      }
      for(const [mode,ink] of gl.effects) {
        assert.ok(ink,'effect '+mode+' paints color');
        seen.set(mode,(seen.get(mode)??0)+1);
      }
    }
  }
  const total=(...modes)=>modes.reduce((n,mode)=>n+(seen.get(mode)??0),0);
  const [welcome,placed,cast]=rows.map(row=>new MessageEvent('message',{
    data:Uint8Array.from(Buffer.from(row,'hex')).buffer
  }));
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
    for(let j=0;j<data.length;j+=5) if((data[j+2]&255)===0) struck=data[j+2]>>8&255;
  }
  assert.equal(struck,1,'a damage number names its recipient');
  assert.deepEqual(notes,[['SpellCast',1],['SpellImpact',1 | 1<<15 | 1<<19]]);
  assert.deepEqual([...tags],[14 | 1<<4,1<<4 | 1<<7 | 4<<9],'Solar flight then heavy landing');
  assert.equal(game.board_view(0)%3,1);
  assert.equal(game.board_view(0)%3,2);
  full=true;
  game.reduced_motion(true);
  tags.clear();
  socket.onmessage(cast);
  draw(120);
  assert.deepEqual([...tags],[1<<4 | 1<<7 | 4<<9 | 1<<12],'one calm sigil, no flight');
  assert.equal(frames?.last[6].length??gl.spells.length,0,'expired');
  game.reduced_motion(false);
  assert.equal(game.board_view(0)%3,0);
  gl.spells=null;
  globalThis.worldSound=sound;
  globalThis.connectWorld=connect;
  return 122+extra; // Frames drawn.
}

// Observe the exact borrowed WASM views, then keep only scalar sizes and draw ranges.
export function borrowFrames(bridge,memory) {
  const frames={sizes:[]};
  const submit=bridge.submit;
  bridge.submit=(...views)=>{
    assert.equal(views.length,7);
    assert.equal(views[6].byteLength%32,0);
    for(const [i,view] of views.entries()) {
      assert.ok(view instanceof (i===5?Uint32Array:Float32Array));
      assert.equal(view.buffer,memory.buffer);
    }
    frames.sizes.push(views.map(view=>view.byteLength));
    frames.last=views.map(view=>view.slice());
    frames.outfit=[];
    frames.body=new Set();
    const commands=views[5];
    for(let j=0;j<commands.length;j+=6) {
      const key=commands[j],id=key>>>16;
      if(id===33) frames.outfit.push([key>>8&255,key&255,...commands.slice(j+1,j+3),...commands.slice(j+4,j+6)]);
      if(id>=26 && id<=32) frames.body.add(id-26);
    }
    return submit(...views);
  };
  return frames;
}
