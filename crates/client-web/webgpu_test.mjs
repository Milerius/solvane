import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { setImmediate as flush } from 'node:timers/promises';
import { gpuHost } from './test/gpu_device.mjs';
import { fixture } from './test/fixture.mjs';
import { prepareWebGPU } from './static/js/gpu/webgpu_bridge.js?v=32';

const asset=name=>readFileSync(new URL('../../assets/runtime/'+name+'.glb',import.meta.url));
const shader=name=>readFileSync(new URL('../../assets/shaders_wgsl/'+name+'.wgsl',import.meta.url),'utf8');
const identity=[1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1];

function frame(count=65) {
  const words=new Float32Array(116);
  words.set(identity);
  words.set(identity,16);
  words.set([0,2,4,0,0,0,1,.25,470,0,0,0,1],32);
  words[41]=3;
  words[42]=1;
  words.set([1,.016,1,0,0,1,0,0],108);
  const feet=Float32Array.of(0,0,0,1);
  const n=4+count;
  const transforms=new Float32Array(n*16), surfaces=new Float32Array(n*40);
  for(let i=0;i<n;i++) {
    for(let c=0;c<4;c++) transforms[4*(c*n+i)+c]=1;
    surfaces.set([1,1,1,1,.5,0,0,0,0,0,0,0,i===1?0:-1],40*i);
  }
  const bones=new Float32Array(384);
  for(let i=0;i<24;i++) bones.set(identity,16*i);
  const commands=[
    0,0,3,0,1,3, 26<<16,0,3,1,1,3, 6<<16,0,3,2,1,3,
    15<<16,0,24,3,1,4, 0,0,3,3,1,8, 0,0,4,0,760,16
  ];
  if(count) commands.push(7<<16,0,3,4,count,3);
  return [words,feet,transforms,surfaces,bones,Uint32Array.from(commands)];
}

function stage(bridge) {
  bridge.resize(1440,900);
  bridge.stage(0,asset('valdoria_runtime'));
  bridge.stage(6,asset('dawnbreak_cast_pack'));
  bridge.stage(7,asset('dawnbreak_v2_foliage'));
  bridge.stage(26,asset('hero_aegiswarden'),Array.from({length:3},()=>({width:512,height:512})));
  bridge.stage(52,new Uint8Array(),{width:512,height:512});
}

test('auto selects WebGPU and compiles the complete versioned WGSL bundle before first presentation',async()=>{
  const {boot,calls,badge,surface}=gpuHost();
  const bridge=await prepareWebGPU({...boot,search:'?renderer=auto'});
  assert.ok(bridge,badge.textContent);
  assert.equal(calls.requests,1);
  assert.equal(new Set(calls.urls).size,7);
  assert.ok(calls.urls.every(url=>url.endsWith('.wgsl?v=32')));
  assert.equal(calls.modules.length,6);
  for(const {label,code} of calls.modules) assert.equal(code,shader('common_frame')+'\n'+shader(label));
  assert.equal(calls.stages.filter(p=>p.compute).length,2);
  assert.equal(calls.stages.filter(p=>p.vertex).length,14);
  const crown=calls.stages.find(p=>p.label==='crown_depth').fragment.targets[0];
  assert.equal(crown.writeMask,0,'leaf depth settles before the translucent crown');
  for(const {label,vertex,fragment,depthStencil} of calls.stages.filter(p=>p.vertex)) {
    assert.equal(depthStencil.format,'depth32float');
    if(label.endsWith('_shadow')) {
      if(label==='botanical_shadow') assert.deepEqual(fragment.targets,[]);
      else assert.equal(fragment,undefined);
    }
    if(label==='cast') assert.deepEqual(vertex.buffers.map(v=>v.attributes[0].shaderLocation),[0,1,2,4]);
    if(label==='sky') assert.equal(fragment.targets[0].blend.color.srcFactor,'dst-alpha');
  }
  stage(bridge);
  assert.ok(!surface.attached);
  bridge.submit(...frame());
  assert.equal(badge.textContent,'WebGPU');
  assert.equal(surface.attached,true);
  assert.equal(calls.submit,1);
  assert.deepEqual(calls.passes,['Visibility and particles','Shadows','Opaque','Water, FX and sky']);
  assert.deepEqual(calls.copies,[['Opaque color and height','Resolved bed'],['Opaque color and height','Canvas']]);
  assert.equal(calls.attachments[3].depthStencilAttachment.depthLoadOp,'load');
  assert.equal(calls.attachments[3].colorAttachments[0].loadOp,'load');
  assert.deepEqual(calls.dispatches,[['cull',2],['step_particles',16]]);
  assert.deepEqual(calls.clears.map(([,offset,size])=>[offset,size]),[[4,4]]);
  assert.deepEqual(calls.draws.map(a=>a[0]),[
    'world_shadow','hero_shadow','cast_shadow','botanical_shadow','world','hero','cast','botanical',
    'water','cascade','fx','sky'
  ]);
  assert.equal(calls.draws[7][1],'indirect');
  assert.deepEqual(calls.draws.at(-2),['fx',4,760,0,0]);
  assert.deepEqual(calls.draws.at(-1),['sky',3]);
  assert.deepEqual(calls.images.map(([,format])=>format),['rgba8unorm-srgb','rgba8unorm','rgba8unorm','rgba8unorm']);
  const bound=label=>calls.bindings.flatMap(group=>group.entries.filter(e=>e.resource.buffer?.label===label));
  assert.ok(bound('FrameUniforms').every(e=>e.binding===0 && e.resource.size===464));
  assert.ok(bound('Player').some(e=>e.binding===1 && e.resource.size===16));
  assert.ok(bound('Storage 0').some(e=>e.binding===0 && e.resource.size===69*64));
  assert.ok(bound('Storage 5').some(e=>e.binding===5 && e.resource.size===69*160));
  assert.deepEqual(new Set(bound('Storage 3').map(e=>e.binding)),new Set([3,6]));
  assert.deepEqual(new Set(bound('Visible').map(e=>e.binding)),new Set([4,7]));
  assert.ok(bound('Candidates').some(e=>e.binding===4 && e.resource.size===65*4));
  bridge.shutdown();
});

test('clouds stay behind waterfalls, and a cleared crown lands over the sky and still casts',async()=>{
  const {boot,calls}=gpuHost();
  const bridge=await prepareWebGPU(boot);
  stage(bridge);
  const views=frame(4), quad=[0,6];
  views[2][3*16]=500; // Even a very distant waterfall stays in front of the banks.
  views[5]=Uint32Array.of(
    0,...quad,0,1,34,
    0,...quad,3,1,8,
    15<<16,0,30,1,1,8,
    15<<16,0,30,2,1,8);
  bridge.submit(...views);
  const order=calls.draws.map(([name,,,,,start])=>[name,start]).filter(([name])=>/crown|cascade|sky|shadow/.test(name));
  assert.deepEqual(order,[['world_shadow',0],['cascade',1],['cascade',2],['cascade',3],
    ['sky',undefined],['crown_depth',0],['crown',0]]);
});

test('weather draws address only their own live slots and clear on a quiet frame',async()=>{
  const {boot,calls,badge}=gpuHost();
  const bridge=await prepareWebGPU(boot);
  stage(bridge);
  const args=frame(0);
  for(const [code,start,count] of [[1,760,192],[0,952,44],[0,0,0]]) {
    args[0][41]=code;
    args[0][43]=Number(start===952);
    args[5]=count?Uint32Array.of(0,0,4,start,count,16):new Uint32Array();
    assert.ok(bridge.submit(...args),badge.title);
  }
  assert.deepEqual(calls.draws.filter(([name])=>name==='fx'),[['fx',4,192,0,760],['fx',4,44,0,952]]);
  assert.equal(calls.dispatches.length,3);
  args[5]=Uint32Array.of(0,0,4,952,45,16);
  assert.equal(bridge.submit(...args),false);
  assert.match(badge.title,/particle range/);
  bridge.shutdown();
});

test('WebGPU preference handles zero size, uniform ring rotation, cull boundaries and replaced attachments',async()=>{
  const {boot,calls,badge,surface}=gpuHost();
  const bridge=await prepareWebGPU({...boot,search:'?renderer=webgpu'});
  assert.ok(bridge,badge.textContent);
  bridge.resize(0,0);
  assert.equal(calls.configured,0);
  assert.equal(bridge.submit(...frame()),true);
  assert.ok(!surface.attached);
  assert.equal(calls.submit,0);
  stage(bridge);
  for(const n of [0,1,63,64,65,256,1]) bridge.submit(...frame(n));
  assert.deepEqual(calls.dispatches.filter(d=>d[0]==='cull').map(d=>d[1]),[1,1,1,2,4,1]);
  assert.deepEqual(calls.writes.filter(w=>w[0]==='FrameUniforms').map(w=>w[1]),[512,1024,0,512,1024,0,512]);
  const allocations=calls.textures.length;
  bridge.resize(1440,900);
  assert.equal(calls.textures.length,allocations);
  bridge.resize(900,600);
  bridge.submit(...frame());
  assert.equal(calls.configured,2);
  assert.deepEqual([surface.width,surface.height],[900,600]);
  assert.equal(calls.textures.filter(t=>t.retired).length,3);
  bridge.shutdown();
  await flush();
  assert.equal(calls.destroyed,1);
  assert.equal(surface.attached,false);
  assert.doesNotMatch(badge.textContent,/device lost/);
});

test('forced WebGL2 bypasses adapter and shader loading even if WebGPU exists',async()=>{
  const {boot,calls,badge}=gpuHost();
  assert.equal(await prepareWebGPU({...boot,search:'?dev=1&renderer=webgl2'}),undefined);
  assert.equal(calls.requests,0);
  assert.equal(calls.urls.length,0);
  assert.equal(badge.textContent,'WebGL2 · forced');
});

test('F3 reveals the active surface and its live fallback reason without moving input focus',async()=>{
  const {get,app,game,hud,env}=await fixture();
  get('char-modal').close();
  env.document.body.dataset.screen='world';
  app.worldKeys(game,{},assert.fail,assert.fail,assert.fail,hud);
  const press=()=>env.window.onkeydown({code:'F3',key:'F3',target:env.document.body,
    preventDefault(){},stopImmediatePropagation(){}});
  const panel=get('net-crowd'), badge=get('renderer-badge');
  const {boot,lost}=gpuHost();
  const original=Object.assign(get('world-canvas'),boot.canvas);
  original.setPointerCapture(7);
  const bridge=await prepareWebGPU({...boot,badge,canvas:original});
  stage(bridge);
  bridge.submit(...frame());
  assert.ok(panel.hidden);
  press();
  assert.equal(panel.hidden,false);
  assert.ok(panel.textContent.includes('WebGPU'));
  lost.resolve({reason:'unknown'});
  await flush();
  bridge.shutdown();
  assert.ok(panel.textContent.includes('WebGL2 · device lost'));
  assert.equal(get('world-canvas'),original);
  assert.equal(original.captured,7);
  press();
  assert.equal(panel.hidden,true);
});

test('all unsuccessful probes leave the original canvas attached and report WebGL2',async()=>{
  for(const options of [
    {missingGPU:true},{adapter:null},{software:true},{rejectDevice:true},{noContext:true},
    {limits:{maxComputeWorkgroupSizeX:63}},{limits:{maxBindGroups:2}},
    {missing:'hero.wgsl'},{compileError:'world'},{failPipeline:'hero_shadow'},
    {failPipeline:'cull'},{validation:{message:'layout mismatch'}}
  ]) {
    const {boot,badge,calls,surface}=gpuHost(options);
    if(options.missingGPU) boot.navigator={};
    const fallback=await prepareWebGPU({...boot,search:'?renderer=webgpu'});
    assert.equal(fallback,undefined,JSON.stringify(options));
    assert.match(badge.textContent,/^WebGL2 · .+/);
    assert.ok(!surface.attached);
    assert.equal(calls.submit,0);
    if(options.compileError || options.failPipeline || options.validation || options.missing) assert.equal(calls.destroyed,1);
  }
});

test('late devices and adapter rejections cannot reactivate a retired generation',async()=>{
  const deferred=Promise.withResolvers();
  const {boot,badge,calls,device}=gpuHost({device:deferred.promise});
  assert.equal(await prepareWebGPU({...boot,deadline:0}),undefined);
  deferred.resolve(device);
  await flush();
  assert.match(badge.textContent,/WebGL2 · GPU timeout/);
  assert.equal(calls.destroyed,1);
  assert.equal(calls.modules.length,0);
  const rejected=gpuHost();
  rejected.boot.navigator.gpu.requestAdapter=async()=>{throw Error('Rejected adapter')};
  assert.equal(await prepareWebGPU(rejected.boot),undefined);
  assert.match(rejected.badge.textContent,/WebGL2 · Rejected adapter/);
});

test('device loss and uncaptured errors stop all submissions until GL has repainted',async()=>{
  for(const failure of ['device lost','GPU error','GPU submit failed']) {
    const options={};
    const {boot,calls,badge,lost,listeners,surface}=gpuHost(options);
    const bridge=await prepareWebGPU(boot);
    stage(bridge);
    bridge.submit(...frame());
    if(failure==='device lost') lost.resolve({reason:'unknown'});
    else if(failure==='GPU error') listeners.uncapturederror({preventDefault(){}});
    else options.failSubmit=true;
    await flush();
    // Rust can repaint the same frame without a JS exception or another tick.
    assert.equal(bridge.submit(...frame()),false);
    assert.equal(badge.textContent,'WebGL2 · '+failure);
    assert.ok(surface.attached);
    bridge.shutdown();
    assert.equal(surface.attached,false);
    assert.equal(calls.submit,1);
    assert.equal(calls.destroyed,1);
  }
});

test('malformed draw ranges, camera, palette and singular matrices stop before encoding',async()=>{
  for(const mutate of [
    a=>a[0][39]=0,a=>a[1][0]=NaN,a=>a[2][0]=0,a=>a[3][12]=24,
    a=>a[5][4]=500,a=>a[5][2]=0xffff_ffff,a=>a[5]=new Uint32Array(5)
  ]) {
    const {boot,calls}=gpuHost();
    const bridge=await prepareWebGPU(boot);
    stage(bridge);
    const args=frame();
    mutate(args);
    assert.equal(bridge.submit(...args),false);
    assert.equal(calls.submit,0);
    bridge.shutdown();
  }
});

test('loss during compilation cancels publication and ignores late pipeline results',async()=>{
  const {boot,device,badge,lost,surface,calls}=gpuHost();
  const waiting=Promise.withResolvers(), finish=Promise.withResolvers();
  const compile=device.createRenderPipelineAsync;
  device.createRenderPipelineAsync=async desc=>{
    if(desc.label==='world') {
      waiting.resolve();
      await finish.promise;
    }
    return compile(desc);
  };
  const booted=prepareWebGPU(boot);
  await waiting.promise;
  lost.resolve({reason:'unknown'});
  assert.equal(await booted,undefined);
  finish.resolve();
  await flush();
  assert.equal(calls.destroyed,1);
  assert.equal(calls.submit,0);
  assert.equal(surface.attached,undefined);
  assert.equal(badge.textContent,'WebGL2 · device lost');
});

test('mipmaps keep original PNG channels and discard pending work on eviction and loss',async t=>{
  const previous=globalThis.createImageBitmap;
  t.after(()=>{
    if(previous) globalThis.createImageBitmap=previous;
    else delete globalThis.createImageBitmap;
  });
  const pending=[];
  let closed=0;
  globalThis.createImageBitmap=(source,options)=>{
    const {resizeWidth:width,resizeHeight:height,premultiplyAlpha,colorSpaceConversion}=options;
    assert.equal(premultiplyAlpha,'none');
    assert.equal(colorSpaceConversion,'none');
    const job=Promise.withResolvers();
    pending.push(()=>job.resolve({width,height,close(){closed++}}));
    return job.promise;
  };
  const {boot,calls,lost}=gpuHost();
  const bridge=await prepareWebGPU(boot);
  stage(bridge);
  assert.equal(calls.images.length,4);
  assert.equal(pending.length,12);
  bridge.submit(...frame());
  const views=()=>calls.bindings.flatMap(g=>g.entries)
    .filter(e=>e.binding===7 && e.resource.texture?.size[0]===512);
  assert.equal(views().at(-1).resource.mipLevelCount,1);
  bridge.evict(52);
  for(const resolve of pending.splice(0)) resolve();
  await flush();
  assert.equal(closed,12);
  assert.equal(calls.images.length,13);
  assert.deepEqual(calls.images.slice(4).map(([, ,mip])=>mip),[1,2,3,1,2,3,1,2,3]);
  bridge.submit(...frame());
  assert.equal(views().at(-1).resource.texture.mipLevelCount,4);
  assert.equal(views().at(-1).resource.mipLevelCount,undefined);
  bridge.stage(52,new Uint8Array(),{width:512,height:512});
  lost.resolve({reason:'destroyed'});
  await flush();
  for(const resolve of pending) resolve();
  await flush();
  assert.equal(closed,15);
  assert.equal(calls.images.length,14);
  bridge.shutdown();
});

test('the exact 393216-byte storage floor accommodates 256 independent 24-bone palettes',async()=>{
  const size=256*24*64;
  const {boot,calls,badge}=gpuHost({limits:{maxStorageBufferBindingSize:size}});
  const bridge=await prepareWebGPU(boot);
  stage(bridge);
  const args=frame(0);
  args[4]=new Float32Array(size/4);
  for(let offset=0;offset<args[4].length;offset+=16) args[4].set(identity,offset);
  args[3][40+12]=255*24;
  assert.equal(bridge.submit(...args),true,badge.title);
  const {resource}=calls.bindings.flatMap(g=>g.entries).find(e=>e.resource.buffer?.label==='Storage 2');
  assert.equal(resource.size,size);
  assert.equal(resource.buffer.size,size);
  args[4]=new Float32Array(257*24*16);
  assert.equal(bridge.submit(...args),false);
  assert.equal(calls.submit,1);
  assert.match(badge.title,/storage limit/);
  bridge.shutdown();
});

test('neighboring foliage batches keep separate argument counters, outputs and logical ID counts',async()=>{
  const {boot,calls,badge}=gpuHost();
  const bridge=await prepareWebGPU(boot);
  stage(bridge);
  const args=frame(129);
  const commands=[...args[5]];
  commands[commands.length-2]=64;
  commands.push(7<<16,0,3,68,65,3);
  args[5]=Uint32Array.from(commands);
  for(let i=0;i<2;i++) assert.equal(bridge.submit(...args),true,badge.title);
  assert.deepEqual(calls.dispatches.filter(d=>d[0]==='cull').map(d=>d[1]),[1,2,1,2]);
  assert.equal(calls.clears.length,4);
  const [a,b,c,d]=calls.clears.map(([buffer])=>buffer);
  assert.notEqual(a,b);
  assert.equal(a,c);
  assert.equal(b,d);
  const visible=calls.bindings.flatMap(g=>g.entries).filter(e=>e.binding===7 && e.resource.buffer);
  assert.deepEqual(visible.map(e=>e.resource.size),[64*4,65*4]);
  assert.notEqual(visible[0].resource.buffer,visible[1].resource.buffer);
  bridge.shutdown();
});
