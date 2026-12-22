export const presets=['low','balanced','cinema4k'];
const key='solvane.graphics.quality';

export function selectedQuality(search,storage) {
  const override=new URLSearchParams(search).get('quality');
  if(presets.includes(override)) return override;
  try {
    const saved=(storage??globalThis.window?.localStorage)?.getItem(key);
    if(presets.includes(saved)) return saved;
  } catch { /* Storage is optional. */ }
  return 'low';
}

export function persistQuality(name,storage) {
  if(!presets.includes(name)) return;
  try { (storage??globalThis.window?.localStorage)?.setItem(key,name); } catch { /* Session only. */ }
}

// Only the GPU scene gets a larger drawing buffer. The original GL/input
// canvas remains under Rust ownership, with CSS hit testing in the same space.
export function outputExtent(w,h,dpr,limit) {
  const portrait=h>w;
  const scale=Math.min(2,dpr>0?dpr:1,limit/Math.max(w,h),
    (portrait?2160:3840)/w,(portrait?3840:2160)/h);
  return [Math.max(1,Math.round(w*scale)),Math.max(1,Math.round(h*scale))];
}

export function sceneExtent(output,scale) {
  return output.map(x=>Math.max(2,2*Math.round(x*scale/2)));
}

export function resolutionGuard() {
  let ema=0,scale=1,hot=0,cool=0,misses=0,step=0;
  function sample(ms,suspended=false) {
    if(suspended || !(Number.isFinite(ms) && ms>0)) return scale;
    ema=ema?ema+(Math.min(100,ms)-ema)*.12:Math.min(100,ms);
    hot=ema>16.6?hot+1:0;
    cool=ema<14?cool+1:0;
    misses=hot && scale===.75?misses+1:0;
    if(hot>=3 && scale>.75) {
      scale=Math.max(.75,scale-(ema>25?2:1)/16);
      hot=0;
    } else if(cool>=120) {
      scale=Math.min(1,scale+1/16);
      cool=0;
    }
    // Reduced reflection tracing, then a flat deck, then a lower preset.
    if(misses>=10) step=Math.max(step,Math.min(3,Math.floor(misses/10)));
    return scale;
  }
  return {sample,get scale(){return scale},get ema(){return ema},get step(){return step}};
}

// Read only two timestamps. A busy readback buffer skips a sample, never a frame.
export function gpuTimer(device) {
  if(!device.features?.has('timestamp-query')) return;
  const {QUERY_RESOLVE,COPY_SRC,COPY_DST,MAP_READ}=GPUBufferUsage;
  const querySet=device.createQuerySet({type:'timestamp',count:2});
  const result=device.createBuffer({size:16,usage:QUERY_RESOLVE|COPY_SRC});
  const read=device.createBuffer({size:16,usage:COPY_DST|MAP_READ});
  let busy=false,sample=0,disposed=false;
  return {
    begin:()=>busy?undefined:{querySet,beginningOfPassWriteIndex:0},
    end:()=>busy?undefined:{querySet,endOfPassWriteIndex:1},
    finish(encoder) {
      if(busy) return;
      encoder.resolveQuerySet(querySet,0,2,result,0);
      encoder.copyBufferToBuffer(result,0,read,0,16);
    },
    submitted() {
      if(busy) return;
      busy=true;
      read.mapAsync(GPUMapMode.READ).then(()=>{
        if(disposed) return;
        const times=new BigUint64Array(read.getMappedRange());
        sample=Number(times[1]-times[0])/1e6;
        read.unmap();
      }).catch(()=>{}).finally(()=>{busy=false});
    },
    take() { const n=sample; sample=0; return n; },
    dispose() { disposed=true; querySet.destroy(); result.destroy(); read.destroy(); }
  };
}

// The first Classic frame does not wait on preferences or any Cinema asset.
// A manual choice supersedes even a pending dynamic import. Only a frame
// boundary can install new render targets or release the active renderer.
export function qualityController(env,current,replace) {
  let requested,controller,pending,reason='',retired=false;
  async function select(name,automatic=false) {
    if(retired || env.signal.aborted || !presets.includes(name)) return false;
    if(!automatic) requested=name;
    reason='';
    controller?.abort();
    controller=null;
    pending?.dispose?.();
    pending=null;
    if(name===current().mode && !current().guard?.step) return true;
    if(name==='low') {
      pending={classic:true};
      return true;
    }
    const token=controller=new AbortController(), {signal}=token;
    const timeout=setTimeout(()=>token.abort(Error('Preset timeout')),90000);
    try {
      const canceled=new Promise((_,reject)=>{
        signal.addEventListener('abort',()=>reject(signal.reason),{once:true});
      });
      const load=import('./cinema.js?v=32').then(({prepareCinema})=>{
        signal.throwIfAborted();
        return prepareCinema(env,name,signal,current().mode==='low');
      });
      const ready=await Promise.race([load,canceled]);
      if(signal.aborted || retired) return false;
      pending=ready;
      return true;
    } catch(error) {
      if(controller===token && !retired) {
        reason=error.message;
        if(automatic) pending={classic:true};
      }
      return false;
    } finally {
      clearTimeout(timeout);
      if(controller===token) controller=null;
    }
  }
  function submit(args) {
    if(!pending && current().mode==='low') return current().submit(...args);
    try {
      if(pending) {
        const ready=pending;
        pending=null;
        ready.adopt?.(current());
        replace(ready.classic?undefined:ready);
      }
      const active=current();
      const ok=active.submit(...args);
      if(active.guard?.step===3 && !controller) void select(active.cinema?'balanced':'low',true);
      return ok;
    } catch(error) {
      if(current().mode==='low') throw error;
      reason=error.message;
      replace();
      return current().submit(...args);
    }
  }
  function retire() {
    retired=true;
    controller?.abort();
    pending?.dispose?.();
    pending=null;
  }
  const stats=()=>({...current().stats(),requested,reason,loading:!!controller || !!pending});
  const start=()=>requested===undefined && select(selectedQuality(env.search));
  return {start,select,submit,stats,retire};
}
