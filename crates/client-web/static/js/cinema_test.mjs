import { test } from 'node:test';
import assert from 'node:assert/strict';
import { setImmediate as flush } from 'node:timers/promises';
import { gpuHost } from '../../test/gpu_device.mjs';
import { frame, stage } from '../../test/gpu_frame.mjs';
import { prepareWebGPU } from './gpu/webgpu_bridge.js?v=32';
import { selectedQuality, persistQuality, outputExtent, sceneExtent, resolutionGuard } from './gpu/quality.js?v=32';
import { reverseFrame, CinemaCamera, Rain, solar, lensGain, shotDistance } from './gpu/cinema_camera.js?v=32';
import { CinemaPasses } from './gpu/cinema_passes.js?v=32';

function stalled() {
  const events=[];
  return {events,postMessage:m=>events.push(m.type),terminate:()=>events.push('terminate')};
}
function sceneFrame() {
  const views=frame(65);
  views[3][6]=8;
  views[5]=Uint32Array.of(...views[5],0,0,3,2,1,34,15<<16,0,30,3,1,8);
  return views;
}
async function host(t,options={}) {
  const h=gpuHost(options),worker=stalled();
  const bridge=await prepareWebGPU({...h.boot,search:options.search,workerFactory:()=>worker});
  assert.ok(bridge,h.badge.title);
  t.after(()=>bridge.shutdown());
  stage(bridge);
  return {...h,bridge,worker};
}
function submit(bridge,args,mode) {
  assert.ok(bridge.submit(...args));
  const stats=bridge.graphics();
  assert.equal(stats.reason,'');
  assert.equal(stats.mode,mode,stats.reason);
  return stats;
}
function reset(calls) {
  for(const name of ['passes','draws','dispatches','copies','attachments']) calls[name].length=0;
}

test('Cinema renders immutable H0, reverse depth, a full HDR frame graph and two lens layers',async t=>{
  const {bridge,calls,worker}=await host(t,{features:['texture-compression-bc','texture-compression-astc']});
  assert.equal(calls.urls.length,7);
  const views=sceneFrame();
  const saved=views.map(v=>v.slice());
  bridge.resize(3840,2160);
  assert.ok(await bridge.setQuality('cinema4k'));
  assert.equal(calls.urls.length,24);
  assert.deepEqual(calls.required,['texture-compression-bc']);
  globalThis.document={body:{dataset:{screen:'world'},classList:{contains:()=>true}}};
  t.after(()=>{delete globalThis.document});
  const stats=submit(bridge,views,'cinema4k');
  assert.deepEqual(views,saved,'no writes to the borrowed frame, poses or commands');
  assert.deepEqual(calls.passes,[
    'Visibility and particles','Grass and pollen','CSM 0','CSM 1','CSM 2','H0 depth',
    'Hi-Z 0','Hi-Z 1','Hi-Z 2','Hi-Z 3','Hi-Z 4','GTAO and contact',
    'Transmittance','Multiple scattering','Rayleigh and Mie','Cloud sea','H0 opaque','H0 sky',
    'Puddle SSR','Sun shafts','H1 bilateral resolve','Water, FX and crowns',
    'Bloom down 0','Bloom down 1','Bloom down 2','Bloom down 3','Bloom down 4',
    'Bloom up 3','Bloom up 2','Bloom up 1','Bloom up 0','Dialogue bokeh','AgX, FXAA and upscale'
  ]);
  assert.equal(stats.scratch,96648480);
  assert.ok(stats.budget>90*1024**2 && stats.scratch<=96*1024**2);
  assert.deepEqual(stats.output,[3840,2160]);
  const pass=name=>calls.attachments.find(item=>item.label===name);
  const color=name=>pass(name).colorAttachments[0].view.texture;
  assert.equal(color('H0 opaque').format,'rgba16float');
  assert.equal(pass('H0 opaque').colorAttachments[1].view.texture.format,'rgba8unorm');
  assert.equal(pass('H0 depth').depthStencilAttachment.depthClearValue,0);
  assert.equal(pass('CSM 2').depthStencilAttachment.depthClearValue,1);
  assert.deepEqual(pass('CSM 2').depthStencilAttachment.view.texture.size,[2048,2048,3]);
  assert.equal(pass('Dialogue bokeh').colorAttachments.length,2);
  assert.notEqual(color('H0 opaque'),color('H1 bilateral resolve'));
  assert.equal(color('Water, FX and crowns'),color('H1 bilateral resolve'));
  assert.equal(color('Puddle SSR'),color('Bloom down 0'));
  assert.deepEqual(color('GTAO and contact').size,[1920,1080]);
  assert.equal(calls.copies.length,0);
  assert.equal(calls.samplers.at(-1).maxAnisotropy,16);
  assert.ok(calls.draws.some(([label,type])=>label==='botanical' && type==='indirect'));
  assert.ok(calls.draws.some(([label])=>label==='crown'));
  assert.equal(calls.draws.filter(([label])=>label==='cascade').length,1);
  assert.ok(calls.bindings.some(({entries})=>entries.some(e=>e.binding===4 && e.resource.texture===color('H0 opaque'))));
  assert.deepEqual(worker.events,['init']);
  reset(calls);
  submit(bridge,views,'cinema4k');
  assert.deepEqual(calls.passes.filter(label=>label.startsWith('CSM')),['CSM 0']);
  assert.ok(!calls.passes.includes('Rayleigh and Mie'));
  bridge.resize(1281,721);
  reset(calls);
  submit(bridge,views,'cinema4k');
  assert.deepEqual(color('Puddle SSR').size,[641,361]);
  assert.ok(calls.passes.includes('CSM 2'));
  assert.deepEqual(worker.events,['init'],'resize does not invalidate a pending manifest');
});

test('Classic presents first, then URL selection, Balanced and Low switch in place',async t=>{
  const {bridge,calls,worker}=await host(t,{search:'?quality=cinema4k',features:['texture-compression-astc']});
  const views=sceneFrame();
  submit(bridge,views,'low');
  assert.equal(calls.urls.length,7);
  assert.deepEqual(worker.events,[]);
  const start=performance.now();
  while(!calls.stages.some(p=>p.label==='grade_fs') && performance.now()-start<3000) await flush();
  reset(calls);
  submit(bridge,views,'cinema4k');
  assert.deepEqual(worker.events,['init']);
  assert.ok(await bridge.setQuality('balanced'));
  reset(calls);
  const stats=submit(bridge,views,'balanced');
  assert.deepEqual(worker.events,['init'],'preset switch adopts the in-flight manifest and preview');
  assert.equal(stats.shadows,2);
  assert.equal(calls.samplers.at(-1).maxAnisotropy,8);
  assert.ok(!calls.passes.includes('Puddle SSR'));
  assert.deepEqual(calls.passes.filter(label=>label.startsWith('Bloom down')),['Bloom down 0','Bloom down 1','Bloom down 2']);
  assert.ok(await bridge.setQuality('low'));
  reset(calls);
  submit(bridge,views,'low');
  assert.ok(calls.textures.filter(tex=>tex.format==='rgba16float').every(tex=>tex.retired));
  assert.deepEqual(calls.passes,['Visibility and particles','Shadows','Opaque','Water, FX and sky']);
  assert.equal(await bridge.setQuality('cinema'),false);
});

test('a stalled pack leaves gameplay on the atlas and loss cancels its worker',async t=>{
  const {bridge,worker,lost,calls,badge,surface}=await host(t);
  const views=sceneFrame();
  assert.ok(await bridge.setQuality('cinema4k'));
  for(let i=0;i<6;i++) assert.equal(submit(bridge,views,'cinema4k').stream.bytes,0);
  assert.deepEqual(worker.events,['init']);
  assert.equal(calls.submit,6);
  assert.equal(surface.attached,true);
  lost.resolve({message:'adapter gone'});
  await flush();
  assert.equal(bridge.submit(...views),false);
  assert.equal(calls.submit,6);
  assert.equal(worker.events.at(-1),'terminate');
  assert.equal(bridge.graphics().lost,true);
  assert.match(badge.textContent,/WebGL2.*lost/);
  assert.ok(surface.attached,'keep the old surface until the retained GL renderer repaints');
  bridge.shutdown(true);
  assert.ok(!surface.attached);
});

test('unavailable optional shader, LUT, device floor or pipeline preserves the classic programs',async t=>{
  for(const options of [{missing:'cinema_depth'},{missing:'agx_medium'},{limits:{maxColorAttachments:1}},
    {failPipeline:'resolve_fs'},{compileError:'reflections'}]) {
    const {bridge,calls}=await host(t,options);
    assert.equal(await bridge.setQuality('cinema4k'),false);
    assert.ok(bridge.graphics().reason);
    assert.ok(bridge.submit(...sceneFrame()));
    assert.equal(bridge.graphics().mode,'low');
    assert.equal(calls.submit,1);
  }
});

test('URL and storage precedence, denied storage, DPR caps and even scene extents',()=>{
  const values=new Map();
  const storage={getItem:k=>values.get(k),setItem:(k,v)=>values.set(k,v)};
  persistQuality('balanced',storage);
  persistQuality('bad',storage);
  assert.equal(selectedQuality('',storage),'balanced');
  assert.equal(selectedQuality('?quality=fake',storage),'balanced');
  assert.equal(selectedQuality('?quality=cinema4k',storage),'cinema4k');
  assert.equal(selectedQuality('?quality=low',storage),'low');
  const denied={getItem(){throw Error()},setItem(){throw Error()}};
  persistQuality('cinema4k',denied);
  assert.equal(selectedQuality('',denied),'low');
  assert.deepEqual(outputExtent(1920,1080,3,8192),[3840,2160]);
  assert.deepEqual(outputExtent(1440,900,2,8192),[2880,1800]);
  assert.deepEqual(outputExtent(2560,1440,2,2048),[2048,1152]);
  assert.deepEqual(outputExtent(1080,1920,2,8192),[2160,3840]);
  assert.deepEqual(sceneExtent([3840,2160],.75),[2880,1620]);
  assert.deepEqual(sceneExtent([1281,721],1),[1282,722]);
});

test('EMA tolerates short spikes, sheds at the floor and recovers only after sustained headroom',()=>{
  const guard=resolutionGuard();
  for(let n=0;n<10;n++) guard.sample(42,true);
  assert.equal(guard.ema,0);
  assert.equal(guard.sample(18),1);
  assert.equal(guard.sample(18),1);
  assert.equal(guard.sample(18),.9375);
  for(let n=0;n<62;n++) guard.sample(32);
  assert.equal(guard.scale,.75);
  assert.equal(guard.step,3);
  for(let n=0;n<120;n++) guard.sample(11);
  assert.equal(guard.scale,.75);
  for(let n=0;n<500;n++) guard.sample(10);
  assert.equal(guard.scale,1);
  assert.equal(guard.step,3);
});

test('reverse-Z converts only clip z, cascade invalidation follows cuts and the signed sun wraps',()=>{
  const [f]=frame();
  const reverse=reverseFrame(f);
  for(let i=0;i<f.length;i++) assert.equal(reverse[i],i<16 && i%4===2?f[i+1]-f[i]:f[i]);
  assert.ok(solar(470)[1]>0 && solar(930)[1]<0);
  assert.ok(Math.abs(solar(0)[0]-solar(1000)[0])<1e-8);
  const camera=new CinemaCamera(true,2048);
  const opts={size:[1440,900],output:[2880,1800],isle:true,now:100,step:0,gain:0,casters:2};
  assert.deepEqual(camera.prepare(reverse,opts).update,[0,1,2]);
  assert.ok(camera.words.every(Number.isFinite));
  assert.equal(camera.words.byteLength,640);
  assert.deepEqual(camera.prepare(reverse,opts).update,[0]);
  assert.deepEqual(camera.prepare(reverse,opts).update,[0,1]);
  reverse[32]+=10;
  assert.equal(camera.prepare(reverse,opts).cut,true);
});

test('off-axis flyover uses the projection ray even with the cutaway hero behind the camera',()=>{
  const [f]=frame();
  f.set([2,0,0,0, 0,3,0,0, -.2,.1,-95/94,-1, .8,-6.4,285/94,4]);
  f.set([0,2,4,0, 0,0,-1,.25],32);
  const shot=[0,2,-41,0,0,45,1];
  const feet=[0,.95,8,0];
  const distance=shotDistance(f,shot,feet);
  assert.equal(distance,45);
  assert.equal(shotDistance(f,null,feet),4);
  shot[6]=.5;
  assert.equal(shotDistance(f,shot,feet),20.5);
  const camera=new CinemaCamera(true,2048);
  camera.prepare(reverseFrame(f),{size:[1440,900],output:[2880,1800],now:100,step:0,gain:3,distance});
  const u=camera.words;
  assert.equal(u[121],45);
  assert.equal(u[150],1);
  assert.ok(Math.abs(u[154]-.2)<1e-6 && Math.abs(u[155]+.1)<1e-6);
  for(const z of [1,12,95]) {
    const reverseZ=(95/z-1)/94;
    assert.ok(Math.abs(u[137]/(reverseZ-u[136])-z)<.001);
  }
});

test('film and cavities accumulate once per tick, stale rain drains, sheltered and reduced motion stay dry or sharp',()=>{
  const [f]=frame();
  f[42]=.6;
  const rain=new Rain();
  const sample={tick:100,received:100,zone:'dawnbreak',override:false};
  rain.update(f,100,sample,sample.zone);
  const start=rain.pool[0];
  assert.ok(Math.abs(start-.36)<1e-6);
  rain.update(f,1500,sample,sample.zone);
  const after=rain.pool[0];
  assert.ok(after>start && rain.pool[1]<after);
  rain.update(f,1500,sample,sample.zone);
  assert.equal(rain.pool[0],after);
  rain.update(f,20000,sample,sample.zone);
  assert.ok(rain.pool[0]<after);
  f[47]=1;
  rain.update(f,20050,sample,sample.zone);
  assert.ok(rain.film.every(n=>n===0) && rain.pool.every(n=>n===0));
  const doc={body:{dataset:{screen:'world'},classList:{contains:()=>false}},getElementById:()=>({open:true})};
  f[39]=.5;
  assert.equal(lensGain(f,doc),5);
  doc.body.classList.contains=()=>true;
  assert.equal(lensGain(f,doc),3);
  f[51]=1;
  assert.equal(lensGain(f,doc),0);
  f[51]=0;
  f[109]=0;
  assert.equal(lensGain(f,doc),0);
})

test('a late shader fetch cannot override a manual choice or publish after device loss',async t=>{
  for(const lose of [false,true]) {
    const {boot,lost,badge,calls}=gpuHost();
    const started=Promise.withResolvers(),release=Promise.withResolvers();
    const load=(url,options)=>{
      if(!url.includes('cinema_world')) return boot.load(url,options);
      started.resolve();
      return release.promise.then(()=>boot.load(url,options));
    };
    const bridge=await prepareWebGPU({...boot,load,search:'?quality=cinema4k'});
    t.after(()=>bridge.shutdown());
    stage(bridge);
    const views=sceneFrame();
    submit(bridge,views,'low');
    const pending=bridge.setQuality('cinema4k');
    await started.promise;
    assert.equal(bridge.graphics().loading,true);
    if(lose) lost.resolve({message:'lost during fetch'});
    else assert.ok(await bridge.setQuality('low'));
    assert.equal(await pending,false);
    release.resolve();
    await flush();
    if(lose) {
      assert.match(badge.textContent,/lost/);
      assert.equal(bridge.submit(...views),false);
    } else {
      const stats=submit(bridge,views,'low');
      assert.equal(stats.loading,false);
      assert.equal(stats.requested,'low');
    }
    assert.ok(!calls.textures.some(t=>t.label==='Cascaded sun'));
  }
});

test('scoped allocation errors restore Classic without retiring the device or GLB buffers',async t=>{
  const options={};
  const {bridge,worker,calls,badge}=await host(t,options);
  const views=sceneFrame();
  assert.ok(await bridge.setQuality('cinema4k'));
  options.validation={message:'exhausted target heap'};
  submit(bridge,views,'cinema4k');
  await flush();
  delete options.validation;
  reset(calls);
  assert.ok(bridge.submit(...views));
  assert.equal(bridge.graphics().mode,'low');
  assert.match(bridge.graphics().reason,/exhausted target/);
  assert.equal(worker.events.at(-1),'terminate');
  assert.ok(calls.draws.some(([label])=>label==='hero'));
  assert.equal(calls.destroyed,0);
  assert.equal(badge.textContent,'WebGPU');
  assert.ok(await bridge.setQuality('balanced'));
  submit(bridge,views,'balanced');
});

test('stable Cinema draws reuse only commands for the same ring, geometry, material and visibility',()=>{
  let direct=0,storage={},recorded=0;
  const events=[];
  const pass={executeBundles:([id])=>events.push(id)};
  const device={createRenderBundleEncoder(desc) {
    assert.equal(desc.depthStencilFormat,'depth32float');
    return {finish:()=>++recorded};
  }};
  const mesh={kind:'hero'},program={groups:[{},{},{}]};
  const draws=Array.from({length:16},(_,i)=>({mesh,indices:6,first:0,count:1,start:i,family:9}));
  const rig={current:[]},first=rig.current;
  const owner=new CinemaPasses({
    device,light:{},data:{frame:rig,group:(_,batch)=>batch?.visible??storage},
    programs:{hero:program,hero_depth:program,hero_shadow:program},
    assets:{epoch:0,resources:()=>({})},stream:{epoch:0},
    indexed(encoder) { if(encoder===pass) direct++; }
  });
  const targets={pyramid:{},down:[],up:[]};
  function render(...params) {
    owner.refresh(targets);
    owner.bundles.draw(owner,pass,draws,...params);
  }
  render();
  render();
  render();
  rig.current=[];
  render();
  render();
  rig.current=first;
  render();
  assert.equal(direct,2);
  assert.deepEqual(events,[1,1,2,1]);
  const slot=draws[7];
  for(const change of [
    ()=>slot.start++,()=>slot.first++,()=>slot.count++,()=>slot.indices++,
    ()=>slot.mesh={...mesh},()=>slot.family=10,
    ()=>storage={},()=>slot.batch={args:{buffer:{}},visible:{}},
    ()=>slot.batch.args.buffer={},()=>slot.batch.visible={},
    ()=>owner.stream.epoch++,()=>owner.assets.epoch++,()=>draws.push({...slot})
  ]) {
    const before=direct;
    change();
    render();
    assert.equal(direct,before+1);
    render();
    assert.equal(events.at(-1),recorded);
    assert.equal(direct,before+1);
  }
  for(const args of [['_depth'],['_shadow',0],['_shadow',1],['_shadow',1,true]]) {
    const before=recorded;
    render(...args);
    render(...args);
    assert.equal(recorded,before+1);
  }
  slot.batch.args.buffer={};
  render('_shadow',1,true);
  assert.equal(events.at(-1),recorded,'shadow draws remain direct indexed inside the bundle');
  const before=direct;
  draws.length=4;
  render();
  render();
  assert.equal(direct,before+2);
});
