import { detailIds, ids, previewBytes, rgba } from './pbr_manifest.js?v=32';

// One verified 64px texture array, interleaved by mip. All eight materials
// can appear on the next frame with seven small queue writes in total.
export function previewArray(device,bytes) {
  const count=detailIds.length*2;
  if(bytes?.length!==previewBytes || device.limits.maxTextureArrayLayers<count) return;
  const texture=device.createTexture({
    label:'World preview',size:[64,64,count],format:rgba,mipLevelCount:7,
    usage:GPUTextureUsage.COPY_DST|GPUTextureUsage.TEXTURE_BINDING
  });
  const pairs=[];
  try {
    let offset=0;
    for(let n=64,level=0;n>=1;n>>=1,level++) {
      const end=offset+4*count*n*n;
      device.queue.writeTexture({texture,mipLevel:level},bytes.subarray(offset,end),
        {bytesPerRow:4*n,rowsPerImage:n},[n,n,count]);
      offset=end;
    }
    for(let i=0;i<detailIds.length;i++) {
      pairs[ids.length+i]=[0,1].map(lane=>texture.createView({
        dimension:'2d',baseArrayLayer:2*i+lane,arrayLayerCount:1
      }));
    }
    return {pairs,bytes:bytes.length,destroy:()=>texture.destroy()};
  } catch(error) {
    texture.destroy();
    throw error;
  }
}

// Start validation in parallel with the optional Cinema shaders. No textures
// are allocated and no Classic draw is changed until the preset is committed.
export function primeWorker(factory,format,signal) {
  if(globalThis.document?.hidden || globalThis.navigator?.connection?.saveData) return;
  let worker;
  try {
    worker=factory();
    const warm={worker,discard:()=>worker.terminate()};
    worker.onmessage=e=>{warm.reply=e.data};
    worker.onmessageerror=()=>{warm.reply={type:'failed',request:1,message:'Worker unavailable'}};
    worker.onerror=e=>{e.preventDefault?.();worker.onmessageerror()};
    signal.addEventListener('abort',warm.discard,{once:true});
    warm.detach=()=>signal.removeEventListener('abort',warm.discard);
    worker.postMessage({type:'init',request:1,format,preview:true});
    return warm;
  } catch {
    worker?.terminate();
  }
}
