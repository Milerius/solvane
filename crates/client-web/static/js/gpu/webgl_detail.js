import { detailIds, ids, mib, previewBytes, requirePbr, rgba } from './pbr_manifest.js?v=32';
import { bindDetail } from './webgpu_bridge.js?v=32';

const launch=()=>new Worker(new URL('./pbr_worker.js?v=32',import.meta.url),
  {type:'module',name:'Sun-Ink Fast materials'});
const slots=detailIds.map((_,i)=>ids.length+i).concat(ids.indexOf('honey_cedar_planks'));

function array(gl,size,count) {
  const texture=gl.createTexture();
  try {
    requirePbr(texture,'Fast texture allocation');
    bindDetail(gl,texture,target=>{
      const levels=1+Math.log2(size);
      gl.texStorage3D(target,levels,gl.RGBA8,size,size,2*count);
      requirePbr(gl.getTexParameter(target,gl.TEXTURE_IMMUTABLE_LEVELS)===levels,'Fast storage');
      gl.texParameteri(target,gl.TEXTURE_MIN_FILTER,gl.LINEAR_MIPMAP_LINEAR);
      gl.texParameteri(target,gl.TEXTURE_MAG_FILTER,gl.LINEAR);
      gl.texParameterf(target,gl.TEXTURE_MIN_LOD,size===1024?1:0);
    });
    return texture;
  } catch(error) {
    gl.deleteTexture(texture);
    if(!gl.isContextLost()) bindDetail(gl,null);
    throw error;
  }
}

// Fill 64 through 2 for the requested materials on the first frame.
// The final 1x1 texel remains zero until a complete 512 pair arrives.
function showPreview(gl,texture,size,bytes,count) {
  const layers=2*Math.min(count,detailIds.length);
  bindDetail(gl,texture,target=>{
    for(let n=64,i=0;n>=2;n>>=1) {
      const end=i+4*layers*n*n;
      gl.texSubImage3D(target,Math.log2(size/n),0,0,0,n,n,layers,gl.RGBA,gl.UNSIGNED_BYTE,bytes.subarray(i,end));
      i+=4*detailIds.length*2*n*n;
    }
  });
}

// Send at most 512 KiB per frame. The worker sends pigment, then ORMH, down
// to the 1x1 AO texel. The forward shader treats an all-zero tail as absent.
function stripe(gl,target,plane,job,limit) {
  const {data,level,lane}=plane,n=job.size>>level;
  const row=plane.row??0;
  const count=Math.min(n-row,Math.floor(limit/(n*4)));
  if(!count) return 0;
  const z=2*job.slot+lane;
  gl.texSubImage3D(target,level+job.offset,0,row,z,n,count,1,gl.RGBA,gl.UNSIGNED_BYTE,
    data.subarray(row*n*4,(row+count)*n*4));
  plane.row=row+count;
  plane.done=plane.row===n;
  return count*n*4;
}

export function startFast(gl,options={}) {
  const stream=new FastMaterials(gl,options);
  return {stats:stream.stats,dispose:()=>stream.stop()};
}

class FastMaterials {
  stats={size:0,loaded:0,uploaded:0,error:''};
  request=0;
  top=0;
  constructor(gl,options) {
    this.gl=gl;
    this.schedule=options.schedule??(fn=>requestAnimationFrame(fn));
    try {
      // The 448px equipment portrait needs only the three couture pairs.
      this.count=options.portrait?3:slots.length;
      this.cap=options.portrait?512:options.size??(globalThis.navigator?.deviceMemory<=4?512:1024);
      const worker=this.worker=(options.workerFactory??launch)();
      worker.onmessage=e=>this.receive(e.data);
      worker.onerror=e=>{e.preventDefault?.();this.fail('Fast worker failed')};
      worker.onmessageerror=()=>this.fail('Fast transfer failed');
      this.arm();
      worker.postMessage({type:'init',request:++this.request,format:rgba,preview:true});
    } catch(error) { this.stop(error.message); }
  }
  finish(message=this.stats.error) {
    clearTimeout(this.timer);
    this.worker?.terminate();
    this.worker=this.job=null;
    this.stats.error=message;
  }
  fail(message) {
    if(this.stats.size) this.finish(message);
    else this.stop(message);
  }
  stop(message='') {
    this.finish(message);
    if(this.texture) {
      this.gl.deleteTexture(this.texture);
      if(!this.gl.isContextLost()) bindDetail(this.gl,null);
    }
    this.texture=null;
    this.stats.size=this.stats.loaded=0;
  }
  arm() {
    clearTimeout(this.timer);
    this.timer=setTimeout(()=>this.fail('Fast worker timeout'),20000);
  }
  next(index) {
    const {gl,worker,cap,texture,stats,revision,count}=this;
    const full=index===count && (cap===512 || stats.loaded!==count);
    if(full || index===2*count) {
      if(this.top===count) {
        bindDetail(gl,texture,t=>gl.texParameterf(t,gl.TEXTURE_MIN_LOD,0));
        stats.size=1024;
      }
      return this.finish();
    }
    const size=index<count?512:1024;
    const slot=index%count;
    this.job={index,slot,size,offset:Math.log2(cap/size),planes:[],arrived:0};
    this.arm();
    worker.postMessage({type:'promote',request:++this.request,revision,index:slots[slot],
      size,format:rgba,base:size===512?0:512});
  }
  flush=()=>{
    const {gl,worker,job,texture,stats,request}=this;
    if(!worker || !job) return;
    try {
      if(gl.isContextLost()) return this.stop('WebGL2 unavailable');
      stats.uploaded=0;
      const limit=mib/2;
      bindDetail(gl,texture,target=>{
        while(job.planes.length && stats.uploaded<limit) {
          const plane=job.planes[0];
          stats.uploaded+=stripe(gl,target,plane,job,limit-stats.uploaded);
          if(!plane.done) break;
          job.planes.shift();
        }
      });
      if(job.planes.length) this.schedule(this.flush);
      else {
        this.arm();
        worker.postMessage({type:'next',request});
      }
    } catch(error) { this.stop(error.message); }
  };
  receive(m) {
    const {stats,job}=this;
    if(m.request!==this.request || !this.worker) return;
    try {
      clearTimeout(this.timer);
      if(m.type==='failed') {
        if(!job) return this.stop(m.message);
        stats.error=m.message;
        return this.next(job.index+1);
      }
      if(m.type==='ready' && !this.revision) {
        requirePbr(m.worldRevision && m.materials.length===ids.length+detailIds.length,'Fast release');
        this.revision=m.revision;
        try { this.texture=array(this.gl,this.cap,this.count); }
        catch(error) {
          if(this.cap!==1024 || this.gl.isContextLost()) throw error;
          this.cap=512;
          this.texture=array(this.gl,this.cap,this.count);
        }
        if(m.preview?.length===previewBytes) {
          showPreview(this.gl,this.texture,this.cap,m.preview,this.count);
          stats.uploaded=m.preview.length;
          stats.size=64;
        }
        return this.next(0);
      }
      requirePbr(job && m.revision===this.revision && !job.planes.length,'stale Fast packet');
      const count=job.size===512?20:2;
      if(m.type==='complete') {
        requirePbr(job.arrived===count,'incomplete Fast pair');
        if(job.size===512) { stats.loaded++; stats.size=512; }
        else this.top++;
        return this.next(job.index+1);
      }
      requirePbr(m.type==='levels' && m.planes?.length,'missing Fast data');
      for(const {data,level,lane} of m.planes) {
        requirePbr(job.arrived<count && level===(job.arrived>>1) && lane===(job.arrived&1) &&
          data instanceof Uint8Array && data.length===4*(job.size>>level)**2,'invalid Fast level');
        job.arrived++;
        job.planes.push({data,level,lane});
      }
      this.schedule(this.flush);
    } catch(error) { this.stop(error.message); }
  }
}
