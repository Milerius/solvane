import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fixture } from '../../test/fixture.mjs';
import { installGraphics } from './gpu/graphics_ui.js?v=32';

const catalog=readFileSync(new URL('../../../i18n/locales.tsv',import.meta.url),'utf8');
const load=async path=>{
  assert.equal(path,'/js/gpu/locales.tsv?v=32');
  return new Response(catalog);
};

test('ESC and F3 synchronize quality, persist a manual choice and localize live measurements',async()=>{
  const {get,app,env}=await fixture();
  const values=new Map();
  env.window.localStorage={getItem:k=>values.get(k),setItem:(k,v)=>values.set(k,v)};
  env.location.search='?quality=cinema4k';
  let mode='cinema4k';
  const gpu={
    setQuality:name=>{mode=name;return true},
    graphics:()=>({mode,output:[3840,2160],size:[2880,1620],scale:.75,gpu:true,ms:12.4,shadows:3,
      stream:{format:'bc7-rgba-unorm',sizes:[4096,2048,2048,2048],bytes:78293632}})
  };
  const controls=await installGraphics(gpu,{get,bus:app.bus},load);
  const {menu,live,telemetry}=controls;
  assert.equal(menu.parentElement.parentElement,get('system-modal'));
  assert.equal(live.parentElement.parentElement,get('net-crowd'));
  assert.deepEqual(menu.children.map(o=>o.textContent),['Low / Classic','Balanced 2K','Cinema 4K']);
  assert.equal(menu.value,'cinema4k');
  assert.equal(values.size,0,'a benchmark URL never persists on its own');
  assert.match(telemetry.textContent,/2880×1620.*75%/);
  assert.match(telemetry.textContent,/3840×2160/);
  assert.match(telemetry.textContent,/GPU 12.40 ms/);
  assert.match(telemetry.textContent,/BC7 4096 px/);
  menu.value='balanced';
  menu.onchange();
  assert.equal(mode,'balanced');
  assert.equal(live.value,'balanced');
  assert.deepEqual([...values.values()],['balanced']);
  live.value='low';
  live.onchange();
  assert.equal(menu.value,'low');
  assert.deepEqual([...values.values()],['low']);
  for(const [i,lang] of ['en','fr','es','pt','ja'].entries()) {
    get('language').value=lang;
    get('language').onchange();
    const columns=catalog.trimEnd().split('\n').map(s=>s.split('\t'));
    assert.ok(columns.every(row=>row.length===6 && row[i+1].trim()));
    assert.deepEqual(menu.children.map(o=>o.textContent),columns.slice(1,4).map(row=>row[i+1]));
    assert.equal(menu.parentElement.firstElementChild.textContent,columns[0][i+1]);
  }
  gpu.graphics=()=>({mode:'low',lost:true});
  app.bus.emit('GraphicsFrame');
  assert.match(controls.status.textContent,/WebGPU/);
});

test('both controls remain safe on WebGL2 and unavailable storage',async()=>{
  const {get,app,env}=await fixture();
  Object.defineProperty(env.window,'localStorage',{get(){throw Error('disabled')}});
  const controls=await installGraphics(undefined,{get,bus:app.bus},load);
  assert.equal(controls.menu.value,'low');
  controls.live.value='cinema4k';
  controls.live.onchange();
  assert.equal(controls.menu.value,'cinema4k');
  assert.equal(controls.status.textContent,'WebGPU unavailable');
});

test('only an opted-in WebGL2 canvas starts Fast and Classic retires the worker',async t=>{
  const {get,app,env}=await fixture();
  env.location.search='?quality=low';
  const previous=Object.getOwnPropertyDescriptor(globalThis,'Worker');
  t.after(()=>{
    if(previous) Object.defineProperty(globalThis,'Worker',previous);
    else delete globalThis.Worker;
  });
  let count=0,stopped=0,lost=false;
  const pending=Promise.withResolvers();
  globalThis.Worker=class {
    constructor(url,{type}) {
      count++;
      assert.match(url.pathname,/pbr_worker\.js$/);
      assert.equal(type,'module');
    }
    postMessage(m) { pending.resolve(m); }
    terminate() { stopped++; }
  };
  get('world-canvas').getContext=type=>type==='webgl2'?{texStorage3D(){},isContextLost:()=>false}:null;
  let onFallback;
  const gpu={graphics:()=>({mode:'low',lost}),setQuality:()=>true,onFallback:fn=>{onFallback=fn}};
  const {menu}=await installGraphics(gpu,{get,bus:app.bus},load);
  assert.equal(count,0);
  menu.value='balanced';
  menu.onchange();
  assert.equal(count,0);
  lost=true;
  onFallback();
  const msg=await pending.promise;
  assert.equal(msg.type,'init');
  assert.equal(msg.preview,true);
  assert.equal(msg.format,'rgba8unorm');
  menu.value='cinema4k';
  menu.onchange();
  assert.equal(count,1);
  menu.value='low';
  menu.onchange();
  assert.equal(stopped,1);
});

test('the equipment portrait releases its GL worker on close and yields to Fast on device loss',async t=>{
  const {get,app,env}=await fixture();
  const portrait=get('item-view');
  portrait.hidden=true;
  env.location.search='?quality=cinema4k';
  const restore=['Worker','MutationObserver'].map(key=>{
    const old=Object.getOwnPropertyDescriptor(globalThis,key);
    return ()=>old?Object.defineProperty(globalThis,key,old):delete globalThis[key];
  });
  t.after(()=>restore.forEach(f=>f()));
  let observe,lost=false,started=0,stopped=0,ready=Promise.withResolvers();
  globalThis.MutationObserver=class {
    constructor(fn){observe=fn}
    observe(node,opts) {
      assert.equal(node,portrait);
      assert.deepEqual(opts.attributeFilter,['hidden']);
    }
  };
  globalThis.Worker=class {
    postMessage(m) { assert.equal(m.type,'init'); started++; ready.resolve(); }
    terminate() { stopped++; }
  };
  get('world-canvas').getContext=()=>({texStorage3D(){},isContextLost:()=>false});
  let mode='low';
  const gpu={graphics:()=>({mode,lost}),setQuality:()=>true};
  const {menu}=await installGraphics(gpu,{get,bus:app.bus},load);
  portrait.hidden=false;
  observe();
  await new Promise(resolve=>setImmediate(resolve));
  assert.equal(started,0);
  mode='cinema4k';
  for(let i=0;i<2;i++) {
    portrait.hidden=false;
    observe();
    await ready.promise;
    assert.equal(started,i+1);
    ready=Promise.withResolvers();
    if(!i) {
      portrait.hidden=true;
      observe();
      assert.equal(stopped,1);
    }
  }
  lost=true;
  app.bus.emit('GraphicsFrame');
  await ready.promise;
  assert.equal(started,3);
  assert.equal(stopped,2);
  menu.value='low';
  menu.onchange();
  assert.equal(stopped,3);
});
