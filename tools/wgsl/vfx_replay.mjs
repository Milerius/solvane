// Compare the same frame of three fresh battles. Submitting one frame
// three times would advance Cinema's history and shadow cascade schedule.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFile } from 'node:fs/promises';
import { binary, bootstrap, gl, upload } from '../../crates/client-web/test/wasm_host.mjs';

const fixture=new URL('../../crates/client-web/test/battle_frames.txt',import.meta.url);
const rows=String(await readFile(fixture)).trim().split('\n');
const empty=new Float32Array();
const solar=1<<4, flightTag=14|solar, impactTag=solar | 1<<7 | 4<<9;
const notes=[['SpellCast',1],['SpellImpact',1 | 1<<15 | 1<<19]];

function digest(arrays) {
  const hash=createHash('sha256');
  for(const a of arrays) hash.update(a);
  return hash.digest('hex');
}

// Compare all seven slices before suppressing the control's draw. No view
// into growable WASM memory survives the submit call.
function observe(renderer,control) {
  const packet={serial:0};
  const bridge={...renderer,
    submit(...views) {
      assert.equal(views.length,7);
      assert.equal(views[0].byteLength,480);
      packet.serial++;
      packet.contacts=views[6].slice();
      packet.inputs=packet.contacts.length?digest(views):null;
      if(control) views[6]=empty;
      return renderer.submit(...views);
    },
    shutdown() { packet.closed=true; }
  };
  return {bridge,packet};
}

async function checkCast(calm,frame,sample) {
  const expected=calm ? impactTag | 1<<12 : impactTag;
  let flight=false,impact=false;
  for(let j=0;j<90;j++) {
    const row=await frame();
    if(!row.length) {
      if(impact) {
        assert.equal(flight,!calm,'unexpected flight state');
        return;
      }
      continue;
    }
    assert.equal(row.length,8,'one contact');
    if(row[7]===flightTag) {
      assert.ok(!calm && !impact,'unexpected projectile');
      if(row[3]>.3 && !flight) {
        await sample('flight',row);
        flight=true;
      }
    } else {
      assert.equal(row[7],expected,'heavy Solar contact');
      if(row[3]>(calm ? .21 : .1) && !impact) {
        await sample(calm?'calm':'impact',row);
        impact=true;
      }
    }
  }
  assert.fail('Solar cast never landed or failed to expire');
}

async function replay(scene,tools,preset,trial,reference) {
  const {renderer,env,device,textures,errors}=scene;
  const {PNG,download,difference,sameScene}=tools;
  const cinema=preset==='cinema4k',size=cinema?[3840,2160]:[1920,1080];
  const {bridge,packet}=observe(renderer,trial==='control');
  const decode=bytes=>PNG.sync.read(bytes);
  const {game,api}=await bootstrap(binary,'vfx-'+preset+'-'+trial,async()=>{
    document.hidden=true; // Hold the dynamic scaler at one during readback.
    const canvas=document.getElementById('world-canvas');
    [gl.drawingBufferWidth,gl.drawingBufferHeight]=size;
    [canvas.clientWidth,canvas.clientHeight]=size;
    // Cinema uses CSS dimensions independently of the GL overlay cap.
    Object.assign(env.base,{clientWidth:canvas.clientWidth,clientHeight:canvas.clientHeight});
    assert.ok(await renderer.setQuality(preset),renderer.graphics().reason);
    return bridge;
  },decode);
  let time=0;
  async function frame() {
    const before=packet.serial;
    game.frame(time+=16);
    await device.queue.onSubmittedWorkDone();
    assert.ok(!packet.closed && packet.serial===before+1,'renderer fell back');
    const stats=renderer.graphics();
    assert.equal(stats.mode,preset,stats.reason);
    assert.deepEqual(stats.size,size);
    assert.equal(stats.scale,1);
    assert.deepEqual(errors,[]);
    return packet.contacts;
  }
  async function sample(name,row) {
    const color=new Uint8Array(await download(device,textures.get('final')));
    const depth=await download(device,textures.get(cinema?'Reverse eye depth':'Scene depth'));
    const key=[packet.serial,packet.inputs,digest([new Uint8Array(depth)])];
    if(trial==='control') {
      reference.set(name,{key,color});
      return;
    }
    const base=reference.get(name);
    assert.deepEqual(key,base.key,name+' frame, packet or depth mismatch');
    if(trial==='repeat') return sameScene(name+' repeat',base.lit,color);
    base.lit=color;
    const delta=difference(base.color,color,4);
    console.log(preset,packet.serial,name,'tag',row[7],delta,'unchanged depth');
    assert.ok(delta.affected>size[1]**2*.0001 && delta.peak>=36,name+' missing from battle');
  }
  const clock=Object.getOwnPropertyDescriptor(performance,'now');
  try {
    upload(game,7,'monsters_pack.glb',decode);
    upload(game,8,'world_npcs_and_altars.glb',decode);
    const socket={close(){},send(){},readyState:1}, heard=[];
    globalThis.worldSound=(type,mask)=>{ if(type.startsWith('Spell')) heard.push([type,mask]); };
    globalThis.connectWorld=()=>socket;
    game.set_studio(false,new Uint8Array(),new Uint8Array(),0,0);
    game.enter_world('Mira',new Uint8Array(12),api.starter_equipment(0));
    const [welcome,placed,cast]=rows.map(hex=>new MessageEvent('message',{
      data:Uint8Array.from(Buffer.from(hex,'hex')).buffer
    }));
    Object.defineProperty(performance,'now',{configurable:true,value:()=>2000+time});
    socket.onmessage(welcome);
    await frame();
    socket.onmessage(placed);
    await frame();
    for(const calm of [false,true]) {
      game.reduced_motion(calm);
      socket.onmessage(cast);
      await checkCast(calm,frame,sample);
      assert.deepEqual(heard,calm?[...notes,...notes]:notes);
    }
    game.leave_world();
    console.log(preset,trial,packet.serial,'published WASM packets, both casts and chords passed');
  } finally {
    if(clock) Object.defineProperty(performance,'now',clock);
    else delete performance.now;
    game.free();
  }
}

export async function verifyBattle(run,tools) {
  for(const preset of ['low','cinema4k']) {
    const reference=new Map();
    for(const trial of ['control','lit','repeat']) {
      await run(scene=>replay(scene,tools,preset,trial,reference));
    }
  }
}
