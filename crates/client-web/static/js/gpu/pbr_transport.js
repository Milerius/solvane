import { blockFile, formats, gpuBytes, rgba, requirePbr, validateBlocks, validateDetail, validateManifest, verifyBytes }
  from './pbr_manifest.js?v=32';
import { webpLevels } from './pbr_decode.js?v=32';

const root='/textures/pbr_4k/';
const parse=bytes=>JSON.parse(new TextDecoder('utf-8',{fatal:true}).decode(bytes));

async function bounded(stream,cap) {
  const reader=stream.getReader(), result=new Uint8Array(cap);
  let length=0;
  try {
    for(;;) {
      const {value,done}=await reader.read();
      if(done) return result.subarray(0,length);
      requirePbr(length+value.length<=cap,'response exceeds budget');
      result.set(value,length);
      length+=value.length;
    }
  } finally { await reader.cancel().catch(()=>{}); }
}

async function body(response,cap,exact=false) {
  const length=response.headers.get('Content-Length');
  requirePbr(!length || Number(length)<=cap,'content length');
  const bytes=await bounded(response.body,cap);
  requirePbr(!exact || bytes.length===cap,'truncated object');
  return bytes;
}

async function get(load,path,signal,receipt) {
  const response=await load(path,{signal,redirect:'error',mode:'same-origin'});
  requirePbr(response.status===200,'HTTP '+response.status);
  const bytes=await body(response,receipt?.bytes??65536,Boolean(receipt));
  return receipt?verifyBytes(bytes,receipt.sha256):bytes;
}

// The release job transcodes verified UASTC offline. A physical block occupies
// 16 bytes at every extent, including the last two logical mip levels.
async function inflate(bytes,length) {
  const stream=new Blob([bytes]).stream().pipeThrough(new DecompressionStream('deflate'));
  const expanded=await bounded(stream,length);
  requirePbr(expanded.length===length,'bad block count');
  return expanded;
}

export function blockReader(load,url,index,format) {
  const cache=new Map();
  async function part(name,size,signal) {
    const row=index[name], prefix=row.prefix512;
    const tag='"'+row.sha256+'"';
    let prev=cache.get(name);
    if(size>=2048) return get(load,url+name,signal,row);
    const small=size===512;
    if(prev && small) return prev.subarray(0,prefix.bytes);
    if(prev?.length===row.bytes) {
      cache.delete(name);
      return prev.subarray(prefix.bytes);
    }
    const start=small || !prev?0:prefix.bytes, end=small?prefix.bytes:row.bytes;
    const headers={Range:'bytes='+start+'-'+(end-1)};
    if(start) headers['If-Range']=tag;
    const response=await load(url+name,{signal,headers,mode:'same-origin',redirect:'error'});
    requirePbr(response.headers.get('ETag')===tag && !response.headers.get('Content-Encoding'),'range validator');
    if(response.status===206) {
      const range='bytes '+start+'-'+(end-1)+'/'+row.bytes;
      requirePbr(response.headers.get('Content-Range')===range,'Content-Range');
      const bytes=await body(response,end-start,true);
      if(small) {
        cache.set(name,await verifyBytes(bytes,prefix.sha256));
        return bytes;
      }
      const full=new Uint8Array(row.bytes);
      if(start) full.set(prev);
      full.set(bytes,start);
      prev=await verifyBytes(full,row.sha256);
    } else {
      requirePbr(response.status===200,'range refused');
      prev=await verifyBytes(await body(response,row.bytes,true),row.sha256);
    }
    if(small) {
      const bytes=await verifyBytes(prev.subarray(0,prefix.bytes),prefix.sha256);
      cache.set(name,prev);
      return bytes;
    }
    cache.delete(name);
    return prev.subarray(prefix.bytes);
  }

  return async function* levels(material,size,base,signal) {
    requirePbr(size===512?base===0:base===size/2,'missing compressed tail');
    const names=['pigment_xy','ormh'].map(role=>blockFile(material.id,Math.max(1024,size),role,format));
    const blobs=await Promise.all(names.map(name=>part(name,size,signal)));
    for(let lane=0;lane<2;lane++) {
      const bytes=await inflate(blobs[lane],base?size*size:gpuBytes(size,format)/2);
      let offset=0;
      for(let n=size,level=0;n>base;n>>=1,level++) {
        const length=Math.max(n,4)**2;
        yield {lane,level,data:bytes.slice(offset,offset+length)};
        offset+=length;
      }
    }
  };
}

async function openRelease({revision,blocks},validate,preferred,signal,load) {
  requirePbr(typeof revision==='string' && /^[a-f0-9]{64}$/.test(revision),'release');
  const url=root+revision+'/';
  const raw=await verifyBytes(await get(load,url+'manifest.json',signal),revision);
  const doc=validate(parse(raw),raw.length);
  const fallback=(m,n,base,signal)=>webpLevels(m,n,base,r=>get(load,url+r.file,signal,r));
  if(formats[preferred] && blocks && globalThis.DecompressionStream) {
    try {
      const index=await verifyBytes(await get(load,url+'blocks/index.json',signal),blocks);
      const entries=validateBlocks(parse(index),doc,preferred);
      return {revision,doc,format:preferred,fallback,levels:blockReader(load,url+'blocks/',entries,preferred)};
    } catch(error) {
      if(signal.aborted) throw error;
      // An absent or stale optional block release has no effect on the WebP path.
    }
  }
  return {revision,doc,format:rgba,fallback,levels:fallback};
}

async function optional(signal,ms,read) {
  signal.throwIfAborted();
  const timeout=new AbortController();
  const abort=()=>timeout.abort();
  const limit=setTimeout(abort,ms);
  signal.addEventListener('abort',abort,{once:true});
  try {
    return await read(timeout.signal);
  } catch(error) {
    if(signal.aborted) throw error;
    // Neither a stalled preview nor a partial rollout can disable terrain.
  } finally {
    clearTimeout(limit);
    signal.removeEventListener('abort',abort);
  }
}

export async function openPack(preferred,signal,load=fetch) {
  const pointer=parse(await get(load,root+'release.json',signal));
  const [base,world]=await Promise.all([
    openRelease(pointer,validateManifest,preferred,signal,load),
    pointer.world && optional(signal,5000,s=>openRelease(pointer.world,validateDetail,preferred,s,load))
  ]);
  if(!world) return base;
  const materials=base.doc.materials.concat(world.doc.materials);
  const release=m=>m.auxiliary?world:base;
  return {
    revision:base.revision,worldRevision:world.revision,doc:{...base.doc,materials},format:base.format,
    formats:materials.map(m=>release(m).format),
    preview(signal) {
      const {preview}=world.doc;
      return optional(signal,1800,s=>get(load,root+world.revision+'/'+preview.file,s,preview));
    },
    levels(m,n,tail,signal,format) {
      const pack=release(m);
      return (format===rgba?pack.fallback:pack.levels)(m,n,tail,signal);
    }
  };
}
