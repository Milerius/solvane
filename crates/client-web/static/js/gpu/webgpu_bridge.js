// Unit 11 must have a complete array even for the first Classic draw and
// the frame of a device loss. One black texel selects the original atlases.
const placeholders=new WeakMap();
export function bindDetail(gl,texture,write) {
  const prior=gl.getParameter(gl.ACTIVE_TEXTURE);
  try {
    gl.activeTexture(gl.TEXTURE0+11);
    gl.bindTexture(gl.TEXTURE_2D_ARRAY,texture??placeholders.get(gl)??null);
    write?.(gl.TEXTURE_2D_ARRAY);
  } finally { gl.activeTexture(prior); }
}

export function reserveDetail(canvas) {
  try {
    // Same context attributes as GlDisplay. WebGPU owns a separate canvas.
    const gl=canvas.getContext('webgl2',{alpha:true,antialias:true});
    if(!gl || placeholders.has(gl)) return;
    const zero=gl.createTexture();
    if(!zero) return;
    bindDetail(gl,zero,target=>gl.texStorage3D(target,1,gl.RGBA8,1,1,1));
    placeholders.set(gl,zero);
  } catch { /* WebGPU also runs without an available GL context. */ }
}

// Rust owns the capability floor and final dispatch decision. No promise
// re-enters a borrowed Game or holds a view into its growable WASM memory.
function checkLimits(limits,supported) {
  if(!limits || !supported(Uint32Array.of(
    limits.maxBindGroups,limits.maxTextureDimension2D,limits.maxStorageBuffersPerShaderStage,
    limits.maxComputeInvocationsPerWorkgroup,limits.maxComputeWorkgroupSizeX,
    limits.maxUniformBufferBindingSize,Math.min(0xffffffff,limits.maxStorageBufferBindingSize),
    Math.min(0xffffffff,limits.maxBufferSize)
  ))) throw Error('GPU limits');
}

async function validated(device,build) {
  device.pushErrorScope('out-of-memory');
  device.pushErrorScope('validation');
  try {
    return await build();
  } finally {
    const errors=await Promise.all([device.popErrorScope(),device.popErrorScope()]);
    const error=errors.find(Boolean);
    if(error) throw Error(error.message);
  }
}

// A unique AbortSignal identifies one device generation. A timeout, an
// uncaptured error and device.lost all invalidate the same in-flight work.
class Generation {
  controller=new AbortController();
  stopped=new Promise((_,reject)=>{this.reject=reject});
  constructor(canvas,report,onUnavailable) {
    this.canvas=canvas;
    this.report=report;
    this.onUnavailable=onUnavailable;
  }
  get active() { return !this.controller.signal.aborted; }
  check() {
    if(!this.active) throw Error(this.reason);
  }
  retire(message,detail) {
    if(!this.active) return;
    this.reason=message;
    this.controller.abort();
    this.renderer?.retire();
    this.reject(Error(message));
    this.report('WebGL2',message,detail);
  }
  watch(device) {
    if(!this.active) {
      device.destroy();
      this.check();
    }
    this.device=device;
    const lost=info=>this.retire('device lost',info?.message);
    device.lost.then(lost,lost);
    device.addEventListener('uncapturederror',event=>{
      event.preventDefault();
      this.retire('GPU error',event.error?.message);
    });
  }
  target() {
    this.check();
    const surface=this.canvas.ownerDocument.createElement('canvas');
    surface.id='world-gpu';
    surface.setAttribute('aria-hidden','true');
    this.surface=surface;
    this.context=surface.getContext('webgpu');
    if(!this.context) throw Error('No WebGPU canvas');
  }
  show() {
    // The original canvas keeps pointer capture, focus, resize logic, the
    // transparent tactical layer and GL portraits throughout the session.
    if(!this.shown) {
      this.canvas.before(this.surface);
      this.shown=true;
      this.report('WebGPU');
    }
  }
  shutdown(fallback=true) {
    const failed=!this.active && this.device;
    if(this.active) this.retire('renderer stopped');
    // Rust repaints the retained GL surface before this swap.
    this.surface?.remove();
    try { this.context?.unconfigure(); } catch { /* Already lost. */ }
    try { this.device?.destroy(); } catch { /* Already retired. */ }
    this.renderer=this.device=this.context=this.surface=null;
    if(failed && !fallback) {
      this.report('WebGL2 unavailable',this.reason);
      this.onUnavailable?.();
    }
    // GraphicsFrame is gated by the settings panel. A lost device must
    // activate Fast even when the player keeps both overlays closed.
    if(failed && fallback && this.onFallback) queueMicrotask(this.onFallback);
    this.onFallback=null;
  }
}

function bridge(generation) {
  function call(name,args) {
    generation.check();
    try { generation.renderer[name](...args); }
    catch(error) {
      generation.retire('GPU '+name+' failed',error?.message);
      throw error;
    }
  }
  return {
    stage(...args) { call('stage',args); },
    evict(id) { call('evict',[id]); },
    resize(w,h) { call('resize',[w,h]); },
    submit(...args) {
      if(!generation.active) return false;
      try {
        if(generation.renderer.submit(...args)) generation.show();
        return true;
      } catch(error) {
        generation.retire('GPU submit failed',error?.message);
        return false;
      }
    },
    setQuality(name) { return generation.active && generation.renderer.setQuality(name); },
    onFallback(callback) { generation.onFallback=callback; },
    graphics() { return generation.active?generation.renderer.graphics():{mode:'low',lost:true}; },
    forecast(value) { if(generation.active) generation.renderer.forecast(value); },
    arrival(value) { if(generation.active) generation.renderer.arrival(value); },
    shutdown(fallback) { generation.shutdown(fallback); }
  };
}

async function requestDevice(gpu,adapter) {
  const has=name=>adapter.features?.has(name);
  const compression=['texture-compression-bc','texture-compression-astc'].find(has);
  const requiredFeatures=[compression,has('timestamp-query')?'timestamp-query':null].filter(Boolean);
  if(!requiredFeatures.length) return adapter.requestDevice();
  try { return await adapter.requestDevice({requiredFeatures}); }
  catch {
    const fallback=await gpu.requestAdapter();
    if(!fallback || fallback.isFallbackAdapter || fallback.info?.isFallbackAdapter) throw Error('No hardware adapter');
    return fallback.requestDevice();
  }
}

async function start(generation,navigator,supported,load,options) {
  const gpu=navigator?.gpu;
  if(globalThis.isSecureContext===false || !gpu?.requestAdapter) throw Error('WebGPU unavailable');
  const adapter=await gpu.requestAdapter();
  generation.check();
  if(!adapter || adapter.isFallbackAdapter || adapter.info?.isFallbackAdapter) throw Error('No hardware adapter');
  checkLimits(adapter.limits,supported);
  const device=await requestDevice(gpu,adapter);
  generation.watch(device);
  checkLimits(device.limits,supported);
  const format=gpu.getPreferredCanvasFormat();
  // Forced GL and unsupported devices never need the GPU encoder modules.
  const [{buildPipelines,fetchShaders},{createRenderer}]=await Promise.all([
    import('./pipelines.js?v=32'),import('./passes.js?v=32')
  ]);
  generation.check();
  const sources=await fetchShaders(load,generation.controller.signal);
  generation.check();
  const ready=await validated(device,async()=>{
    const pipelines=await buildPipelines(device,format,sources);
    generation.target();
    return createRenderer(device,format,generation.context,generation.surface,pipelines,{
      ...options,sources,load,base:generation.canvas,signal:generation.controller.signal
    });
  });
  generation.check();
  generation.renderer=ready;
  return bridge(generation);
}

export async function prepareWebGPU({
  canvas, badge, supported, onUnavailable, search=globalThis.location?.search,
  navigator=globalThis.navigator, load=globalThis.fetch, deadline=5000, workerFactory
}) {
  function report(kind,reason='',detail) {
    if(!badge) return;
    badge.textContent=reason?kind+' · '+reason:kind;
    badge.title=detail || badge.textContent;
  }
  if(new URLSearchParams(search).get('renderer')==='webgl2') {
    report('WebGL2','forced');
    return;
  }
  // Both auto (including no flag) and webgpu request a usable device.
  const generation=new Generation(canvas,report,onUnavailable);
  const timer=setTimeout(()=>generation.retire('GPU timeout'),deadline);
  try {
    return await Promise.race([start(generation,navigator,supported,load,{search,workerFactory}),generation.stopped]);
  } catch(error) {
    const message=String(error?.message||'GPU unavailable').split('\n')[0];
    generation.retire(message.slice(0,70),message);
    generation.shutdown();
    return undefined;
  } finally {
    clearTimeout(timer);
  }
}
