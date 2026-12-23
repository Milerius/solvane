import assert from 'node:assert/strict';
import { test } from 'node:test';
import { forgeSpells, spellNotes } from './static/js/audio/elemental.js?v=32';
import { createAudioEngine } from './static/js/audio/index.js?v=32';
import { createFoley } from './static/js/audio/foley.js?v=32';

class Mixer {
  state='suspended';
  currentTime=4.375;
  buffers=[];
  started=[];
  closed=0;
  async resume() { this.state='running'; }
  async close() { this.closed++; this.state='closed'; }
  createBuffer(channels,length,sampleRate) {
    assert.equal(channels,1);
    const data=new Float32Array(length);
    const buffer={data,sampleRate,getChannelData:i=>{assert.equal(i,0);return data}};
    this.buffers.push(buffer);
    return buffer;
  }
  createGain() {
    const gain={cancelScheduledValues() {},linearRampToValueAtTime() {},setValueAtTime() {},setTargetAtTime() {}};
    return {gain,connect() {},disconnect() {this.detached=true}};
  }
  createBufferSource() {
    const mixer=this;
    return {
      playbackRate:{},
      start(time) { this.time=time; mixer.started.push(this); },
      connect(level) { this.level=level; },
      disconnect() { assert.ok(!this.detached);this.detached=true; },
      stop() { assert.ok(!this.stopped);this.stopped=true;this.onended?.(); }
    };
  }
}

function rms(data) {
  return Math.sqrt(data.reduce((sum,v)=>sum+v*v,0)/data.length);
}
function power({data,sampleRate},hz) {
  let x=0,y=0;
  data.forEach((value,i)=>{
    const phase=i*hz*2*Math.PI/sampleRate;
    x+=value*Math.cos(phase);
    y+=value*Math.sin(phase);
  });
  return Math.hypot(x,y)/data.length;
}

test('element voices have finite headroom, prompt attacks, clean tails and distinct spectra',()=>{
  const mixer=new Mixer(),bank=forgeSpells(mixer);
  const signatures=new Set();
  for(const [name,{buffer,gain}] of Object.entries(bank)) {
    const {data,sampleRate}=buffer;
    assert.ok(gain>0 && gain<=.5);
    assert.ok(data.every(v=>Number.isFinite(v) && Math.abs(v)<=.95),name);
    assert.ok(data[0]===0 && data.at(-1)===0,name);
    assert.ok(rms(data.subarray(0,sampleRate*.005))>.008,name+' starts within 5 ms');
    assert.ok(rms(data.subarray(-120))<.025,name+' closes cleanly');
    const spectrum=[60,137,294,494,784,1176,2137,4800].map(hz=>power(buffer,hz).toFixed(6));
    signatures.add(spectrum.join());
  }
  assert.equal(signatures.size,mixer.buffers.length);
  assert.ok(mixer.buffers.reduce((bytes,b)=>bytes+b.data.byteLength,0)<400*1024);
  const {solar,heal,guard,heavy}=bank;
  assert.ok(power(solar.buffer,294)>power(solar.buffer,350)*5);
  for(const frequency of [330,415,494]) assert.ok(power(heal.buffer,frequency)>.02);
  assert.ok(power(guard.buffer,784)>power(guard.buffer,660)*8);
  assert.ok(power(heavy.buffer,55)>power(heavy.buffer,600)*12);
});

test('one layered chord per timestamp keeps concurrent heavy, guard and heal notes',()=>{
  const bank=forgeSpells(new Mixer());
  function notes(cast,mask) {
    const list=[];
    spellNotes(bank,cast,mask,clip=>list.push(Object.keys(bank).find(key=>bank[key]===clip)));
    return list;
  }
  for(const [i,name] of ['solar','tide','gale','root'].entries()) {
    assert.deepEqual(notes(true,i+1),['cast',name]);
    assert.deepEqual(notes(false,(1<<(15+i))|1),[name,'tap']);
  }
  assert.deepEqual(notes(false,(1<<19)|(1<<3)|(1<<4)|(1<<15)|1),['heavy','guard','heal','solar']);
  assert.deepEqual(notes(false,(1<<2)|(1<<7)),['heavy']);
  assert.deepEqual(notes(false,1<<6),['gale']);
  assert.deepEqual(notes(false,1<<5),['blink']);
  assert.deepEqual(notes(false,1<<8),[]);
  assert.deepEqual(notes(false,1<<10),['solar']);
  assert.deepEqual(notes(false,1<<11),['tide']);
  assert.deepEqual(notes(false,1<<12),['root']);
  assert.deepEqual(notes(false,1<<13),['tap']);
});

test('stacked contacts share headroom without reducing a two-layer strike',()=>{
  const bank=forgeSpells(new Mixer());
  for(const mask of [1<<15|1,1<<19|1<<3|1<<4|1<<16,0xfffff]) {
    let total=0,layers=0;
    spellNotes(bank,false,mask,({gain},rate,scale)=>{
      if(mask===(1<<15|1)) assert.equal(scale,1);
      assert.ok(rate>0 && scale>0);
      total+=gain*scale;
      layers++;
    });
    assert.ok(total<=1+Number.EPSILON);
    if(mask===0xfffff) assert.equal(layers,9);
  }
});

test('numeric mixer details keep the original cues, surface variants and named bus events',async()=>{
  const ctx=new Mixer(),library={
    cached:id=>({gain:1,buffer:{id}}),load:()=>null
  };
  await ctx.resume();
  const foley=createFoley(ctx,library,{});
  for(const id of [0,1,2,'ui_parchment',99]) await foley.playCue(id);
  for(const kind of [0,1,2,3,4,5,'Wood',99]) await foley.playStep(kind);
  await foley.spell(true,'');
  await foley.spell(false,undefined);
  const ids=ctx.started.map(s=>s.buffer.id.replace(/_[1-4]$/,''));
  assert.deepEqual(ids,[
    'ui_wood_deny','ui_parchment','ui_bell_confirm','ui_parchment',
    'step_stone','step_grass','step_stone','step_wood','step_water','step_wood','step_wood',
    'spell_cast','spell_impact'
  ]);
  foley.dispose();
  await foley.playCue(1);
  await foley.spell(false,(1<<15)|1);
  assert.equal(ctx.started.length,ids.length);
});

test('the 16 voice cap is shared with recorded cues and stop invalidates in-flight clips',async()=>{
  const ctx=new Mixer(),pending=Promise.withResolvers();
  await ctx.resume();
  const loads=[];
  const library={
    cached:id=>id==='ui_parchment'?{gain:1,buffer:{}}:null,
    load:(_,id)=>{loads.push(id);return pending.promise}
  };
  const foley=createFoley(ctx,library,{});
  const held=foley.playCue('ui_bell_confirm');
  await foley.playCue('ui_parchment');
  const before=loads.length,buffers=ctx.buffers.length;
  for(let i=0;i<100;i++) foley.spell(false,(1<<15)|1);
  assert.equal(ctx.started.length,16);
  assert.equal(loads.length,before);
  assert.equal(ctx.buffers.length,buffers);
  assert.ok(ctx.started.every(source=>source.time===ctx.currentTime));
  const first=ctx.started[1];
  first.onended();
  foley.spell(false,1<<4);
  assert.equal(ctx.started.length,17);
  assert.ok(first.detached && first.level.detached && !first.stopped);
  foley.stop();
  pending.resolve({gain:1,buffer:{}});
  await held;
  assert.equal(ctx.started.length,17);
  assert.ok(ctx.started.every(s=>s.detached && s.level.detached && !s.onended));
  foley.dispose();
});

test('the unlocked bank plays before the network resolves and respects mute, suspension and disposal',async t=>{
  const ctx=new Mixer(),pending=Promise.withResolvers(),listeners=new Map(),requests=[];
  const bus={on(type,fn){listeners.set(type,fn);return ()=>listeners.delete(type)}};
  const impact=()=>listeners.get('SpellImpact')?.((1<<19)|(1<<15)|1);
  const descriptors=Object.getOwnPropertyDescriptors(globalThis);
  t.after(()=>{
    for(const key of ['AudioContext','fetch']) {
      if(descriptors[key]) Object.defineProperty(globalThis,key,descriptors[key]);
      else delete globalThis[key];
    }
  });
  globalThis.AudioContext=class { constructor(){return ctx} };
  globalThis.fetch=url=>{ requests.push(url);return pending.promise };
  const engine=createAudioEngine({bus});
  t.after(()=>engine.dispose());
  impact();
  assert.equal(ctx.started.length,0);
  assert.equal(ctx.buffers.length,0);
  const unlocking=engine.unlock();
  await new Promise(resolve=>setImmediate(resolve));
  impact();
  assert.equal(ctx.started.length,2);
  assert.equal(ctx.started[0].time,ctx.started[1].time);
  listeners.get('SpellCast')(3);
  assert.equal(ctx.started.length,4);
  assert.ok(requests.every(path=>path.includes('.json')));
  pending.resolve({ok:false});
  assert.equal(await unlocking,true);
  engine.setMuted(true);
  impact();
  assert.ok(ctx.started.every(s=>s.detached && s.stopped));
  engine.setMuted(false);
  engine.setVolume(0);
  impact();
  engine.setVolume(.6);
  ctx.state='suspended';
  impact();
  assert.equal(ctx.started.length,4);
  await engine.unlock();
  impact();
  assert.equal(ctx.started.length,6);
  engine.dispose();
  impact();
  assert.equal(ctx.started.length,6);
  assert.equal(listeners.size,0);
  assert.equal(ctx.closed,1);
  assert.ok(ctx.started.every(s=>s.detached && s.level.detached && s.stopped));
});
