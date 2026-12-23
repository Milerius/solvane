import assert from 'node:assert/strict';
import { test } from 'node:test';
import { gpuHost } from './test/gpu_device.mjs';
import { stage, frame } from './test/gpu_frame.mjs';
import { prepareWebGPU } from './static/js/gpu/webgpu_bridge.js?v=32';
import { spellBatch } from './static/js/gpu/spells.js?v=32';

const rows=(...tags)=>Float32Array.from(tags.flatMap((tag,i)=>[i%8,0,i>>3,.25,1,0,0,tag]));
const cast=14|16, solar=16|4<<9, guard=3, heavy=2|128, area=9|32, calm=4096;

test('one spell draw and one fixed upload survive quality switches and retire with the device',async t=>{
  const {boot,device,calls,badge}=gpuHost();
  const buffers=[],allocate=device.createBuffer;
  device.createBuffer=desc=>{
    const buffer=allocate(desc);
    if(desc.label==='Spell contacts') buffers.push(buffer);
    return buffer;
  };
  const workerFactory=()=>({postMessage() {},terminate() {}});
  const bridge=await prepareWebGPU({...boot,search:'?quality=low',workerFactory});
  assert.ok(bridge,badge.title);
  t.after(()=>bridge.shutdown());
  stage(bridge);
  const scene=frame(0);
  const draw=(batch,vertices)=>{
    const start=calls.draws.length,write=calls.writes.length;
    assert.ok(bridge.submit(...scene,batch),badge.textContent);
    const draws=calls.draws.slice(start).filter(([key])=>key==='spell');
    const writes=calls.writes.slice(write).filter(([key])=>key==='Spell contacts');
    assert.deepEqual(draws,vertices?[['spell',vertices,batch.length/8]]:[]);
    assert.deepEqual(writes,vertices?[['Spell contacts',0,batch.byteLength]]:[]);
  };
  draw(rows(),0);
  assert.equal(buffers.length,0);
  const all=rows(...Array.from({length:64},(_,i)=>i%14 | ((i%5)<<4)));
  for(const mode of ['low','cinema4k','balanced','low']) {
    assert.ok(await bridge.setQuality(mode),bridge.graphics().reason);
    draw(all,768);
    assert.equal(bridge.graphics().mode,mode,bridge.graphics().reason);
    draw(rows(guard,heavy,solar,area),768);
    draw(rows(heavy,area),432);
    draw(rows(64),390);
    draw(rows(cast),54);
    draw(rows(area,area,area),6);
    draw(rows(guard|calm,heavy|calm,solar|calm),6);
    draw(rows(),0);
    assert.equal(buffers.length,1);
    assert.equal(buffers[0].size,2048);
    assert.ok(!buffers[0].retired);
  }
  const spells=calls.stages.filter(({label})=>label==='spell');
  assert.equal(spells.length,3);
  for(const {vertex,depthStencil,fragment} of spells) {
    const hdr=fragment.entryPoint==='spell_hdr';
    assert.equal(vertex.entryPoint,'spell_vs');
    assert.deepEqual(vertex.buffers,[{arrayStride:32,stepMode:'instance',attributes:[
      {shaderLocation:0,offset:0,format:'float32x4'},{shaderLocation:1,offset:16,format:'float32x4'}
    ]}]);
    assert.deepEqual(depthStencil,{format:'depth32float',depthWriteEnabled:false,depthCompare:hdr?'greater':'less'});
    const target=fragment.targets[0];
    assert.equal(target.format,hdr?'rgba16float':'bgra8unorm');
    assert.deepEqual(target.blend.color,{srcFactor:hdr?'one':'src-alpha',dstFactor:'one-minus-src-alpha'});
  }
  bridge.shutdown();
  assert.ok(buffers[0].retired);
});

test('bad contact data cannot become a GPU upload or leave the previous batch live',()=>{
  const {device,calls}=gpuHost();
  const batch=spellBatch(device);
  const corrupt=rows(0);
  corrupt[0]=NaN;
  const late=rows(cast);
  late[3]=1.01;
  for(const value of [corrupt,late,rows(15),rows(5<<4),rows(calm,1),rows(-1),
    rows(1.5),rows(8192),new Float32Array(7),new Uint32Array(8),new Float32Array(65*8)]) {
    batch.upload(rows(heavy));
    assert.equal(batch.count,1);
    const writes=calls.writes.length;
    assert.throws(()=>batch.upload(value),/Invalid spell/);
    assert.equal(batch.count,0);
    assert.equal(calls.writes.length,writes);
  }
  batch.dispose();
  batch.dispose();
});
