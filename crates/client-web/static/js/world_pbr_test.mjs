import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { setImmediate as flush } from 'node:timers/promises';
import { createHash } from 'node:crypto';
import { gpuHost } from '../../test/gpu_device.mjs';
import { frame, stage } from '../../test/gpu_frame.mjs';
import { prepareWebGPU, reserveDetail } from './gpu/webgpu_bridge.js?v=32';
import { detailIds, ids, mib, rgba, validateDetail, verifyBytes } from './gpu/pbr_manifest.js?v=32';
import { checkDetail } from './gpu/pbr_decode.js?v=32';
import { openPack } from './gpu/pbr_transport.js?v=32';
import { chooseMip, createStream, primeStream } from './gpu/pbr_stream.js?v=32';
import { workerPort } from './gpu/pbr_worker.js?v=32';
import { family, palette } from './gpu/world_materials.js?v=32';
import { startFast } from './gpu/webgl_detail.js?v=32';

const root=new URL('../../../../assets/runtime/',import.meta.url);
const folder=new URL('textures/pbr_4k/',root);
const terrain=readFileSync(new URL('manifest.json',folder));
const bytes=readFileSync(new URL('world/manifest.json',folder));
const detail=JSON.parse(bytes);
const digest=b=>createHash('sha256').update(b).digest('hex');
const revision=digest(terrain),worldRevision=digest(bytes);
const materials=JSON.parse(terrain).materials.concat(detail.materials);
const bc='bc7-rgba-unorm';

test('only the mount rig uses the 256px saddle mask in the GL skinning pass',()=>{
  const width=name=>{
    const b=readFileSync(new URL(name,root)),end=20+b.readUInt32LE(12);
    const doc=JSON.parse(b.subarray(20,end));
    const mask=doc.bufferViews[doc.images[2].bufferView];
    return b.readUInt32BE(end+8+(mask.byteOffset??0)+16);
  };
  assert.equal(width('mounts_pack.glb'),256);
  for(const name of readdirSync(root).filter(n=>/^hero_.*\.glb$/.test(n) && n!=='hero_nextgen.glb'))
    assert.notEqual(width(name),256,name);
});

test('Fast WebGL2 uses the same pigment basis as the eight detail pairs and cedar',()=>{
  const glsl=readFileSync(new URL('../../src/render3d/detail.glsl',import.meta.url),'utf8');
  const matrices=Array.from(glsl.matchAll(/mat3\(([-.,0-9]+)\)/g),m=>m[1].split(',').map(Number));
  const slots=[...detail.materials,materials[ids.indexOf('honey_cedar_planks')]];
  assert.equal(matrices.length,slots.length);
  for(const [index,m] of slots.entries()) {
    const basis=m.basis.flat();
    assert.equal(matrices[index].length,9);
    assert.ok(basis.every((n,i)=>Math.abs(n-matrices[index][i])<.000051),m.id);
  }
});

test('world detail has 48 straight, lossless, SHA-256 verified maps and zero boot bytes',async()=>{
  assert.equal(validateDetail(detail,bytes.length),detail);
  const files=new Set(['manifest.json','detail_64.bin']);
  const preview=readFileSync(new URL('world/detail_64.bin',folder));
  assert.equal(preview.length,349504);
  await verifyBytes(preview,detail.preview.sha256);
  for(const m of detail.materials) {
    for(const n of [512,1024,2048]) for(const r of m.tiers[n].webp) {
      files.add(r.file);
      const data=readFileSync(new URL('world/'+r.file,folder));
      assert.equal(data.length,r.bytes);
      await verifyBytes(data,r.sha256);
      assert.equal(data.toString('ascii',8,16),'WEBPVP8L');
      const dims=data.readUInt32LE(21);
      assert.deepEqual([1+(dims&16383),1+((dims>>>14)&16383)],[n,n]);
    }
  }
  assert.equal(files.size,50);
  assert.deepEqual(new Set(readdirSync(new URL('world/',folder))),files);
  assert.ok(detail.starterBytes<=4*mib && detail.packBytes<=48*mib);
  assert.equal(detail.bootBytes+detail.wasmBytes,0);
  checkDetail(Uint8Array.of(42,128,0,255),0);
  assert.throws(()=>checkDetail(Uint8Array.of(43,128,0,255),0),/straight/);
});

test('rejects crossed roles, missing Fast levels, unsafe paths, poor seams and bad detail budgets',()=>{
  for(const alter of [
    p=>p.materials.reverse(),p=>p.materials[1].auxiliary='metal',
    p=>delete p.materials[3].tiers[1024], p=>p.materials[0].tiers[512].webp.reverse(),
    p=>p.materials[5].tiers[512].webp[1].file='../ormh.webp',
    p=>p.materials[6].tiers[2048].webp[0].sha256='x',
    p=>p.materials[7].tiers[2048].webp[1].seam.v[0]=255,
    p=>p.preview.file='../detail.bin',p=>p.preview.bytes--,p=>p.quantizationDenominators[1][0]=255,
    p=>p.starterBytes--,p=>p.packBytes++,p=>p.bootBytes++
  ]) {
    const p=structuredClone(detail);
    alter(p);
    assert.throws(()=>validateDetail(p,bytes.length),/PBR/);
  }
});

test('missing or stale optional detail never takes down terrain, stale blocks select WebP',async()=>{
  for(const fault of ['absent','sha','shape','blocks']) {
    const stale=Buffer.from(JSON.stringify({...detail,bootBytes:1}));
    const world={revision:fault==='shape'?digest(stale):worldRevision,blocks:digest(terrain)};
    const load=async path=>{
      if(path.endsWith('release.json')) return Response.json({revision,world:fault==='absent'?null:world});
      if(path.includes('/'+revision+'/')) return new Response(terrain);
      if(path.endsWith('/blocks/index.json')) return new Response('bad');
      return new Response(fault==='shape'?stale:fault==='sha'?bytes.subarray(5):bytes);
    };
    const pack=await openPack(bc,new AbortController().signal,load);
    assert.equal(pack.revision,revision);
    assert.equal(pack.format,rgba);
    assert.deepEqual(pack.doc.materials.map(m=>m.id),fault==='blocks'?ids.concat(detailIds):ids);
    if(fault==='blocks') assert.equal(pack.formats[11],rgba);
  }
});

function channel(reject=()=>false,preview) {
  const events=[];
  const port={postMessage:(data,transfer)=>{
    const payload=structuredClone(data,{transfer});
    queueMicrotask(()=>worker.onmessage({data:payload}));
  }};
  const worker={
    postMessage(data) {
      if(data.type==='promote') events.push([data.index,data.size,data.format]);
      queueMicrotask(()=>port.onmessage({data}));
    },
    terminate(){this.terminated=true;port.onmessage({data:{type:'cancel'}})}
  };
  workerPort(port,async format=>({
    revision,worldRevision,format,doc:{materials},formats:materials.map(()=>format),preview,
    async *levels(m,n,base,signal,encoding) {
      if(reject(m,n,encoding)) throw Error('bad object');
      for(let size=n,level=0;size>base;size>>=1,level++) for(let lane=0;lane<2;lane++) {
        const length=encoding===rgba?size*size*4:Math.max(size,4)**2;
        yield {level,lane,data:new Uint8Array(length)};
      }
    }
  }));
  return {worker,events};
}

test('one warm request enables all eight previews even when promotion is paused',async t=>{
  const {device,calls}=gpuHost();
  const controller=new AbortController();
  const link=channel(undefined,()=>new Uint8Array(readFileSync(new URL('world/detail_64.bin',folder))));
  const warm=primeStream(device,{workerFactory:()=>link.worker},controller.signal);
  await flush();
  assert.equal(warm.reply.preview.length,349504);
  assert.equal(calls.uploads.length,0);
  const stream=createStream(device,true,{},warm);
  t.after(()=>stream.dispose());
  const density=Array.from(materials,()=>2000);
  stream.tick(device.createCommandEncoder(),density,0,96*mib,true);
  await flush();
  assert.equal(stream.stats().uploaded,349504);
  assert.equal(stream.stats().bytes,349504);
  assert.equal(calls.uploads.length,7);
  assert.deepEqual(link.events,[]);
  for(let i=0;i<8;i++) {
    const [xy,ormh]=stream.bindings(4+i,[]);
    assert.equal(xy.texture,ormh.texture);
    assert.deepEqual(xy.texture.size,[64,64,16]);
    assert.equal(xy.baseArrayLayer,i*2);
    assert.equal(ormh.baseArrayLayer,i*2+1);
  }
  assert.deepEqual(stream.bindings(2,['a','b']).slice(0,2),['a','b']);
  controller.abort();
  assert.ok(!link.worker.terminated);
  stream.tick(device.createCommandEncoder(),density,32,0);
  assert.equal(stream.stats().bytes,0);
  assert.ok(calls.textures.find(x=>x.label==='World preview').retired);
});

test('cancelled prewarm, failed preview and insufficient array layers leave streaming independent',async t=>{
  const {device}=gpuHost();
  const link=channel(),ctrl=new AbortController();
  primeStream(device,{workerFactory:()=>link.worker},ctrl.signal);
  ctrl.abort();
  assert.ok(link.worker.terminated);
  for(const fault of ['download','array','allocation']) {
    const {device}=gpuHost({limits:{maxTextureArrayLayers:fault==='array'?12:16}});
    const allocate=device.createTexture;
    device.createTexture=d=>{
      if(fault==='allocation' && d.label==='World preview') throw Error('OOM');
      return allocate(d);
    };
    const {worker}=channel(undefined,()=>{
      if(fault==='download') throw Error('bad hash');
      return new Uint8Array(349504);
    });
    const stream=createStream(device,false,{workerFactory:()=>worker});
    t.after(()=>stream.dispose());
    for(let i=0;i<24;i++) {
      stream.tick(device.createCommandEncoder(),[0,0,0,0,300],i*16,90*mib);
      stream.submitted();
      await flush();
    }
    assert.equal(stream.stats().sizes[4],512,fault);
    assert.equal(stream.stats().error,'');
    assert.equal(stream.bindings(5,['fallback'])[0],'fallback');
  }
});

test('each new pair promotes atomically through Fast to Balanced, then yields to the budget',async t=>{
  const {device}=gpuHost({features:['texture-compression-bc']});
  const link=channel();
  const stream=createStream(device,false,{workerFactory:()=>link.worker});
  t.after(()=>stream.dispose());
  const encoder=device.createCommandEncoder();
  const px=[0,0,0,0,...detailIds.map(()=>1800)];
  for(let i=0;i<420;i++) {
    stream.tick(encoder,px,16*i,110*mib);
    const stats=stream.stats();
    assert.ok(stats.peak<=110*mib && stats.uploaded<=mib);
    assert.equal(stats.error,'');
    for(let k=4;k<12;k++) {
      const maps=stream.bindings(k,['color','normal']);
      if(!stats.sizes[k]) assert.deepEqual(maps.slice(0,2),['color','normal']);
      else for(const view of maps.slice(0,2)) assert.equal(view.texture.size[0],stats.sizes[k]);
    }
    stream.submitted();
    await flush();
    if(stats.sizes.filter(n=>n===2048).length===8) break;
  }
  assert.deepEqual(stream.stats().sizes,px.map(n=>n?2048:0));
  for(let i=4;i<12;i++)
    assert.deepEqual(link.events.filter(e=>e[0]===i).map(e=>e[1]),[512,1024,2048]);
  stream.tick(encoder,px,8000,0);
  assert.equal(stream.stats().bytes,0);
});

test('corrupt native starter retries on RGBA and a failed promotion keeps Fast intact',async t=>{
  const {device}=gpuHost({features:['texture-compression-bc']});
  const link=channel((m,n,format)=>format===bc || n===2048);
  const stream=createStream(device,true,{workerFactory:()=>link.worker});
  t.after(()=>stream.dispose());
  for(let i=0;i<140;i++) {
    stream.tick(device.createCommandEncoder(),[0,0,0,0,2300],16*i,100*mib);
    stream.submitted();
    await flush();
  }
  assert.deepEqual(link.events,[[4,512,bc],[4,512,rgba],[4,1024,rgba],[4,2048,rgba]]);
  assert.equal(stream.stats().sizes[4],1024);
  assert.equal(stream.bindings(4,[])[1].texture.format,rgba);
  assert.equal(stream.stats().formats[0],bc);
});

test('Fast precedes large RGBA jumps and visible 4K paving still fits beside twelve slots',()=>{
  const slots=materials.map(()=>({pair:{size:512},hot:15}));
  const density=slots.map(()=>1500);
  density[0]=2700;
  assert.equal(chooseMip(slots,density,rgba,4096,100,60*mib).index,4);
  for(const s of slots) s.pair.size=1024;
  slots[0].pair.size=2048;
  const step=chooseMip(slots,density,bc,4096,110,48*mib);
  assert.equal(step.index,0);
  assert.equal(step.size,4096);
  assert.equal(chooseMip(slots,density,bc,4096,120,18*mib).size,2048);
  assert.equal(chooseMip(slots,density,bc,2048,130,48*mib).size,2048);
});

test('city architecture, both tree paths, wearable slots and 32-bone mounts route by family',()=>{
  const world=(name,mode=0,material=0)=>palette[family({name,kind:'world',material},mode)];
  for(const name of ['Travelers_Inn','Millhouse','Terrace_Windmill','Env_Shrine','Abbey_Masonry',
    'Bell_Tower','Tower_Joinery']) assert.deepEqual(world(name),[7,8,9,2]);
  for(const name of ['Vista_Arch','Drowned_Colonnade','Cloister_Ruins','Solmere_Waystone_Arch'])
    assert.deepEqual(world(name),[7]);
  assert.deepEqual(world('Vista_Arch',0,1),[]);
  assert.deepEqual(world('Harbor_Piles'),[2]);
  assert.deepEqual(world('Herbalist_Still'),[2]);
  assert.deepEqual(world('Smiths_Anvil'),[2]);
  assert.deepEqual(world('Spring_Basin'),[7]);
  assert.deepEqual(world('Whispering_Grove'),[10]);
  assert.deepEqual(world('Env_OakTrunk'),[10]);
  assert.deepEqual(world('Anim_Canopy',10),[11]);
  assert.deepEqual(world('Sea_Arch_Bridge',8),[0,7,3]);
  assert.deepEqual(world('Timber_Footbridge',9),[2,2]);
  assert.deepEqual(world('Sanctuary_Ground',8),[0,1,3]);
  assert.deepEqual(palette[family({kind:'hero'},8)],[10,11]);
  assert.deepEqual(palette[family({kind:'hero'},11)],[10,11]);
  assert.deepEqual(palette[family({kind:'hero'},13)],[]);
  assert.equal(family({kind:'hero',mount:true},0),10);
  assert.equal(family({kind:'cast'},16),11);
});

test('Cinema binds distinct resident pairs on real mesh draws sharing atlas slots',async t=>{
  const h=gpuHost({features:['texture-compression-bc']});
  const link=channel();
  const write=h.device.queue.writeBuffer;
  const values=new Map();
  h.device.queue.writeBuffer=(buffer,offset,data,...rest)=>{
    if(buffer.label==='PBR basis') values.set(buffer,data[15]);
    write(buffer,offset,data,...rest);
  };
  let workers=0;
  const b=await prepareWebGPU({...h.boot,workerFactory:()=>{workers++;return link.worker}});
  t.after(()=>b.shutdown());
  stage(b);
  b.stage(5,readFileSync(new URL('world_dawnbreak_v2.glb',root)));
  b.stage(34,readFileSync(new URL('mounts_pack.glb',root)),Array.from({length:3},()=>({width:512,height:512})));
  const v=frame(5);
  v[3][6]=8;
  v[3][6+40*2]=16;
  v[3][6+40*5]=1;
  v[5]=Uint32Array.of(...v[5],(7<<16)+1,0,3,5,1,3,(5<<16)+(40<<8),0,3,6,1,3,
    (5<<16)+(19<<8),0,3,7,1,3,34<<16,0,3,8,1,3);
  assert.ok(await b.setQuality('cinema4k'));
  const ready=new Map();
  for(let i=0;i<180;i++) {
    h.calls.bindings.length=0;
    assert.ok(b.submit(...v));
    const {mode,reason,stream}=b.graphics();
    assert.equal(mode,'cinema4k',reason);
    for(const {entries} of h.calls.bindings) {
      const maps=Object.fromEntries(entries.map(e=>[e.binding,e.resource]));
      if(!maps[35]) continue;
      const key=Number(maps[35].buffer.label.split(' ').pop());
      const set=[11,14,17,34].filter(slot=>maps[slot]).map(slot=>values.get(maps[slot].buffer)-1);
      const active=palette[key];
      if(!active?.length || active.some((id,i)=>set[i]!==id)) continue;
      for(let j=0;j<active.length;j++) {
        const first=[1,12,15,18][j];
        assert.equal(maps[first].texture.label,'pigment_xy');
        assert.equal(maps[first+1].texture.label,'ormh');
        assert.equal(maps[first].texture.format,bc);
      }
      ready.set(key,set);
    }
    await flush();
    if(stream.sizes.every(Boolean)) break;
  }
  for(const k of [1,4,5,7,8,9,10,11]) assert.ok(ready.has(k),'missing family '+k);
  for(const name of ['balanced','cinema4k']) {
    assert.ok(await b.setQuality(name));
    assert.ok(b.submit(...v));
    const {mode,stream}=b.graphics();
    assert.equal(mode,name);
    assert.equal(workers,1);
    assert.ok(!link.worker.terminated);
    assert.ok(stream.sizes.every(Boolean),'a tier switch must retain resident materials');
  }
  assert.ok(await b.setQuality('low'));
  assert.ok(b.submit(...v));
  assert.ok(link.worker.terminated);
});

function glHost() {
  const calls={levels:[],writes:[],active:77};
  return {calls,ACTIVE_TEXTURE:1,TEXTURE0:100,TEXTURE_2D_ARRAY:7,
    createTexture:()=>({}),deleteTexture(){calls.deleted=true},
    getParameter:()=>calls.active,activeTexture(i){calls.active=i},
    bindTexture(target,tex){assert.equal(target,7);assert.equal(calls.active,111);calls.bound=tex},
    texStorage3D(target,levels,format,width,height,layers){
      calls.storage=[width,height,layers];calls.count=levels;
    },
    getTexParameter:()=>calls.count,texParameteri(){},isContextLost:()=>false,
    texParameterf(target,key,value){calls.levels.push(value)},
    texSubImage3D(target,level,x,y,z,width,height,depth,format,type,data) {
      assert.equal(data.byteLength,width*height*depth*4);
      calls.writes.push([level,z,data.byteLength]);
    }
  };
}

test('WebGL2 streams Fast 1K in bounded stripes and preserves the 512 tail on failure',async()=>{
  for(const fault of [false,true]) {
    const link=channel((m,n)=>fault && n===1024 && m.id==='furrowed_bark',()=>new Uint8Array(349504));
    const gl=glHost(),frames=[];
    reserveDetail({getContext:()=>gl});
    const neutral=gl.calls.bound;
    assert.deepEqual(gl.calls.storage,[1,1,1]);
    const fast=startFast(gl,{size:1024,workerFactory:()=>link.worker,schedule:f=>frames.push(f)});
    try {
      for(let i=0;i<410 && !link.worker.terminated;i++) {
        await flush();
        if(!i) {
          assert.equal(fast.stats.size,64);
          assert.equal(gl.calls.writes.length,6);
        }
        frames.shift()?.();
        assert.equal(gl.calls.active,77);
        assert.ok(fast.stats.uploaded<=mib/2);
      }
      assert.equal(fast.stats.loaded,9,fast.stats.error);
      assert.equal(fast.stats.size,fault?512:1024);
      assert.deepEqual(gl.calls.storage,[1024,1024,18]);
      assert.deepEqual(gl.calls.levels,fault?[1]:[1,0]);
      const tail=gl.calls.writes.filter(([i])=>i===10).map(([,z])=>z);
      assert.deepEqual(tail,Array.from({length:18},(_,i)=>i));
      assert.deepEqual(link.events.filter(e=>e[0]===2).map(e=>e[1]),[512,1024]);
      assert.ok(link.worker.terminated);
    } finally { fast.dispose(); }
    assert.ok(gl.calls.deleted);
    assert.equal(gl.calls.bound,neutral);
  }
});

test('a WebGL2 allocation retry uses 512 and a later worker fault keeps published maps alive',async t=>{
  const {worker}=channel(),gl=glHost(),frames=[];
  gl.getTexParameter=()=>gl.calls.count===11?0:gl.calls.count;
  const fast=startFast(gl,{size:1024,workerFactory:()=>worker,schedule:f=>frames.push(f)});
  t.after(()=>fast.dispose());
  for(let i=0;i<32 && !fast.stats.loaded;i++) {
    await flush();
    frames.shift()?.();
  }
  assert.deepEqual(gl.calls.storage,[512,512,18]);
  assert.equal(fast.stats.loaded,1);
  gl.calls.deleted=false;
  worker.onmessageerror();
  assert.ok(worker.terminated);
  assert.equal(fast.stats.size,512);
  assert.equal(gl.calls.deleted,false);
  assert.equal(gl.calls.active,77);
});

test('the 448px GL turntable requests only three couture pairs from the same world release',async t=>{
  const preview=readFileSync(new URL('world/detail_64.bin',folder));
  const link=channel(undefined,()=>Uint8Array.from(preview));
  const gl=glHost(),frames=[],sub=gl.texSubImage3D;
  let offset=0;
  gl.texSubImage3D=(...args)=>{
    const [,,,,,n,,layers,,,data]=args;
    if(layers>1) {
      assert.equal(layers,6);
      assert.ok(preview.subarray(offset,offset+data.length).equals(data));
      offset+=n*n*4*16;
    }
    sub(...args);
  };
  const fast=startFast(gl,{portrait:true,workerFactory:()=>link.worker,schedule:f=>frames.push(f)});
  t.after(()=>fast.dispose());
  for(let i=0;i<100 && !link.worker.terminated;i++) {
    await flush();
    frames.shift()?.();
  }
  assert.equal(offset,preview.length-64);
  assert.deepEqual(gl.calls.storage,[512,512,6]);
  assert.deepEqual(link.events,[4,5,6].map(id=>[id,512,rgba]));
  assert.equal(fast.stats.loaded,3,fast.stats.error);
  assert.ok(link.worker.terminated);
});
