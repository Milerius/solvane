import { bind } from './pipelines.js?v=32';

export const particleCount=760+192+44;
const binding=(buffer,size,offset=0)=>({buffer,offset,size});

function ambient() {
  const data=new Float32Array(particleCount*12);
  for(let i=0;i<particleCount;i++) {
    const kind=i<760?0:i<952?1:2;
    const age=(i*.61803399)%1, x=(i*17.41)%24-12, z=(i*13.9)%24-12;
    data.set([x,6.8-age*8.6,z,age, 0,0,0,[.6,7.69,1][kind], 1,1,1,kind],i*12);
  }
  return data;
}

function uniforms(device) {
  const align=Math.max(16,device.limits.minUniformBufferOffsetAlignment);
  const stride=Math.ceil(464/align)*align;
  const usage=GPUBufferUsage.UNIFORM|GPUBufferUsage.COPY_DST;
  const frame=device.createBuffer({label:'FrameUniforms',size:3*stride,usage});
  const player=device.createBuffer({label:'Player',size:3*align,usage});
  const ring=Array.from({length:3},(_,i)=>({
    resources:[binding(frame,464,i*stride),binding(player,16,i*align)],groups:new Map()
  }));
  let slot=0;
  function upload(words,feet) {
    slot=(slot+1)%3;
    device.queue.writeBuffer(frame,slot*stride,words);
    device.queue.writeBuffer(player,slot*align,feet);
  }
  function group(layout) {
    const {resources,groups}=ring[slot];
    if(!groups.has(layout)) groups.set(layout,bind(device,layout,resources));
    return groups.get(layout);
  }
  return {upload,group,get current(){return ring[slot].resources}};
}

function validate(words,feet,models,surfaces,bones,commands) {
  const n=models.length/16;
  if(words.length!==116 || words[39]<=0 || feet.length!==4 || !Number.isInteger(n) ||
     surfaces.length!==40*n || bones.length%384 || commands.length%6) throw Error('Invalid frame layout');
  for(const data of [words,feet,models,surfaces,bones]) {
    for(let i=0;i<data.length;i++) if(!Number.isFinite(data[i])) throw Error('Invalid frame value');
  }
  const m=models, step=n*4;
  for(let i=0;i<n;i++) {
    const x=i*4,y=x+step,z=y+step;
    const det=m[x]*(m[y+1]*m[z+2]-m[y+2]*m[z+1])+m[x+1]*(m[y+2]*m[z]-m[y]*m[z+2])+
      m[x+2]*(m[y]*m[z+1]-m[y+1]*m[z]);
    const base=surfaces[40*i+12];
    if(!det || (base!==-1 && (!Number.isInteger(base) || base<0 || (base+24)*16>bones.length))) {
      throw Error('Invalid model or palette');
    }
  }
  return n;
}

// Only botanical batches use indirect draws. CPU-selected actors, shadow
// casters and transparent geometry keep their original, stable draw order.
function bounds(spheres,models,n,start,count,radius) {
  const step=4*n;
  for(let i=4*start;i<4*(start+count);i+=4) {
    let scale=0;
    for(let j=i;j<i+3*step;j+=step) {
      scale=Math.max(scale,models[j]**2+models[j+1]**2+models[j+2]**2);
    }
    const p=i+3*step;
    spheres[i]=models[p];
    spheres[i+1]=models[p+1];
    spheres[i+2]=models[p+2];
    spheres[i+3]=radius*Math.sqrt(scale)+.65; // wind and player deformation
  }
}

// Each batch owns independent zero-offset ranges. arrayLength() therefore
// excludes trailing capacity and candidates from a neighboring batch.
function visibilityBatch(device,allocate,batches,i,size,start,ids,first,indices) {
  let batch=batches[i];
  if(!batch || batch.candidates.buffer.size<size) {
    batch?.candidates.buffer.destroy();
    batch?.visible.buffer.destroy();
    batch?.args.buffer.destroy();
    batches[i]=batch={
      candidates:binding(allocate('Candidates',size),size),
      visible:binding(allocate('Visible',size),size),
      args:binding(allocate('Indexed arguments',20,GPUBufferUsage.INDIRECT),20),groups:new Map()
    };
  }
  if(batch.start!==start || batch.candidates.size!==size) {
    batch.candidates.size=batch.visible.size=size;
    batch.start=start;
    batch.groups.clear();
    device.queue.writeBuffer(batch.candidates.buffer,0,ids,start,size/4);
  }
  if(batch.indices!==indices || batch.first!==first) {
    batch.indices=indices;
    batch.first=first;
    device.queue.writeBuffer(batch.args.buffer,0,Uint32Array.of(indices,0,first,0,0));
  }
  return batch;
}

export function createBuffers(device) {
  const {STORAGE,COPY_DST}=GPUBufferUsage;
  const limit=Math.min(device.limits.maxBufferSize,device.limits.maxStorageBufferBindingSize);
  const frame=uniforms(device), groups=new Map(), resources=[], batches=[];
  let ids, spheres;
  function allocate(label,size,extra=0) {
    if(size>limit) throw Error('GPU storage limit');
    // Keep an exact 20-byte argument allocation. Round growing tables up only
    // when the device can also accommodate the unused capacity.
    const capacity=2**Math.ceil(Math.log2(size));
    const bytes=extra || capacity>limit?size:capacity;
    return device.createBuffer({label,size:bytes,usage:STORAGE|COPY_DST|extra});
  }
  // Resource size is logical, even when the allocation has unused capacity.
  function storage(index,size) {
    const old=resources[index];
    if(old?.size===size) return old;
    groups.clear();
    for(const batch of batches) batch.groups.clear();
    let buffer=old?.buffer;
    if(!buffer || buffer.size<size) {
      buffer?.destroy();
      buffer=allocate('Storage '+index,size);
    }
    return resources[index]=binding(buffer,size);
  }
  const particles=ambient();
  resources[6]=storage(3,particles.byteLength);
  device.queue.writeBuffer(resources[3].buffer,0,particles);

  function upload(words,feet,models,surfaces,bones,commands) {
    const n=validate(words,feet,models,surfaces,bones,commands);
    frame.upload(words,feet);
    if(!n) return n;
    device.queue.writeBuffer(storage(0,models.byteLength).buffer,0,models);
    device.queue.writeBuffer(storage(5,surfaces.byteLength).buffer,0,surfaces);
    const palette=storage(2,Math.max(64,bones.byteLength));
    if(bones.length) device.queue.writeBuffer(palette.buffer,0,bones);
    const table=storage(4,n*4);
    if(!ids || ids.length<n) {
      ids=Uint32Array.from({length:table.buffer.size/4},(_,i)=>i);
      spheres=new Float32Array(ids.length*4);
      device.queue.writeBuffer(table.buffer,0,ids);
    }
    return n;
  }

  function culling(i,draw,models,n,start,count,first,indices) {
    bounds(spheres,models,n,start,count,draw.radius);
    return visibilityBatch(device,allocate,batches,i,count*4,start,ids,first,indices);
  }
  function uploadSpheres(n) {
    device.queue.writeBuffer(storage(1,n*16).buffer,0,spheres,0,n*4);
  }
  function group(layout,batch) {
    const cache=batch?.groups??groups;
    if(!cache.has(layout)) {
      let entries=resources;
      if(batch) {
        entries=resources.slice();
        entries[4]=layout.bindings.includes(7)?batch.candidates:batch.visible;
        entries[7]=batch.visible;
        entries[8]=batch.args;
      }
      cache.set(layout,bind(device,layout,entries));
    }
    return cache.get(layout);
  }
  function extra(bindings=[]) {
    resources.length=9;
    resources.push(...bindings);
    groups.clear();
    for(const batch of batches) batch.groups.clear();
  }
  return {frame,upload,group,culling,uploadSpheres,extra};
}
