// Run after wasm-build and cargo build -p server-zone. The real published
// Worker runs on a dedicated thread against ServeDir's loopback HTTP routes.
import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import { once } from 'node:events';
import { test } from 'node:test';
import { isMainThread, parentPort, Worker, workerData } from 'node:worker_threads';
import { server } from './live_zone.mjs';

const root=new URL('../../../',import.meta.url);
const dist=new URL((process.env.GAME_WASM_OUT_DIR || 'dist')+'/',root);

// Node lacks WebCodecs. Expose a decoded native libwebp plane via the same
// bounded copyTo rectangles. Exercise BGRA swizzling for straight ORMH.
class WebP {
  constructor({data,type,colorSpaceConversion}) {
    assert.equal(type,'image/webp');
    assert.equal(colorSpaceConversion,'none');
    const pam=execFileSync('dwebp',['-quiet','-pam','-o','-','--','-'],{input:data,maxBuffer:68*1024**2});
    const offset=pam.indexOf('ENDHDR\n')+7;
    const header=pam.subarray(0,offset).toString();
    const [w,h,d]=['WIDTH','HEIGHT','DEPTH'].map(key=>+header.split(key+' ')[1].split('\n')[0]);
    assert.ok(w===h && (d===3 || d===4));
    const pixels=pam.subarray(offset);
    assert.equal(pixels.length,w*h*d);
    this.image={
      codedWidth:w,codedHeight:h,format:d===4?'BGRA':'RGBX',close(){},
      copyTo(dst,{rect,layout}) {
        assert.equal(rect.width,w);
        assert.ok(rect.height<=64);
        for(let i=0,j=rect.y*w*d;i<dst.length;i+=4,j+=d) {
          dst[i]=pixels[j+(d===4?2:0)];
          dst[i+1]=pixels[j+1];
          dst[i+2]=pixels[j+(d===4?0:2)];
          dst[i+3]=d===4?pixels[j+3]:255;
        }
        return layout;
      }
    };
  }
  async decode() { return {complete:true,image:this.image}; }
  close() { this.image=null; }
}

async function worker() {
  const request=globalThis.fetch;
  globalThis.fetch=async(path,options)=>{
    const response=await request(workerData.origin+path,options);
    if(options.headers?.Range) {
      assert.equal(response.status,206);
      assert.equal(response.headers.get('Accept-Ranges'),'bytes');
      assert.match(response.headers.get('Cache-Control'),/immutable, no-transform/);
    }
    return response;
  };
  globalThis.ImageDecoder=WebP;
  const {workerPort}=await import(new URL('js/gpu/pbr_worker.js',dist));
  const port={postMessage:(msg,transfer)=>parentPort.postMessage(msg,transfer)};
  workerPort(port);
  parentPort.on('message',data=>port.onmessage({data}));
}

async function checkPack(t,origin,format,revision,world) {
  const {gpuBytes}=await import(new URL('js/gpu/pbr_manifest.js',dist));
  const thread=new Worker(new URL(import.meta.url),{workerData:{origin}});
  t.after(()=>thread.terminate());
  let request=0;
  async function step(type,params={}) {
    const next=once(thread,'message',{signal:t.signal});
    thread.postMessage({type,request,...params});
    const [message]=await next;
    assert.equal(message.request,request);
    assert.notEqual(message.type,'failed',message.message);
    assert.equal(message.revision,revision);
    return message;
  }
  const ready=await step('init',{format,preview:true});
  assert.equal(ready.type,'ready');
  assert.equal(ready.format,format);
  assert.equal(ready.worldRevision,world.revision);
  assert.equal(ready.materials.length,12);
  assert.equal(ready.preview.byteLength,349504);
  let total=0;
  for(const [index,m] of ready.materials.entries()) {
    const encoding=ready.formats[index];
    assert.equal(encoding,index>=4 && !world.blocks?'rgba8unorm':format);
    let base=0;
    for(const size of [512,1024,2048,4096]) {
      if(!m.tiers[size] || (size===1024 && !m.auxiliary && encoding==='rgba8unorm')) continue;
      request++;
      let msg=await step('promote',{revision,index,size,base,format:encoding});
      let delta=0;
      const seen=new Set();
      while(msg.type==='levels') {
        for(const {level,lane,data} of msg.planes) {
          const key=2*level+lane;
          assert.ok(!seen.has(key) && (size>>level)>base);
          seen.add(key);
          const length=encoding==='rgba8unorm'?4*(size>>level)**2:Math.max(4,size>>level)**2;
          assert.ok(data instanceof Uint8Array);
          assert.equal(data.byteLength,length);
          delta+=length;
        }
        msg=await step('next');
      }
      assert.equal(msg.type,'complete');
      assert.equal(delta,gpuBytes(size,encoding)-(base?gpuBytes(base,encoding):0));
      total+=delta;
      base=size;
    }
  }
  const terrain=format==='rgba8unorm'?313174688:78293888;
  assert.equal(total,terrain+8*gpuBytes(2048,ready.formats[4]));
  if(format==='rgba8unorm') {
    // Fast uses cedar too. Its missing WebP tier comes from the 2K pair.
    request++;
    let reply=await step('promote',{revision,index:2,size:1024,base:512,format});
    const lanes=[];
    while(reply.type==='levels') {
      for(const {level,lane,data} of reply.planes) {
        assert.equal(level,0);
        assert.equal(data.byteLength,4*1024**2);
        lanes.push(lane);
      }
      reply=await step('next');
    }
    assert.equal(reply.type,'complete');
    assert.deepEqual(lanes,[0,1]);
  }
}

if(!isMainThread) await worker();
else if(process.env.LIVE_ZONE) test('published Cinema material delivery',async t=>{
  const fetch=await server(t,'dev',dist);
  const response=await fetch('/textures/pbr_4k/release.json');
  assert.equal(response.status,200);
  assert.equal(response.headers.get('cache-control'),'no-cache');
  const {origin}=new URL(response.url);
  const {revision,blocks,world}=await response.json();
  assert.match(world.revision,/^[0-9a-f]{64}$/);
  const formats=blocks?['bc7-rgba-unorm','astc-4x4-unorm']:[];
  if(spawnSync('dwebp',['-version']).status===0) formats.push('rgba8unorm');
  const path='/textures/pbr_4k/'+revision+'/manifest.json';
  const manifest=await fetch(path);
  assert.equal(manifest.headers.get('ETag'),'"'+revision+'"');
  await manifest.arrayBuffer();
  const cached=await fetch(path,{headers:{'If-None-Match':'"'+revision+'"'}});
  assert.equal(cached.status,304);
  for(const format of formats) {
    await t.test(format+' all twelve complete mip chains',{timeout:180000},
      sub=>checkPack(sub,origin,format,revision,world));
  }
});
