import { openPack } from './pbr_transport.js?v=32';

// Keep tiny tails together. A 512 block chain used to need twenty separate
// round trips before the first complete material could replace the atlas.
async function* packets(levels,signal) {
  const limit=512*1024;
  let batch=[],bytes=0;
  for await(const plane of levels) {
    if(signal.aborted) return;
    if(bytes && bytes+plane.data.byteLength>limit) {
      yield batch;
      batch=[];
      bytes=0;
    }
    batch.push(plane);
    bytes+=plane.data.byteLength;
    if(bytes>=limit) {
      yield batch;
      batch=[];
      bytes=0;
    }
  }
  if(batch.length) yield batch;
}

// One promotion at a time. The owner acknowledges each plane after its last
// stripe, so a stalled tab cannot accumulate decoded top levels.
export function workerPort(port,open=openPack) {
  let pack, current, resume;
  function cancel() {
    current?.abort();
    resume?.();
    current=resume=undefined;
  }
  port.onmessage=async({data:msg})=>{
    if(msg.type==='next') {
      if(current?.request===msg.request) resume?.();
      return;
    }
    cancel();
    if(msg.type==='cancel') return;
    const controller=current=new AbortController();
    const {request,index,size,base}=msg;
    controller.request=request;
    const signal=controller.signal;
    const send=(info,transfer=[])=>port.postMessage({...info,request,revision:pack?.revision},transfer);
    try {
      if(msg.type==='init') {
        const release=await open(msg.format,signal);
        let preview;
        if(msg.preview && release.preview) {
          try { preview=await release.preview(signal); }
          catch { /* Missing preview data never disables verified per-surface loads. */ }
        }
        if(signal.aborted) return;
        pack=release;
        send({type:'ready',format:pack.format,formats:pack.formats,worldRevision:pack.worldRevision,
          materials:pack.doc.materials,budget:pack.doc.budget,preview},preview?[preview.buffer]:[]);
        return;
      }
      if(!pack || msg.revision!==pack.revision) throw Error('Stale PBR revision');
      const levels=pack.levels(pack.doc.materials[index],size,base,signal,msg.format);
      for await(const planes of packets(levels,signal)) {
        if(signal.aborted) return;
        await new Promise(resolve=>{
          resume=resolve;
          send({type:'levels',planes},planes.map(p=>p.data.buffer));
        });
        if(signal.aborted) return;
      }
      send({type:'complete'});
    } catch(error) {
      controller.abort();
      if(current===controller) send({type:'failed',message:String(error.message)});
    }
  };
}

if(typeof WorkerGlobalScope!=='undefined' && self instanceof WorkerGlobalScope) workerPort(self);
