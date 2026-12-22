import { gpuBytes, mib, requirePbr, rgba } from './pbr_manifest.js?v=32';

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

function nextSize(size,format) {
  return size===0?512:size===512 && format===rgba?2048:size*2;
}

// Density is the projected width of one repeat in output pixels. Prefer small
// starters for all visible surfaces before filling the closest high mip.
export function chooseMip(slots,density,format,ceiling,now,space) {
  let promote, evict;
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
    const next=nextSize(size,format);
    if(s.failed || next>max || !s.hot || (size && s.hot<12) || gpuBytes(next,format)>space) return;
    if(!promote || size<promote.base || (size===promote.base && px>promote.px)) {
      promote={index,size:next,base:size,px};
    }
  });
  return evict??promote;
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

export function createStream(device,cinema,options={}) {
  return new MaterialStream(device,cinema,options.workerFactory??launch);
}

class MaterialStream {
  slots=Array.from({length:4},()=>({lastSeen:0}));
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
    this.sampler=materialSampler(device,cinema);
    this.ceiling=Math.min(device.limits.maxTextureDimension2D,cinema?4096:2048);
    this.visibility=()=>{if(globalThis.document?.hidden) this.suspend()};
    globalThis.document?.addEventListener?.('visibilitychange',this.visibility);
  }
  resident() {
    return this.slots.reduce((sum,s)=>sum+(s.pair?.bytes??0),0);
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
    this.slots[this.job.index].failed=true;
    this.error=message;
    this.cancel();
  }
  receive(m) {
    if(this.disposed || m.request!==this.request || !this.worker) return;
    try {
      if(m.type==='failed') return this.fail(m.message);
      if(m.type==='ready' && !this.revision) {
        requirePbr(m.format===rgba || m.format===blockFormat(this.device),'unsupported blocks');
        requirePbr(m.materials?.length===4 && !!m.revision,'release');
        this.format=m.format;
        this.revision=m.revision;
        this.slots.forEach((s,i)=>s.constants=materialConstant(this.device,m.materials[i],i));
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
  start(now) {
    const worker=this.worker=this.factory();
    worker.onmessage=event=>this.receive(event.data);
    worker.onerror=event=>{
      event.preventDefault?.();
      if(this.worker===worker) this.stop('Worker unavailable');
    };
    worker.onmessageerror=()=>{if(this.worker===worker) this.stop('Worker transfer failed')};
    this.initTime=now;
    worker.postMessage({type:'init',request:++this.request,format:blockFormat(this.device)});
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
    const {device,format}=this;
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
      this.worker.postMessage({type:'promote',request,revision:this.revision,index,size,base});
    }).catch(error=>{if(this.job===job) this.fail(error.message)});
  }

  trim(budget) {
    if(this.resident()+this.retiring<=budget) return;
    this.cancel();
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
    this.empty.buffer.destroy();
  }
  bindings(index,fallback) {
    const slot=this.slots[index];
    return slot.pair?[...slot.pair.views,slot.constants]:[...fallback,this.empty];
  }
  stats() {
    const bytes=this.resident();
    return {format:this.format,uploaded:this.uploaded,error:this.error,bytes,
      peak:bytes+this.retiring+(this.job?.pair.bytes??0),sizes:this.slots.map(s=>s.pair?.size??0)};
  }
}
