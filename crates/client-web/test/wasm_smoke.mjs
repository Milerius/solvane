// Execute the published binary (including the GLB reader, ECS schedule and draw
// paths) in Node. This records WebGL calls, it cannot validate GPU rasterization.
import { readFileSync, readdirSync, mkdtempSync, writeFileSync, rmSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { once } from 'node:events';
import { execFileSync } from 'node:child_process';
const root=new URL('../../../',import.meta.url), output=new URL('dist/',root);
const read=name=>readFileSync(new URL(name,output));
const asset=name=>read('assets/'+name);
const {sections}=await import(new URL('js/templates.js',output));
const html=String(read('index.html')).replace(/<template id="slot-(\w+)"><\/template>/g,(_,id)=>sections[id]);
const classes=['aegiswarden','riftweaver','hearthdruid','golemsmith','briarhex',null,'galeblade'];
const slots=[0,0,3,1,1,2];
const build=new URL('target/wasm32-unknown-unknown/web/build/',root);
const candidates=readdirSync(build,{recursive:true}).filter(name=>name.startsWith('sim-core') && name.endsWith('/out/isle.bin'));
const binary=read('client_web_bg.wasm');
const noop=()=>{};

class Surface {
  constructor() {
    this.width=this.clientWidth=1440;
    this.height=this.clientHeight=900;
    this.value='en';
    this.textContent=this.className='';
    this.attributes={};
  }
  setAttribute(key,value) { this.attributes[key]=value; }
  removeAttribute(key) { delete this.attributes[key]; }
  hasAttribute(key) { return Object.hasOwn(this.attributes,key); }
  getAttribute(key) { return this.attributes[key]??null; }
  appendChild(child) { return child; }
  addEventListener(name,fn) { this['on'+name]=fn; }
  remove() {}
  getContext() { return gl; }
}
class Context {
  draws=[];
  linked=0;
  createShader(type) {return {type}}
  shaderSource(shader,code) {shader.code=code}
  attachShader(program,shader) {program[shader.type===0x8b31?'vert':'frag']=shader.code}
  linkProgram({vert,frag}) {
    for(const source of [vert,frag]) assert.match(source,/^#version 300 es/);
    this.linked++;
    if(!process.env.GLSLANG) return;
    const directory=mkdtempSync(fileURLToPath(new URL('../.link-',import.meta.url)));
    try {
      writeFileSync(directory+'/program.vert',vert);
      writeFileSync(directory+'/program.frag',frag);
      execFileSync(process.env.GLSLANG,['-l','program.vert','program.frag'],{cwd:directory});
    } catch(error) {
      throw Error('Program '+this.linked+' '+(error.stdout || error.message));
    } finally { rmSync(directory,{recursive:true}); }
  }
  upload=0;
  next=0;
  getExtension() {return null}
  checkFramebufferStatus() {return 0x8cd5}
  getShaderParameter() {return true}
  getProgramParameter() {return true}
  getUniformLocation(_,name) {return {name}}
  createVertexArray() {return {file:this.upload,mesh:this.next++}}
  bindVertexArray(vao) {this.vao=vao}
  drawElements(_,n,type,offset) {
    if(this.vao?.file) this.draws.push([this.vao.file,this.vao.mesh,n,type,offset]);
  }
  uniformMatrix4fv(loc,_,values) {
    if(values?.some(value=>!Number.isFinite(value))) throw Error(loc.name+' non-finite');
  }
}
let gl;
const components=[];
function checkPiece(index,passes,label) {
  const submitted=gl.draws.filter(([file])=>file===17).map(([,vao,n])=>[vao,n]);
  const expected=Array.from({length:passes},()=>components[index]).flat();
  assert.deepEqual(submitted,expected,label+' piece '+index);
  return submitted;
}
function host() {
  gl=new Proxy(new Context(),{get(ctx,key) {
    if(key in ctx) return ctx[key];
    return typeof key==='string' && key.startsWith('create')?()=>({}):noop;
  }});
  const all=new Map([...html.matchAll(/\bid="([^"]+)"/g)].map(([,id])=>[id,new Surface()]));
  const document={documentElement:new Surface(),getElementById:id=>all.get(id),createElement:()=>new Surface(),
    querySelectorAll:()=>({length:0}),addEventListener:noop};
  Object.assign(globalThis,{document,window:globalThis,devicePixelRatio:1,addEventListener:noop,
    Element:Surface,HTMLCanvasElement:Surface,HTMLInputElement:Surface,HTMLSelectElement:Surface,
    Window:class {static [Symbol.hasInstance](obj){return obj===globalThis}},WebGL2RenderingContext:Context,
    ImageBitmap:class {},worldSound:noop,worldListener:noop,monsterSound:noop,
    connectWorld:()=>({close:noop,readyState:0})});
}
function upload(game,index,file) {
  gl.upload=index;
  gl.next=0;
  const bytes=asset(file);
  const meta=JSON.parse(bytes.subarray(20,20+bytes.readUInt32LE(12)));
  if(index===17) {
    let count=0;
    for(const [i,mesh] of meta.meshes.entries()) {
      components[i]=mesh.primitives.map(p=>[count++,meta.accessors[p.indices].count]);
    }
  }
  game.stream_textured(index,bytes,meta.images.map(()=>new ImageBitmap()));
}
async function bootstrap(bytes,label) {
  assert.ok(WebAssembly.validate(bytes));
  host();
  const api=await import(new URL('client_web.js?'+label,output));
  api.initSync({module:bytes});
  const shaders=asset('shaders.bin');
  assert.throws(()=>api.install_shaders(shaders.subarray(1)));
  api.install_shaders(shaders);
  const locales=String(asset('locales.tsv'));
  assert.ok(candidates.some(name=>{
    try {api.install_catalog(locales,readFileSync(new URL(name,build)));return true}
    catch {return false}
  }));
  for(const row of locales.trimEnd().split('\n')) {
    const [key,...text]=row.split('\t');
    for(const [i,lang] of ['en','fr','es','pt','ja'].entries()) assert.equal(api.translate(lang,key),text[i]);
  }
  const game=api.Game.new_backdrop(asset('valdoria_runtime.glb'));
  upload(game,6,'equipment_sets_pack.glb');
  upload(game,17,'equipment_act1_ext_pack.glb');
  for(const [i,hero] of classes.entries()) if(hero) upload(game,10+i,'hero_'+hero+'.glb');
  return {game,api};
}
async function run(bytes,label) {
  const {game,api}=await bootstrap(bytes,label);
  const summary=[];
  let time=16;
  for(const [id,hero] of classes.entries()) {
    if(!hero) continue;
    const appearance=new Uint8Array(12);
    appearance[0]=id;
    const outfits=slots.map((slot,i)=>{const a=new Uint8Array(4);a[slot]=4+i;return a});
    for(const [i,gear] of outfits.entries()) {
      game.set_studio(true,appearance,gear,0,i%3);
      gl.draws=[];
      game.frame(time+=16);
      summary.push(checkPiece(i,2,hero+' studio'));
    }
    game.set_studio(false,new Uint8Array(),new Uint8Array(),0,0);
    game.enter_world('Mira',appearance,api.starter_equipment(id));
    for(const [i,gear] of outfits.entries()) {
      game.wearables(gear);
      assert.deepEqual(game.equipment(),gear);
      gl.draws=[];
      game.frame(time+=16);
      summary.push(checkPiece(i,2,hero+' field'));
      gl.draws=[];
      game.draw_portrait(gear,.4,time/1000);
      assert.ok(gl.draws.some(([file])=>file===10+id),hero+' body');
      checkPiece(i,1,hero+' portrait');
      summary.push(gl.draws);
    }
    game.leave_world();
  }
  game.free();
  return summary;
}
test('published WASM mounts every signature on all rigs in the Studio, world and paperdoll',async()=>{
  const result=await run(binary,'published');
  assert.equal(result.length,108);
  assert.ok(gl.linked>0);
  console.log(result.length,'draw traces,',gl.linked,'shader program pairs,',binary.length,'WASM bytes');
});

// Opt in with LIVE_ZONE=1 after building the authoritative server. Wait for
// actual room packets rather than advancing prediction on synthetic timers.
if(process.env.LIVE_ZONE) test('a server-confirmed guest keeps the mesh en route to the Elder and mounts each signature in combat',async t=>{
  const {server}=await import('./live_zone.mjs');
  // Node's WebSocket has no browser HTTPS Origin. Use the loopback development
  // listener with a real guest session. The signed HTTP tests run in prod mode.
  const fetch=await server(t,'dev'), {game}=await bootstrap(binary,'socket');
  const guest=await fetch('/api/auth/guest',{method:'POST'});
  const {characters:[char],session_token:token}=await guest.json();
  const url=new URL('/ws/world',guest.url);
  url.protocol='ws:';
  let socket;
  globalThis.connectWorld=()=>socket=new WebSocket(url,['world.v8','session.'+token]);
  t.after(()=>{game.leave_world();game.free()});
  upload(game,7,'monsters_pack.glb');
  upload(game,8,'world_npcs_and_altars.glb');
  game.stream(5,asset('world_dawnbreak_v2.glb'));
  game.stream(6,asset('dawnbreak_cast_pack.glb'));
  game.stream(7,asset('dawnbreak_v2_foliage.glb'));
  gl.upload=0;
  const meta=await (await fetch('/api/zone-meta/dawnbreak')).json();
  const {x,z}=meta.npcs.find(n=>n.key==='elder_bellkeeper').stand;
  assert.equal(char.worn[0],'helm_thistledown');
  const gear=Uint8Array.from(char.equipment_bytes);
  game.enter_world(char.name,Uint8Array.from(char.appearance_bytes),gear);
  const signal=AbortSignal.timeout(75000);
  await once(socket,'open',{signal});
  assert.equal(socket.protocol,'world.v8');
  gear[0]=4;
  game.wearables(gear);
  async function receive() {
    await once(socket,'message',{signal});
    gl.draws=[];
    game.frame(performance.now());
    assert.ok(game.online(),'lost room connection');
    assert.equal(game.space(),2);
    assert.deepEqual(game.equipment(),gear);
    assert.ok(gl.draws.some(([file,mesh])=>file===17 && mesh===components[0][0][0]),'cap draw');
  }
  await receive();
  const arrived=()=>game.story_near(Math.round(x*1000),Math.round(z*1000));
  assert.equal(arrived(),false);
  assert.ok(game.walk_to_world(x,z));
  while(!arrived()) await receive();
  assert.ok(game.telemetry()[4]>0);
  const ring=meta.monster_patrol_anchors.find(n=>n.key==='hollow_echo').stand;
  assert.ok(game.walk_to_world(ring.x,ring.z));
  const near=()=>game.story_near(Math.round(ring.x*1000),Math.round(ring.z*1000));
  while(!near()) await receive();
  const button=document.getElementById('interact');
  while(button.getAttribute('data-pack')!=='6') await receive();
  button.onclick(new Event('click'));
  while(!game.combat_stats()[2]) await receive();
  assert.equal(game.encounter_id(),6);
  // Change only the local mesh selection. No gear intent is sent in battle.
  for(const [i,slot] of slots.entries()) {
    const view=new Uint8Array(4);
    view[slot]=4+i;
    game.wearables(view);
    gl.draws=[];
    game.frame(performance.now());
    checkPiece(i,2,'Hollow Echo');
  }
  game.wearables(gear);
  assert.deepEqual(game.equipment(),gear);
});
