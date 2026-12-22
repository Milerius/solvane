import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { deflateSync } from 'node:zlib';
import { setImmediate as flush } from 'node:timers/promises';
import { gpuHost } from '../../test/gpu_device.mjs';
import { blockFile, gpuBytes, mib, rgba, validateManifest, verifyBytes } from './gpu/pbr_manifest.js?v=32';
import { blockReader, openPack } from './gpu/pbr_transport.js?v=32';
import { checkScalars, downsample, paint, webpLevels } from './gpu/pbr_decode.js?v=32';
import { chooseMip, createStream, materialSampler, uploadStripe } from './gpu/pbr_stream.js?v=32';
import { workerPort } from './gpu/pbr_worker.js?v=32';
import { projectedRepeats } from './gpu/cinema_scene.js?v=32';

const root=new URL('../../../../assets/runtime/textures/pbr_4k/',import.meta.url);
const bytes=readFileSync(new URL('manifest.json',root));
const manifest=JSON.parse(bytes);
const bc='bc7-rgba-unorm';
const digest=object=>createHash('sha256').update(object).digest('hex');
const receipt=data=>({bytes:data.length,sha256:digest(data)});

test('the v1 contract accepts exactly the real 35 maps and their signed length receipts',async()=>{
  assert.equal(validateManifest(manifest,bytes.length),manifest);
  let count=0,length=bytes.length;
  for(const material of manifest.materials) for(const [size,tier] of Object.entries(material.tiers)) {
    for(const row of tier.ktx2??tier.webp) {
      const data=readFileSync(new URL(row.file,root));
      assert.equal(data.length,row.bytes);
      await verifyBytes(data,row.sha256);
      if(+size===1024) await verifyBytes(data.subarray(0,row.prefix512.bytes),row.prefix512.sha256);
      length+=data.length;
      count++;
    }
  }
  assert.equal(count,35);
  assert.equal(length,manifest.packBytes);
  assert.equal(length,28917374);
});

test('manifest rejects schema, traversal, digest, dimension, basis, curve and budget violations',async()=>{
  for(const corrupt of [
    m=>m.schema='solvane.pbr.v2',
    m=>m.materials.pop(),
    m=>m.materials[0].tiers[1024].ktx2[0].file='../old.ktx2',
    m=>m.materials[1].tiers[512].webp[1].file='https://other.invalid/n.webp',
    m=>m.materials[0].tiers[512].webp[2].sha256='X'.repeat(64),
    m=>m.materials[0].tiers[2048].deliveryRecipe[0].file='unknown',
    m=>m.materials[2].tiers[1024].ktx2[0].prefix512.bytes++,
    m=>m.materials[2].tiers[1024].ktx2[1].mipOffsets.reverse(),
    m=>m.materials[0].tiers[4096].webp[0].role='ormh',
    m=>m.materials[3].tiers[2048].pxPerM=NaN,
    m=>m.materials[0].basis[2]=m.materials[0].basis[1],
    m=>m.channels.pigment_xy='sRGB',
    m=>m.sampler.address='clamp',
    m=>m.stream.uploadsPerFrameBytes++,
    m=>m.budget['Cinema 4K'].gpuBlockBytes--,
    m=>m.packBytes++
  ]) {
    const m=structuredClone(manifest);
    corrupt(m);
    assert.throws(()=>validateManifest(m,bytes.length),Error);
  }
  await assert.rejects(verifyBytes(bytes,'0'.repeat(64)),/mismatch/);
  const load=async path=>new Response(path.endsWith('release.json')?
    JSON.stringify({revision:'0'.repeat(64)}):bytes);
  await assert.rejects(openPack(bc,new AbortController().signal,load),/SHA-256/);
});

function blocks(full=false,tamper) {
  const calls=[],index={},files={};
  const source=manifest.materials[0];
  for(const [lane,role] of ['pigment_xy','ormh'].entries()) {
    const name=blockFile(source.id,1024,role,bc);
    const prefix=deflateSync(Buffer.alloc(gpuBytes(512,bc)/2,10+lane));
    const top=deflateSync(Buffer.alloc(1024**2,20+lane));
    files[name]=Buffer.concat([prefix,top]);
    index[name]={...receipt(files[name]),prefix512:receipt(prefix)};
  }
  async function load(name,{headers}) {
    const [start,end]=headers.Range.slice(6).split('-').map(Number);
    const all=files[name];
    const tag='"'+index[name].sha256+'"';
    calls.push(headers);
    const result={ETag:tag,'Content-Range':'bytes '+start+'-'+end+'/'+all.length};
    const data=Buffer.from(full?all:all.subarray(start,end+1));
    tamper?.(result,data);
    return new Response(data,{status:full?200:206,headers:result});
  }
  const stream=blockReader(load,'',index,bc);
  return {calls,read:async size=>Array.fromAsync(stream(source,size,size===512?0:512))};
}

test('BC7 range promotion verifies the prefix, both complete hashes, If-Range and physical tail blocks',async()=>{
  for(const full of [false,true]) {
    const {calls,read}=blocks(full);
    const low=await read(512);
    assert.equal(low.length,20);
    assert.equal(calls.length,2);
    for(const {lane,level,data} of low) {
      assert.equal(data.length,Math.max(4,512>>level)**2);
      assert.equal(data[0],10+lane);
    }
    const high=await read(1024);
    assert.equal(high.length,2);
    assert.deepEqual(high.map(({data})=>data[0]),[20,21]);
    assert.equal(calls.length,full?2:4);
    if(!full) {
      assert.match(calls[2]['If-Range'],/^"[0-9a-f]{64}"$/);
      assert.ok(!calls[2].Range.startsWith('bytes=0-'));
    }
  }
  for(const corrupt of [h=>h.ETag='W/"weak"',h=>h['Content-Range']='bytes 1-3/4',
    h=>h['Content-Encoding']='gzip',(_,d)=>d[0]++]) {
    await assert.rejects(blocks(false,corrupt).read(512),/PBR/);
  }
});

test('WebP fallback is straight RGBA, basis A/B, linear mips, normalized normals and bounded roughness',async()=>{
  const basis=[[0,0,0],[1,0,0],[0,1,0]];
  const pigment=Uint8Array.of(32,128,0,0,224,128,0,0,32,128,0,0,224,128,0,0);
  const albedo=Uint8Array.of(255,0,0,255,0,255,0,255,255,0,0,255,0,255,0,255);
  const ormh=Uint8Array.of(255,0,0,0,255,0,0,255,255,0,0,0,255,0,0,255);
  paint(pigment,albedo,basis);
  assert.deepEqual([...pigment.subarray(0,8)],[32,128,0,255,224,128,255,0]);
  checkScalars(ormh);
  checkScalars(Uint8Array.of(204,133,118,146)); // Straight cedar at a bronze nail edge.
  assert.throws(()=>checkScalars(Uint8Array.of(19,0,0,255)),/straight/);
  const [mix,data]=downsample(pigment,ormh,2,basis);
  assert.ok(Math.abs(mix[0]-128)<=1 && Math.abs(mix[1]-128)<=1);
  assert.deepEqual([...mix.subarray(2)],[188,188]);
  assert.ok(data[1]>75 && data[1]<105);
  assert.equal(data[3],128);
  const mat={basis,tiers:{2:{webp:[albedo,pigment,ormh]}}};
  const decode=async (bytes,n,role,consume)=>consume(bytes,0);
  const levels=await Array.fromAsync(webpLevels(mat,2,0,x=>x,decode));
  assert.deepEqual(levels.map(({level,lane})=>[level,lane]),[[0,0],[0,1],[1,0],[1,1]]);
  assert.deepEqual(levels[1].data,ormh);
});

function loopback({stall=false}={}) {
  const messages=[];
  let terminated=0;
  const port={postMessage:(data,transfer)=>{
    const payload=structuredClone(data,{transfer});
    queueMicrotask(()=>worker.onmessage({data:payload}));
  }};
  const worker={postMessage:data=>{
    messages.push(data);
    queueMicrotask(()=>port.onmessage({data}));
  },terminate:()=>{terminated++;port.onmessage({data:{type:'cancel'}})}};
  workerPort(port,async format=>({
    revision:'test',doc:manifest,format,
    async *levels(material,n,base) {
      if(stall) return;
      for(let size=n,level=0;size>base;size>>=1,level++) for(let lane=0;lane<2;lane++) {
        const length=format===rgba?size*size*4:Math.max(size,4)**2;
        yield {level,lane,data:new Uint8Array(length)};
      }
    }
  }));
  return {worker,messages,get terminated(){return terminated}};
}

test('PBR promotes 512 to 1K, 2K and 4K atomically in bounded stripes then demotes via GPU copies',async()=>{
  const {device,calls}=gpuHost({features:['texture-compression-bc']});
  const link=loopback();
  const stream=createStream(device,true,{workerFactory:()=>link.worker});
  const encoder=device.createCommandEncoder();
  let time=0,maximum=0;
  const exposed=new Set();
  async function tick(density) {
    const first=calls.uploads.length;
    stream.tick(encoder,[density,0,0,0],time+=16,112*mib);
    const stats=stream.stats();
    const actual=calls.uploads.slice(first).reduce((sum,a)=>sum+a[3],0);
    assert.equal(actual,stats.uploaded);
    assert.equal(stats.error,'');
    assert.ok(actual<=2*mib);
    maximum=Math.max(maximum,actual);
    const size=stats.sizes[0];
    const maps=stream.bindings(0,['atlas','normal']);
    if(size) {
      assert.ok(maps.slice(0,2).every(t=>t.texture.size[0]===size && !t.texture.retired));
      assert.equal(maps[2].size,64);
    } else assert.equal(maps[0],'atlas');
    exposed.add(size);
    stream.submitted();
    await flush();
  }
  for(let i=0;i<145 && stream.stats().sizes[0]!==4096;i++) await tick(5000);
  assert.deepEqual([...exposed],[0,512,1024,2048,4096]);
  assert.equal(maximum,2*mib);
  assert.equal(stream.stats().bytes,gpuBytes(4096,bc));
  const pending=link.messages.filter(m=>m.type==='promote');
  assert.deepEqual(pending.map(m=>m.size),[512,1024,2048,4096]);
  await tick(0);
  time+=3000;
  await tick(0);
  await tick(0);
  assert.equal(stream.stats().sizes[0],2048);
  assert.ok(calls.copies.length>=80);
  stream.trim(0);
  assert.equal(stream.stats().bytes,0);
  stream.dispose();
  assert.equal(link.terminated,1);
});

test('budget, hysteresis, WebP jump and adapter anisotropy limit',()=>{
  const slots=[{pair:{size:512},lastSeen:0}];
  for(let i=0;i<11;i++) assert.equal(chooseMip(slots,[1800],rgba,2048,i,80*mib),undefined);
  assert.equal(chooseMip(slots,[1800],rgba,2048,12,80*mib).size,2048);
  assert.equal(chooseMip(slots,[1800],bc,2048,13,16*mib).size,1024);
  assert.equal(chooseMip(slots,[2000],bc,2048,14,1000),undefined);
  const {device}=gpuHost({limits:{maxSamplerAnisotropy:4}});
  assert.equal(materialSampler(device,true).maxAnisotropy,4);
  const data=new Uint8Array(2048*2048*4);
  const plane={level:0,lane:1,data};
  const texture=device.createTexture({usage:GPUTextureUsage.COPY_DST,format:rgba,size:[2048,2048]});
  const pair={size:2048,textures:[null,texture],format:rgba};
  for(let i=0;i<16;i++) assert.equal(uploadStripe(device.queue,pair,plane,mib),mib);
  assert.ok(plane.done);
});

test('timeout, stale replies, allocation pressure and incomplete pairs leave the atlas usable',async()=>{
  const {device}=gpuHost();
  const encoder=device.createCommandEncoder();
  const worker={terminated:false,postMessage(){},terminate(){this.terminated=true}};
  const stream=createStream(device,true,{workerFactory:()=>worker});
  stream.tick(encoder,[100],1,100*mib);
  stream.tick(encoder,[100],15002,100*mib);
  assert.ok(worker.terminated);
  worker.onmessage({data:{type:'ready',request:1}});
  assert.equal(stream.stats().bytes,0);
  assert.match(stream.stats().error,/timeout/);
  stream.dispose();
  for(const pressure of [false,true]) {
    const {device}=gpuHost({validation:pressure?{message:'no room'}:null});
    const {worker}=loopback({stall:true});
    const stream=createStream(device,true,{workerFactory:()=>worker});
    for(let i=0;i<6;i++) {
      stream.tick(device.createCommandEncoder(),[700],1+i,100*mib);
      await flush();
    }
    assert.equal(stream.stats().bytes,0);
    assert.match(stream.stats().error,pressure?/no room/:/incomplete/);
    stream.dispose();
  }
})

test('compressed tails use two upload frames, skip pressure frames and avoid re-promotion churn',async()=>{
  const {device}=gpuHost({features:['texture-compression-bc']});
  const link=loopback();
  const stream=createStream(device,true,{workerFactory:()=>link.worker});
  const encoder=device.createCommandEncoder();
  let time=0,uploads=0;
  async function frame(px,paused=false) {
    stream.tick(encoder,[px],time+=16,96*mib,paused);
    const {uploaded}=stream.stats();
    if(paused) assert.equal(uploaded,0);
    if(uploaded) uploads++;
    stream.submitted();
    await flush();
  }
  for(let i=0;i<18;i++) await frame(400,i===3 || i===4);
  assert.equal(stream.stats().sizes[0],512);
  assert.equal(uploads,2);
  for(let i=0;i<65;i++) await frame(1600);
  assert.equal(stream.stats().sizes[0],2048);
  await frame(1100);
  time+=3100;
  for(let i=0;i<35;i++) await frame(1100);
  assert.equal(stream.stats().sizes[0],1024);
  const levels=()=>link.messages.filter(m=>m.type==='promote').map(m=>m.size);
  assert.deepEqual(levels(),[512,1024,2048]);
  for(let i=0;i<32;i++) await frame(1450);
  assert.equal(stream.stats().sizes[0],2048);
  assert.deepEqual(levels(),[512,1024,2048,2048]);
  stream.dispose();
});

test('a Worker without WebCodecs copies straight bitmap rows and releases readback attachments',async t=>{
  const restore=['ImageDecoder','OffscreenCanvas','createImageBitmap'].map(key=>{
    const saved=Object.getOwnPropertyDescriptor(globalThis,key);
    return ()=>saved?Object.defineProperty(globalThis,key,saved):delete globalThis[key];
  });
  t.after(()=>restore.forEach(f=>f()));
  let lane=0,deleted=0,closed=0,bad=false;
  const gl={
    isContextLost:()=>false,pixelStorei(){},createTexture:()=>({}),createFramebuffer:()=>({}),
    bindTexture(){},texImage2D(){},bindFramebuffer(){},framebufferTexture2D(){},
    FRAMEBUFFER_COMPLETE:1,checkFramebufferStatus:()=>1,getError:()=>0,NO_ERROR:0,
    deleteTexture(){deleted++},deleteFramebuffer(){deleted++},
    readPixels(x,y,w,h,format,type,dst) {
      assert.equal(h,64);
      assert.equal(w,128);
      const sample=lane===1?[42,128,0,0]:[255,0,0,0];
      if(bad) sample[0]=43;
      for(let i=0;i<dst.length;i+=4) dst.set(sample,i);
    }
  };
  globalThis.ImageDecoder=undefined;
  globalThis.OffscreenCanvas=class { getContext(kind) { assert.equal(kind,'webgl2'); return gl; } };
  globalThis.createImageBitmap=async(blob,options)=>{
    assert.equal(blob.type,'image/webp');
    assert.deepEqual(options,{premultiplyAlpha:'none',colorSpaceConversion:'none'});
    lane++;
    return {width:128,height:128,close(){closed++}};
  };
  const cloth=JSON.parse(readFileSync(new URL('world/manifest.json',root))).materials[0];
  const tile={...cloth,tiers:{128:cloth.tiers[512]}};
  const decode=()=>webpLevels(tile,128,64,()=>new Uint8Array(8));
  const planes=await Array.fromAsync(decode());
  assert.equal(planes.length,2);
  assert.deepEqual([...planes[0].data.slice(-4)],[42,128,0,0]);
  assert.deepEqual([...planes[1].data.slice(-4)],[255,0,0,0]);
  bad=true;
  await assert.rejects(Array.fromAsync(decode()),/straight/);
  assert.equal(closed,3);
  assert.equal(deleted,6);
});

test('native UHD can reassign three 2K pairs on a camera change without losing 4K paving',()=>{
  const sizes=[4096,2048,1024,2048,1024,1024,1024,1024,1024,1024,1024,2048];
  const slots=sizes.map(size=>({pair:{size},lastSeen:0}));
  const budget=106939104,preview=349504;
  let now=0;
  function settle(density) {
    for(let i=0;i<80;i++) {
      const used=slots.reduce((sum,s)=>sum+gpuBytes(s.pair.size,bc),preview);
      const step=chooseMip(slots,density,bc,4096,now+=16,budget-used);
      if(!step) continue;
      assert.ok(i<60,'stationary views must settle without evicting and repromoting');
      assert.ok(used+gpuBytes(step.size,bc)<=budget,'the old pair stays until the copy completes');
      const s=slots[step.index];
      s.reopen=step.evict?s.pair.size*.6:0;
      s.pair.size=step.size;
      s.cold=null;
      s.hot=0;
    }
    assert.equal(slots[0].pair.size,4096);
    assert.ok(slots.every(s=>s.pair.size>=1024));
    return slots.flatMap((s,i)=>s.pair.size===2048?[i]:[]);
  }
  // The island bounds surround this camera, yielding very large terrain estimates.
  assert.deepEqual(settle([24849,33132,671,16566,4835,4072,3563,1124,805,939,5411,26920]),[4,5,6]);
  assert.deepEqual(settle([9342,12456,3156,6228,0,0,0,5049,3787,4418,834,3208]),[7,8,9]);
  assert.deepEqual(settle([11052,14735,0,7368,0,0,0,0,0,0,7598,11972]),[1,10,11]);
  slots[4].hot=18;
  assert.equal(chooseMip(slots,[35000,25000,1800,0,2000],rgba,4096,now,4*mib),undefined,
    'an unaffordable RGBA replacement leaves existing allocations intact');
});

test('a close actor outside the perspective view does not compete with a visible facade',()=>{
  const f=new Float32Array(116),words=new Float32Array(160);
  f[0]=f[5]=f[11]=1;
  words[109]=words[113]=words[138]=1080;
  const mesh={kind:'hero',min:[-.25,0,-.25],max:[.25,2,.25]};
  const hero={start:0,mesh,mode:0};
  const house={start:1,mesh:{...mesh,kind:'world',name:'Travelers_Inn'},mode:0};
  const models=new Float32Array(32);
  for(let i=0;i<3;i++) models[8*i+i]=models[8*i+i+4]=1;
  models[26]=-2;
  models[30]=2;
  const read=()=>projectedRepeats([hero,house],models,2,f,{words});
  assert.equal(read()[4],0);
  assert.ok(read()[7]>1024);
  models[26]=1;
  models[24]=4;
  assert.equal(read()[4],0);
  models[24]=1.25;
  assert.ok(read()[4]>1024,'retain a partially visible animated actor');
});
