import { fetchCinema } from './cinema_sources.js?v=32';
import { buildCinema } from './cinema_pipelines.js?v=32';
import { TexturePool, fetchAgx, lighting, targets } from './cinema_targets.js?v=32';
import { CinemaCamera, reverseFrame, lensGain, shotDistance } from './cinema_camera.js?v=32';
import { CinemaScene } from './cinema_scene.js?v=32';
import { CinemaPasses } from './cinema_passes.js?v=32';
import { gpuTimer, outputExtent, resolutionGuard, sceneExtent } from './quality.js?v=32';
import { createStream, primeStream } from './pbr_stream.js?v=32';
import { guardFrame } from './cinema_errors.js?v=32';

const same=(a,b)=>a?.[0]===b[0] && a[1]===b[1];

export async function prepareCinema(env,mode,signal,prewarm=true) {
  const {device,format,sources,load}=env;
  const cinema=mode==='cinema4k', limits=device.limits;
  if(limits.maxUniformBufferBindingSize<640 || limits.maxStorageBuffersPerShaderStage<6 ||
    limits.maxColorAttachments<2 || limits.maxSampledTexturesPerShaderStage<12 ||
    limits.maxTextureArrayLayers<(cinema?3:2) || limits.maxStorageBufferBindingSize<1048576 ||
    !['bgra8unorm','rgba8unorm'].includes(format)) throw Error('Cinema capability floor');
  const warm=prewarm?primeStream(device,env,signal):undefined;
  try {
    const [shaders,lut]=await Promise.all([fetchCinema(sources,load,signal),fetchAgx(load,signal)]);
    signal.throwIfAborted();
    const programs=await buildCinema(device,format,shaders,cinema);
    signal.throwIfAborted();
    // Allocate attachments only at the frame boundary after releasing the old preset.
    return new Cinema(env,mode,programs,lut,warm);
  } catch(error) {
    if(!signal.aborted) warm?.discard();
    throw error;
  }
}

class Cinema {
  frame=new Float32Array(120);
  guard=resolutionGuard();

  constructor(env,mode,programs,lut,warm) {
    this.env=env;
    this.mode=mode;
    this.cinema=mode==='cinema4k';
    this.programs=programs;
    this.lut=lut;
    this.warm=warm;
    this.resolution=Math.min(2048,env.device.limits.maxTextureDimension2D);
  }
  // Transfer ownership only at the frame boundary. A superseded or failed
  // pipeline build leaves the old worker, resident maps and puddles intact.
  adopt(active) {
    if(active.failed || this.warm) return;
    this.rain=active.scene?.camera.rain;
    if(!active.stream || active.stream.disabled) return;
    this.stream=active.stream;
    active.stream=null;
  }
  init() {
    guardFrame(this,()=>this.allocate());
  }
  allocate() {
    const {env,cinema,resolution,programs}=this;
    const {data,device}=env;
    const pool=this.fixed=new TexturePool(device);
    const light=lighting(pool,cinema,resolution,this.lut);
    this.lut=null;
    this.variable=new TexturePool(device);
    const camera=new CinemaCamera(cinema,resolution);
    if(this.rain) camera.rain=this.rain;
    const scene=this.scene=new CinemaScene(device,data,camera);
    if(this.stream) this.stream.preset(cinema);
    const stream=this.stream??=createStream(device,cinema,env,this.warm);
    this.warm=null;
    const timer=this.timer=gpuTimer(device);
    this.passes=new CinemaPasses({...env,light,scene,stream,timer,programs,cinema});
  }

  resize(w,h) {
    this.drawable=w>0 && h>0;
    this.input=[w,h];
    if(!this.drawable) this.stream?.cancel();
  }

  extent(now) {
    const {base,device,canvas,context,format}=this.env;
    const css=base.clientWidth && base.clientHeight;
    const dpr=css?globalThis.devicePixelRatio:1;
    const output=outputExtent(css?base.clientWidth:this.input[0],css?base.clientHeight:this.input[1],
      dpr,device.limits.maxTextureDimension2D);
    const interval=now-this.last;
    const cut=!same(this.output,output);
    // Without timestamp queries, do not count a single 60 Hz presentation wait as a miss.
    const ms=this.timer?this.timer.take():(interval>=14 && interval<18?13.5:interval);
    const scale=this.guard.sample(ms,cut || globalThis.document?.hidden || interval>250);
    this.last=now;
    const size=sceneExtent(output,scale);
    if(cut) {
      this.output=output;
      [canvas.width,canvas.height]=output;
      context.configure({device,format,alphaMode:'opaque',viewFormats:[format+'-srgb'],
        usage:GPUTextureUsage.RENDER_ATTACHMENT|GPUTextureUsage.COPY_DST});
    }
    const rebuild=!same(this.t?.size,size);
    if(rebuild) {
      if(this.t) this.stream.cancel();
      this.variable.dispose();
      this.t=targets(this.variable,size,this.cinema,this.resolution);
    }
    return {size,output,now,step:this.guard.step,cut:cut || rebuild,over:ms>16.6};
  }

  submit(...args) {
    if(this.failed) throw this.failed;
    if(!this.drawable) return false;
    return guardFrame(this,()=>this.render(...args));
  }
  render(words,feet,models,surfaces,bones,commands) {
    const {data,lists,device,context,format}=this.env;
    const f=reverseFrame(words,this.frame);
    const n=data.upload(f,feet,models,surfaces,bones,commands);
    lists.batches(commands,models,n,f);
    const now=performance.now();
    const options=this.extent(now);
    options.snapshot=this.env.snapshot;
    options.gain=this.cinema?lensGain(f):0;
    options.distance=shotDistance(f,this.env.arrival,feet);
    const state=this.scene.prepare(f,feet,models,surfaces,n,lists,options);
    const encoder=device.createCommandEncoder({label:'Sun-Ink '+this.mode});
    this.stream.tick(encoder,state.density,now,this.t.budget,options.over);
    this.passes.refresh(this.t);
    const view=context.getCurrentTexture().createView({format:format+'-srgb'});
    this.passes.draw(encoder,f,state,view);
    device.queue.submit([encoder.finish()]);
    this.stream.submitted();
    this.timer?.submitted();
    return true;
  }
  stats() {
    return {mode:this.mode,output:this.output,size:this.t?.size,scale:this.guard.scale,ms:this.guard.ema,
      gpu:!!this.timer,step:this.guard.step,stream:this.stream?.stats(),budget:this.t?.budget,
      scratch:this.t?.scratch,shadows:this.scene?.camera.count};
  }
  dispose() {
    this.warm?.discard();
    this.stream?.dispose();
    this.timer?.dispose();
    this.scene?.dispose();
    this.variable?.dispose();
    this.fixed?.dispose();
  }
}
