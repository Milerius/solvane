import { detailIds, gpuBytes, ids, mib, requirePbr, rgba } from './pbr_manifest.js?v=32';
import { previewArray, primeWorker } from './pbr_preview.js?v=32';
import { checked } from './cinema_errors.js?v=32';

export function blockFormat(device) {
  if(device.features?.has('texture-compression-bc')) return 'bc7-rgba-unorm';
  if(device.features?.has('texture-compression-astc')) return 'astc-4x4-unorm';
  return rgba;
}

export function materialSampler(device,cinema) {
  const maxAnisotropy=Math.max(1,Math.min(cinema?16:8,device.limits.maxSamplerAnisotropy??16));
  return device.createSampler({addressModeU:'repeat',addressModeV:'repeat',minFilter:'linear',
    magFilter:'linear',mipmapFilter:'linear',maxAnisotropy});
}

function allocate(device,format,size) {
  const {TEXTURE_BINDING,COPY_DST,COPY_SRC}=GPUTextureUsage;
  const textures=[];
  try {
    for(const label of ['pigment_xy','ormh']) textures.push(device.createTexture({
      label,size:[size,size],mipLevelCount:1+Math.log2(size),format,usage:TEXTURE_BINDING|COPY_DST|COPY_SRC
    }));
    return {size,format,bytes:gpuBytes(size,format),textures,views:textures.map(t=>t.createView()),
      destroy:()=>textures.forEach(t=>t.destroy())};
  } catch(error) {
    for(const t of textures) t.destroy();
    throw error;
  }
}

export function copyTail(encoder,src,dst) {
  const size=Math.min(src.size,dst.size);
  const a=Math.log2(src.size/size), b=Math.log2(dst.size/size);
  for(let n=size,i=0;n>=1;n>>=1,i++) {
    const extent=Math.max(src.format===rgba?1:4,n);
    for(let j=0;j<2;j++) encoder.copyTextureToTexture(
      {texture:src.textures[j],mipLevel:i+a},{texture:dst.textures[j],mipLevel:i+b},[extent,extent]);
  }
}

// writeTexture takes tightly packed bytes. The buffer-copy 256 byte alignment
// does not apply. Send just the stripe, so the queue need not clone a 64 MiB map.
export function uploadStripe(queue,pair,plane,allowance) {
  const {data,level,lane}=plane, n=pair.size>>level;
  const block=pair.format===rgba?1:4, width=Math.max(n,block), rows=width/block;
  const pitch=rows*(block===1?4:16);
  requirePbr(data instanceof Uint8Array && data.byteLength===rows*pitch,'wrong mip length');
  const start=plane.row??0;
  const count=Math.min(rows-start,Math.floor(allowance/pitch));
  if(!count) return 0;
  queue.writeTexture({texture:pair.textures[lane],mipLevel:level,origin:[0,start*block,0]},
    data.subarray(start*pitch,(start+count)*pitch),{bytesPerRow:pitch},[width,count*block]);
  plane.row=start+count;
  plane.done=plane.row===rows;
  return count*pitch;
}

// A cliff bounding box can surround the camera even in a tight portrait.
// Preserve the 4K paving tier, then spend the remaining large allocations on
// the subject. Demand still decides which tiers are useful in the first place.
function priority(index,size,px,ceiling) {
  if(size===512) return 0;
  if(size===1024) return 1;
  if(index===0 && ceiling===4096 && px>2048) return 2;
  if(index<ids.length) return index===2?5:6;
  if(index<=6) return 3; // Couture
  if(index<=9) return 4; // Architecture
  return 5; // Trees and foliage
}

// A camera change can leave all 2K allocations occupied by the previous
// subject. Reuse a resident Fast tail only when strictly lower priorities
// can fund the entire promotion, including the old pair during the copy.
function makeRoom(step,slots,density,format,ceiling,space) {
  let possible=space, victim;
  slots.forEach((s,index)=>{
    if(index===step.index || s.pair?.size!==2048) return;
    const px=density[index]??0;
    const rank=px<2048*.60?7:priority(index,2048,px,ceiling);
    if(rank<=step.priority) return;
    const encoding=s.format??format, tail=gpuBytes(1024,encoding);
    possible+=gpuBytes(2048,encoding)-tail;
    if(tail<=space && (!victim || rank>victim.rank || (rank===victim.rank && px<victim.px))) {
      victim={index,size:1024,evict:true,rank,px};
    }
  });
  if(possible>=gpuBytes(step.size,slots[step.index].format??format)) return victim;
}

function preferred(a,b) {
  return !b || a.priority<b.priority || (a.priority===b.priority && a.px>b.px);
}

// Density is the projected width of one repeat in output pixels.
export function chooseMip(slots,density,format,ceiling,now,space) {
  let promote, evict, blocked;
  slots.forEach((s,index)=>{
    const size=s.pair?.size??0, px=density[index]??0;
    if(px>0) s.lastSeen=now;
    // A demoted 1K tile should not bounce straight back to 2K when a
    // stationary shot spans 1100 px, between the two threshold densities.
    s.hot=px>Math.max(size,s.reopen??0)?(s.hot??0)+1:0;
    s.cold=px<size*.60?s.cold??now:null;
    const max=Math.min(ceiling,index===0?4096:2048);
    if(size>max || (size>512 && s.cold!=null && now-s.cold>=3000)) {
      if(!evict || s.lastSeen<evict.lastSeen) evict={index,size:size/2,evict:true,lastSeen:s.lastSeen};
    }
    const encoding=s.format??format;
    // The original terrain WebPs jump from 512 to 2K. Every world detail
    // pair has a Fast 1K step even on a device with no block compression.
    const jump=index<ids.length && size===512 && encoding===rgba;
    const next=size===0?512:jump?2048:size*2;
    if(s.failed || next>max || !s.hot || (size && s.hot<12)) return;
    const step={index,size:next,base:size,px,priority:priority(index,next,px,ceiling)};
    if(gpuBytes(next,encoding)>space) {
      if(preferred(step,blocked)) blocked=step;
    } else if(preferred(step,promote)) promote=step;
  });
  if(evict) return evict;
  if(blocked && preferred(blocked,promote)) {
    return makeRoom(blocked,slots,density,format,ceiling,space)??promote;
  }
  return promote;
}

function materialConstant(device,material,slot) {
  const buffer=device.createBuffer({label:'PBR basis',size:64,usage:GPUBufferUsage.UNIFORM|GPUBufferUsage.COPY_DST});
  const data=new Float32Array(16);
  if(material) {
    material.basis.forEach((row,i)=>data.set(row,4*i));
    data.set([1/material.tileMetres,material.reliefMm/1000,material.maxWaterline,slot+1],12);
  }
  device.queue.writeBuffer(buffer,0,data);
  return {buffer,offset:0,size:64};
}

function launch() {
  return new Worker(new URL('./pbr_worker.js?v=32',import.meta.url),{type:'module',name:'Sun-Ink materials'});
}

export function primeStream(device,options,signal) {
  return primeWorker(options.workerFactory??launch,blockFormat(device),signal);
}

export function createStream(device,cinema,options={},warm) {
  const stream=new MaterialStream(device,cinema,options.workerFactory??launch);
  if(warm) stream.start(performance.now(),warm);
  return stream;
}

class MaterialStream {
  slots=ids.map(()=>({lastSeen:0}));
  pending=[];
  request=0;
  epoch=0;
  retiring=0;
  uploaded=0;
  error='';

  constructor(device,cinema,factory) {
    this.device=device;
    this.factory=factory;
    this.empty=materialConstant(device);
    this.preset(cinema);
    this.visibility=()=>{if(globalThis.document?.hidden) this.suspend()};
    globalThis.document?.addEventListener?.('visibilitychange',this.visibility);
  }
  preset(cinema) {
    this.sampler=materialSampler(this.device,cinema);
    this.ceiling=Math.min(this.device.limits.maxTextureDimension2D,cinema?4096:2048);
    if(this.job?.pair.size>this.ceiling) this.cancel();
  }
  resident() {
    return this.slots.reduce((sum,s)=>sum+(s.pair?.bytes??0),this.preview?.bytes??this.probing??0);
  }
  async showPreview(bytes) {
    let array;
    this.starter=null;
    this.uploaded=this.probing=bytes.length;
    try {
      await checked(this.device,()=>{array=previewArray(this.device,bytes)});
      if(this.disposed || !array) return;
      this.preview=array;
      this.epoch++;
    } catch {
      // A preview is optional even if the device rejects array allocation.
    } finally {
      if(this.preview!==array) array?.destroy();
      this.probing=0;
    }
  }
  cancel() {
    if(!this.job) return;
    this.request++;
    this.job.pair.destroy();
    this.job=null;
    this.worker?.postMessage({type:'cancel'});
  }
  suspend() {
    this.cancel();
    if(!this.revision && this.worker) {
      this.request++;
      this.worker.terminate();
      this.worker=null;
    }
  }
  stop(message) {
    this.error=message;
    this.disabled=true;
    this.worker?.terminate();
    this.worker=null;
    this.cancel();
  }
  fail(message) {
    if(!this.job) return this.stop(message);
    const {index}=this.job, slot=this.slots[index];
    if(index>=ids.length && !slot.pair && slot.format!==rgba) {
      // Retry the starter once from independent lossless images. Never mix
      // a block-compressed tail and RGBA levels in the same texture.
      slot.format=rgba;
    } else slot.failed=true;
    this.error=message;
    this.cancel();
  }
  receive(m) {
    if(this.disposed || m.request!==this.request || !this.worker) return;
    try {
      if(m.type==='failed') return this.fail(m.message);
      if(m.type==='ready' && !this.revision) {
        requirePbr(m.format===rgba || m.format===blockFormat(this.device),'unsupported blocks');
        const n=m.materials?.length;
        requirePbr((n===ids.length || n===ids.length+detailIds.length) && !!m.revision,'release');
        if(m.formats) requirePbr(m.formats.length===n && m.formats.every(
          f=>f===rgba || f===blockFormat(this.device)),'unsupported slot format');
        this.format=m.format;
        this.revision=m.revision;
        this.worldRevision=m.worldRevision;
        if(m.worldRevision) this.starter=m.preview;
        this.slots=m.materials.map((material,i)=>({lastSeen:0,format:m.formats?.[i]??m.format,
          constants:materialConstant(this.device,material,i)}));
        return;
      }
      const {job}=this;
      if(!job || m.revision!==this.revision) return;
      if(m.type==='complete') {
        requirePbr(!job.planes.length && job.arrived.size===2*job.count,'incomplete pair');
        job.complete=true;
        return;
      }
      requirePbr(m.type==='levels' && !job.planes.length && m.planes?.length,'invalid packet');
      for(const {level,lane,data} of m.planes) {
        const key=level*2+lane;
        requirePbr((lane===0 || lane===1) && Number.isInteger(level) &&
          level>=0 && level<job.count && !job.arrived.has(key),'invalid mip');
        job.arrived.add(key);
        job.planes.push({level,lane,data});
      }
    } catch(error) { this.fail(error.message); }
  }
  start(now,warm) {
    warm?.detach();
    const worker=this.worker=warm?.worker??this.factory();
    worker.onmessage=event=>this.receive(event.data);
    worker.onerror=event=>{
      event.preventDefault?.();
      if(this.worker===worker) this.stop('Worker unavailable');
    };
    worker.onmessageerror=()=>{if(this.worker===worker) this.stop('Worker transfer failed')};
    this.initTime=now;
    const request=++this.request;
    if(!warm) worker.postMessage({type:'init',request,format:blockFormat(this.device),preview:true});
    else if(warm.reply) this.receive(warm.reply);
  }
  commit(encoder,index,pair) {
    const slot=this.slots[index],old=slot.pair;
    if(old) {
      if(pair) copyTail(encoder,old,pair);
      this.pending.push(old);
      this.retiring+=old.bytes;
    }
    slot.pair=pair;
    slot.reopen=pair && old?.size>pair.size?old.size*.60:0;
    slot.hot=0;
    slot.cold=null;
    this.epoch++;
    this.job=null;
  }

  requestLevel(step,now,encoder,space) {
    const {index,size,base,evict}=step;
    const {device}=this, {format}=this.slots[index];
    if(evict && gpuBytes(size,format)>space) return this.commit(encoder,index,null);
    // Keep an asynchronous allocation failure local to this pair. Do not copy
    // or expose either texture until both allocations have been confirmed.
    device.pushErrorScope('out-of-memory');
    device.pushErrorScope('validation');
    let pair,checked;
    try { pair=allocate(device,format,size); }
    finally { checked=Promise.all([device.popErrorScope(),device.popErrorScope()]); }
    const count=base?Math.log2(size/base):1+Math.log2(size);
    const job=this.job={index,pair,count,arrived:new Set(),planes:[],time:now};
    const request=++this.request;
    checked.then(errors=>{
      if(this.job!==job) return;
      const failure=errors.find(Boolean);
      if(failure) return this.fail(failure.message);
      if(evict) { job.complete=true; return; }
      this.worker.postMessage({type:'promote',request,revision:this.revision,index,size,base,format});
    }).catch(error=>{if(this.job===job) this.fail(error.message)});
  }

  trim(budget) {
    if(this.resident()+this.retiring<=budget) return;
    this.cancel();
    if(this.preview && budget<this.preview.bytes) {
      this.preview.destroy();
      this.preview=null;
      this.epoch++;
    }
    const order=this.slots.slice().sort((a,b)=>a.lastSeen-b.lastSeen);
    for(const slot of order) {
      if(!slot.pair) continue;
      slot.pair.destroy();
      slot.pair=null;
      this.epoch++;
      if(this.resident()+this.retiring<=budget) break;
    }
  }

  tick(encoder,density,now,budget,paused=false) {
    this.uploaded=0;
    if(this.disabled || this.disposed) return;
    if(globalThis.document?.hidden || globalThis.navigator?.connection?.saveData) {
      this.suspend();
      return;
    }
    try {
      if(!this.worker) return this.start(now);
      if(!this.revision) {
        if(now-this.initTime>15000) this.stop('Pack timeout');
        return;
      }
      this.trim(budget);
      const {job,slots,format,ceiling}=this;
      const space=budget-this.resident()-this.retiring;
      // The one-shot preview fits below even a single 512 KiB stripe.
      // A slow frame can defer promotion without hiding the new surfaces.
      if(this.starter && this.starter.length<=space) {
        return void this.showPreview(this.starter);
      }
      if(job && job.pair.bytes>space) return this.cancel();
      if(paused && job?.planes.length) job.time=now;
      if(job && now-job.time>20000) return this.fail('Promotion timeout');
      const step=chooseMip(slots,density,format,ceiling,now,space);
      if(job?.complete) return this.commit(encoder,job.index,job.pair);
      if(!job) {
        if(step && !this.retiring && (!paused || step.evict)) this.requestLevel(step,now,encoder,space);
        return;
      }
      if(!job.planes.length || paused) return;
      const limit=job.pair.size<=1024?mib/2:job.pair.size===2048?mib:2*mib;
      while(job.planes.length && this.uploaded<limit) {
        const plane=job.planes[0];
        this.uploaded+=uploadStripe(this.device.queue,job.pair,plane,limit-this.uploaded);
        if(!plane.done) break;
        job.planes.shift();
      }
      job.time=now;
      if(!job.planes.length) this.worker.postMessage({type:'next',request:this.request});
    } catch(error) { this.fail(error.message); }
  }
  submitted() {
    if(!this.pending.length) return;
    const layers=this.pending.splice(0);
    const finish=()=>{ for(const layer of layers) { this.retiring-=layer.bytes; layer.destroy(); } };
    this.device.queue.onSubmittedWorkDone().then(finish,finish);
  }
  dispose() {
    this.disposed=true;
    globalThis.document?.removeEventListener?.('visibilitychange',this.visibility);
    this.stop(this.error);
    for(const slot of this.slots) {
      slot.pair?.destroy();
      slot.constants?.buffer.destroy();
    }
    for(const p of this.pending) p.destroy();
    this.preview?.destroy();
    this.empty.buffer.destroy();
  }
  bindings(index,fallback) {
    const slot=this.slots[index];
    const views=slot?.pair?.views??this.preview?.pairs[index];
    return views?[...views,slot.constants]:[...fallback,this.empty];
  }
  stats() {
    const bytes=this.resident();
    return {format:this.format,world:this.worldRevision,uploaded:this.uploaded,error:this.error,bytes,
      formats:this.slots.map(s=>s.format),
      peak:bytes+this.retiring+(this.job?.pair.bytes??0),sizes:this.slots.map(s=>s.pair?.size??0)};
  }
}
