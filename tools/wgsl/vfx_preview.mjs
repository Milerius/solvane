// Run after just wasm-build. Install webgpu and pngjs in target/tools or
// point VFX_TOOLS at an isolated npm prefix. No HTML surface is needed.
import assert from 'node:assert/strict';
import { readFile, mkdir, writeFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { resolve, join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { stage } from './vfx_stage.mjs';
import { sheet } from './vfx_sheet.mjs';

const require=createRequire(resolve(process.env.VFX_TOOLS??'target/tools','package.json'));
const {create,globals}=await import(pathToFileURL(require.resolve('webgpu')));
const {PNG}=require('pngjs');
Object.assign(globalThis,globals);
const base=new URL('../../dist/',import.meta.url);
const {buildPipelines,fetchShaders}=await import(new URL('js/gpu/pipelines.js',base));
const {createRenderer}=await import(new URL('js/gpu/passes.js',base));
const folder=resolve('target/vfx');
const quick=process.argv.includes('--quick');
const swapSizes=process.argv.includes('--swap-sizes');
const verifyOnly=swapSizes || process.argv.includes('--verify-only');
assert.ok(!(quick && swapSizes),'choose either 720p or the alternate full resolutions');
async function load(path) {
  const name=path.slice(1).split('?')[0];
  const file=quick && name.endsWith('.wgsl')?new URL('../'+name,base):new URL(name,base);
  return new Response(await readFile(file));
}

// Dawn's Node binding has no ImageBitmap bridge. Upload the decoded PNG
// pixels unchanged and grant readback only to the attachments under test.
function instrument(native) {
  const textures=new Map();
  const proxy=(source,overrides)=>new Proxy(source,{get(target,key) {
    if(Object.hasOwn(overrides,key)) return overrides[key];
    const prop=target[key];
    return typeof prop==='function'?prop.bind(target):prop;
  }});
  const queue=proxy(native.queue,{
    copyExternalImageToTexture({source},dest,size) {
      native.queue.writeTexture({texture:dest.texture},source.data,{bytesPerRow:4*source.width},size);
    }
  });
  const device=proxy(native,{queue,createTexture(desc) {
    if(!['H1 composited radiance','Shafts / bloom up','Scene depth','Reverse eye depth'].includes(desc.label))
      return native.createTexture(desc);
    const texture=native.createTexture({...desc,usage:desc.usage|GPUTextureUsage.COPY_SRC});
    textures.set(desc.label,texture);
    return texture;
  }});
  const canvas={},context={
    configure({usage,format,viewFormats}) {
      textures.get('final')?.destroy();
      const size=[canvas.width,canvas.height];
      const texture=native.createTexture({usage:usage|GPUTextureUsage.COPY_SRC,format,viewFormats,size});
      textures.set('final',texture);
    },
    getCurrentTexture:()=>textures.get('final')
  };
  return {device,textures,context,canvas};
}

async function download(device,texture) {
  const {width,height,format}=texture;
  const bytesPerRow=width*(format==='rgba16float'?8:4);
  assert.equal(bytesPerRow%256,0);
  const buffer=device.createBuffer({size:bytesPerRow*height,usage:GPUBufferUsage.COPY_DST|GPUBufferUsage.MAP_READ});
  try {
    const encoder=device.createCommandEncoder();
    encoder.copyTextureToBuffer({texture},{buffer,bytesPerRow},[width,height]);
    device.queue.submit([encoder.finish()]);
    await buffer.mapAsync(GPUMapMode.READ);
    return buffer.getMappedRange().slice(0);
  } finally { buffer.destroy(); }
}

function photograph(raw,[width,height]) {
  const stride=height*4, crop=(width-height)*2;
  const rgba=Buffer.from(raw),data=Buffer.alloc(height*stride);
  for(let y=0;y<height;y++) {
    const first=y*width*4+crop;
    rgba.copy(data,y*stride,first,first+stride);
  }
  for(let i=3;i<data.length;i+=4) data[i]=255;
  return {width:height,height,data};
}

const half=Float32Array.from({length:65536},(_,n)=>{
  const e=(n>>10)&31, m=n&1023;
  return (n>=32768?-1:1)*(e===31?NaN:e===0?m*2**-24:(1+m/1024)*2**(e-15));
});
function luma(data) {
  const words=new Uint16Array(data);
  const out=new Float32Array(words.length/4);
  for(let i=0,j=0;i<words.length;i+=4,j++) {
    out[j]=half[words[i]]*.2126+half[words[i+1]]*.7152+half[words[i+2]]*.0722;
  }
  return out;
}

function difference(before,after,stride) {
  let peak=0,affected=0,total=0;
  for(let i=0;i<after.length;i+=stride) {
    let d=Math.abs(after[i]-before[i]);
    if(stride===4) d=Math.max(d,Math.abs(after[i+1]-before[i+1]),Math.abs(after[i+2]-before[i+2]));
    peak=Math.max(peak,d);
    affected+=Number(d>(stride===4?12:.01));
    total+=d;
  }
  assert.ok(Number.isFinite(peak));
  return {peak:Number(peak.toFixed(3)),affected,total:Number(total.toFixed(1))};
}

// Two independent 4K resolves can round a few shaded pixels differently.
// Allow at most one code value on 20 pixels per megapixel. Depth and the
// isolated pulse below are compared exactly.
function sameScene(label,before,after) {
  const delta=difference(before,after,4);
  console.log(' ',label,delta);
  assert.ok(delta.peak<=1 && delta.total<=before.length/4*2e-5,label);
}

const hit=(tag,t=.24,x=0,z=0,dx=1,dz=.24)=>[x,0,z,t,dx,0,dz,tag];
const plates={
  solar:hit(16|4<<9,.20),
  gale:hit(48,.25),
  root:hit(64,.32),
  tide:hit(32|1<<9,.31),
  guard:hit(3,.25),
  heal:hit(4,.21),
  backstab:hit(2|128,.13),
  blink:[...hit(8,.46,-1,0),...hit(5,.06)]
};

// Test the world-space footprint before the post-process can bleed light
// onto a neighbour. The overhead camera projects one metre to h / span.
function footprint(clean,marked,w,h,span) {
  const scale=span/h*(6-.097)/6;
  let radius=0;
  for(let i=0;i<clean.length;i++) {
    if(Math.abs(clean[i]-marked[i])<=.01) continue;
    const dx=i%w+.5-w/2,dy=Math.floor(i/w)+.5-h/2;
    radius=Math.max(radius,Math.hypot(dx,dy)*scale);
  }
  assert.ok(radius>.35 && radius<.49,'sigil outer radius '+radius);
  return radius.toFixed(3);
}

async function probe(capture,hdr,original,[w,h],cinema) {
  const buried=hit(16|128);
  buried[1]=-6;
  sameScene('Buried contact',original,await capture(null,buried));
  sameScene('Expired contact',original,await capture(null,hit(3,1)));
  const top={actor:false,yaw:0,pitch:Math.PI/2,span:3.3,height:0};
  async function floor(rows) {
    const image=await capture(null,rows,top);
    if(cinema) return hdr('H1 composited radiance');
    return Float32Array.from({length:h*h},(_,i)=>image[4*i]+image[4*i+1]+image[4*i+2]);
  }
  const clean=await floor([]);
  const radii=[];
  for(const tag of [16,32,48,64]) {
    const marked=await floor(hit(9|tag));
    radii.push(footprint(clean,marked,cinema?w:h,h,top.span));
  }
  console.log('  Ground flash radii (m)',radii.join(', '));
  // Isolate the sigil on the unobstructed floor. Compare every sample
  // before the bloom chain at two different ages on the pulse plateau.
  const apex=await floor(hit(4096|16,.16));
  for(const tint of [16,32,48,64]) {
    const marked=tint===16?apex:await floor(hit(4096|tint,.16));
    const held=await floor(hit(4096|tint,.28));
    assert.ok(marked.every((v,i)=>v===held[i]),'reduced motion is rotating or expanding');
    assert.ok(difference(clean,marked,1).affected>h*h*.001,'missing reduced motion sigil');
    if(tint!==16) assert.ok(difference(apex,marked,1).affected>h*h*.001,'lost elemental sigil');
  }
  const rise=difference(clean,await floor(hit(4096|16,0)),1);
  const fall=difference(clean,await floor(hit(4096|16,.82)),1);
  const peak=difference(clean,apex,1);
  assert.ok(peak.total>rise.total && peak.total>fall.total && peak.affected>h*h*.001);
  for(const flag of [128,256]) {
    const marked=await floor(hit(4096|16|flag));
    assert.ok(difference(apex,marked,1).affected>h*h*.0002,'missing calm accent '+flag);
  }
  const forward=await floor(hit(4096|6,.2,0,0,1,0));
  const backward=await floor(hit(4096|6,.2,0,0,-1,0));
  assert.ok(difference(forward,backward,1).affected>h*h*.0002,'missing direction on calm sigil');
  console.log('  Four fixed sigils at phases 0.16 and 0.28, distinct guard, heavy and direction marks');
  const fight={span:8.8,yaw:-.61,pitch:.85,height:.44};
  const shots=[];
  const range={actor:false,span:3.1,yaw:.13,pitch:.42,height:1.41};
  const background=await capture(null,[],range);
  for(const [name,tag] of [['solar',16],['gale',48],['root',64],['tide',32]]) {
    const shot=await capture(name+'-flight',[-2,.95,0,.54,2,.8,0,tag|14],range);
    for(const different of [background,...shots]) {
      assert.ok(difference(different,shot,4).affected>h*h*.001,'indistinct '+name+' flight');
    }
    shots.push(shot);
  }
  const test=await capture(null,[],fight);
  const field={
    cross:[[0,0],[1,0],[-1,0],[0,1],[0,-1]].flatMap(([x,z])=>hit(9|32,.2,x,z)),
    status:[10,11,12,13].flatMap((kind,i)=>hit(kind,.25,i%2*2-1,i<2?-1:1)),
    push:hit(6,.37),pull:hit(6,.37,0,0,-1,-.24),
    absorbed:hit(256|16|128,.23),
    projectile:[-1,.95,0,.54,1,.8,0,14|48],
    capacity:Array.from({length:64},(_,i)=>hit(16*(i%4+1)|(i===0?256:0),.32,i%8-4,(i>>3)-4)).flat()
  };
  let push;
  for(const [name,rows] of Object.entries(field)) {
    const image=await capture(name,rows,fight);
    const diff=difference(test,image,4);
    assert.ok(diff.affected>h*h*.00015 && diff.peak>36,name+' absent at gameplay distance');
    if(name==='push') push=image;
    if(name==='pull') assert.ok(difference(push,image,4).affected>h*h*.002,'unsigned displacement');
  }
  sameScene('After clearing 64 rows',test,await capture(null,[],fight));
  console.log('  PASS occlusion, fade, stable pulse, signed displacement, cross, ticks, absorption, projectile, 64 to 0');
}

async function photographStage({device,renderer,textures,errors}) {
  const scene=stage(renderer,PNG);
  // Keep the dynamic scaler at its initial 1:1 ratio across CPU readbacks.
  globalThis.document={hidden:true};
  for(const preset of ['low','cinema4k']) {
    const cinema=preset==='cinema4k';
    const size=quick?[1280,720]:cinema!==swapSizes?[3840,2160]:[1920,1080];
    assert.ok(await renderer.setQuality(preset),renderer.graphics().reason);
    renderer.resize(...size);
    const capture=async (name,rows,options)=>{
      const packet=scene(options);
      assert.ok(renderer.submit(...packet,Float32Array.from(rows)));
      await device.queue.onSubmittedWorkDone();
      const stats=renderer.graphics();
      assert.equal(stats.mode,preset,stats.reason);
      assert.deepEqual(stats.size,size);
      assert.equal(stats.scale,1);
      assert.deepEqual(errors,[]);
      const raw=await download(device,textures.get('final'));
      const photo=photograph(raw,size);
      if(name && !verifyOnly) {
        await writeFile(join(folder,preset+'-'+name+'.png'),PNG.sync.write(photo,{deflateLevel:3}));
      }
      return photo.data;
    };
    console.log(preset,size.join('x'));
    const original=await capture('clean',[]);
    const depth=()=>download(device,textures.get(cinema?'Reverse eye depth':'Scene depth'));
    const hdr=async key=>luma(await download(device,textures.get(key)));
    const geometry=await depth();
    const reference=cinema?await hdr('H1 composited radiance'):null;
    const bloom=cinema?await hdr('Shafts / bloom up'):null;
    for(const [name,rows] of Object.entries(plates)) {
      const image=await capture(name,rows);
      const delta=difference(original,image,4);
      console.log(' ',name,delta);
      assert.ok(delta.affected>size[1]**2*.001 && delta.peak>=48);
      if(name==='solar') {
        assert.ok(Buffer.from(geometry).equals(Buffer.from(await depth())),'spells changed scene depth');
        if(cinema) {
          const energy=difference(reference,await hdr('H1 composited radiance'),1);
          const spread=difference(bloom,await hdr('Shafts / bloom up'),1);
          console.log('  Solar HDR luminance delta',energy,'bloom delta',spread);
          assert.ok(energy.peak>1.5 && spread.peak>0 && spread.affected>0);
        }
      }
    }
    await probe(capture,hdr,original,size,cinema);
    console.log(' ',preset,'uncaptured errors',errors.length);
  }
}

async function verify(gpu,check) {
  const adapter=await gpu.requestAdapter({powerPreference:'high-performance'});
  assert.ok(adapter,'Dawn Metal adapter unavailable');
  console.log('Dawn Metal',adapter.info.architecture,adapter.info.vendor,adapter.info.description);
  const native=await adapter.requestDevice();
  const errors=[];
  native.addEventListener('uncapturederror',event=>errors.push(event.error.message));
  const {device,canvas,context,textures}=instrument(native);
  native.pushErrorScope('validation');
  const controller=new AbortController();
  const signal=controller.signal;
  let renderer;
  try {
    const sources=await fetchShaders(load,signal);
    const format='rgba8unorm';
    const pipelines=await buildPipelines(device,format,sources);
    const env={base:{},signal,sources,load,search:'?quality=low'};
    renderer=createRenderer(device,format,context,canvas,pipelines,env);
    await check({device,renderer,env,textures,errors});
    const error=await native.popErrorScope();
    if(error) errors.push(error.message);
    assert.deepEqual(errors,[]);
    console.log('PASS Dawn Metal | 0 WebGPU validation errors');
  } finally {
    controller.abort();
    renderer?.retire();
    textures.get('final')?.destroy();
    native.destroy();
  }
}

await mkdir(folder,{recursive:true});
async function main() {
  const gpu=create(['backend=metal']);
  if(process.argv.includes('--replay')) {
    assert.ok(!quick && !swapSizes,'battle replay uses the published Low and Cinema resolutions');
    const {verifyBattle}=await import('./vfx_replay.mjs');
    await verifyBattle(check=>verify(gpu,check),{PNG,download,difference,sameScene});
  } else {
    await verify(gpu,photographStage);
    if(!quick && !verifyOnly) sheet(folder,'assets/runtime/textures/wave36_vfx_preview.png');
  }
}
await main();
