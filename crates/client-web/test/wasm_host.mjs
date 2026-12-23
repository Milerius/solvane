// Shared Node host for the published WASM smoke tests and Dawn Metal replay.
// The default bitmap stub records GL calls. The offscreen tool supplies a
// decoder for the original PNG pixels when it sends a frame to a real GPU.
import { readFileSync, mkdtempSync, writeFileSync, rmSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import assert from 'node:assert/strict';
import { record, reflect } from './gl_trace.mjs';
import { execFileSync } from 'node:child_process';

const root=new URL('../../../',import.meta.url), output=new URL((process.env.GAME_WASM_OUT_DIR || 'dist')+'/',root);
const read=name=>readFileSync(new URL(name,output));
const asset=name=>read('assets/'+name);
const {sections}=await import(new URL('js/templates.js',output));
const html=String(read('index.html')).replace(/<template id="slot-(\w+)"><\/template>/g,(_,id)=>sections[id]);
const classes=['aegiswarden','riftweaver','hearthdruid','golemsmith','briarhex',null,'galeblade'];
const slots=[0,0,3,1,1,2];
// In registry order. The server owns these files, dist never contains them.
const terrain=['continent','shrine','dawnbreak'].map(name=>readFileSync(new URL('assets/runtime/terrain/'+name+'.terrain',root)));
const binary=read('client_web_bg.wasm');
const noop=()=>{};

class Surface {
  children=[];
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
  getAttribute(key) { if(key==='transform') gl.pinReads++; return this.attributes[key]??null; }
  appendChild(child) { return child; }
  addEventListener(name,fn) { this['on'+name]=fn; }
  remove() {}
  getContext() { return gl; }
}
class Context {
  drawingBufferWidth=1440;
  drawingBufferHeight=900;
  draws=[];
  linked=0;
  modes=new Set();
  uniforms=new Map();
  uniform1i({name},v) {
    if(name==='u_fx_mode') this.modes.add(v);
  }
  uniform4f({name},...v) {
    if(name==='keeper' || name==='climate') this.uniforms.set(name,v);
  }
  uniform4fv({name},v) {
    if(name==='climate' || name==='u_cam_pos' || name==='u_lanterns[0]') this.uniforms.set(name,[...v]);
  }
  createShader(type) {return {type}}
  shaderSource(shader,code) {shader.code=code}
  attachShader(program,shader) {program[shader.type===0x8b31?'vert':'frag']=shader.code}
  linkProgram(program) {
    const {vert,frag}=program;
    for(const source of [vert,frag]) assert.match(source,/^#version 300 es/);
    this.linked++;
    if(!process.env.GLSLANG) return;
    const directory=mkdtempSync(fileURLToPath(new URL('../.link-',import.meta.url)));
    try {
      writeFileSync(directory+'/program.vert',vert);
      writeFileSync(directory+'/program.frag',frag);
      reflect(program,execFileSync(process.env.GLSLANG,['-l','-q','program.vert','program.frag'],{cwd:directory,encoding:'utf8'}));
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
  createVertexArray() {return {file:this.upload,mesh:this.next++}}
  bindVertexArray(vao) {this.vao=vao}
  drawElements(_,n,type,offset) {
    if(!this.ink) this.occluders++; // Depth only, it paints nothing.
    else if(this.vao?.file) this.draws.push([this.vao.file,this.vao.mesh,n,type,offset]);
  }
  uniformMatrix4fv(loc,_,values) {
    if(values?.some(value=>!Number.isFinite(value))) throw Error(loc.name+' non-finite');
    if(loc.name==='skyView' || loc.name==='u_light') this.uniforms.set(loc.name,[...values]);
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
  gl=record(new Context());
  const all=new Map([...html.matchAll(/\bid="([^"]+)"/g)].map(([,id])=>[id,new Surface()]));
  gl.lookups=gl.pinReads=0;
  const document={documentElement:new Surface(),getElementById:id=>{gl.lookups++;return all.get(id);},createElement:()=>new Surface(),
    querySelectorAll:()=>({length:0}),addEventListener:noop};
  Object.assign(globalThis,{document,window:globalThis,devicePixelRatio:1,addEventListener:noop,
    Element:Surface,HTMLCanvasElement:Surface,HTMLInputElement:Surface,HTMLSelectElement:Surface,
    Window:class {static [Symbol.hasInstance](obj){return obj===globalThis}},WebGL2RenderingContext:Context,
    ImageBitmap:class {width=512;height=512},worldSound:noop,worldListener:noop,monsterSound:noop,
    connectWorld:()=>({close:noop,readyState:0})});
}
function upload(game,index,file,decode) {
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
  game.stream_textured(index,bytes,meta.images.map(image=>{
    const bitmap=new ImageBitmap();
    if(!decode) return bitmap;
    const {byteOffset=0,byteLength}=meta.bufferViews[image.bufferView];
    const start=28+bytes.readUInt32LE(12)+byteOffset;
    return Object.assign(bitmap,decode(bytes.subarray(start,start+byteLength)));
  }));
}
async function bootstrap(bytes,label,makeBridge,decode,spaces=[0,1,2]) {
  assert.ok(WebAssembly.validate(bytes));
  host();
  const api=await import(new URL('client_web.js?'+label,output));
  const {memory}=api.initSync({module:bytes});
  const shaders=asset('shaders.bin');
  assert.throws(()=>api.install_shaders(shaders.subarray(1)));
  api.install_shaders(shaders);
  const locales=String(asset('locales.tsv'));
  api.install_catalog(locales);
  for(const [space,stream] of terrain.entries()) if(spaces.includes(space)) assert.ok(api.Game.load_terrain(space,stream));
  for(const row of locales.trimEnd().split('\n')) {
    const [key,...text]=row.split('\t');
    for(const [i,lang] of ['en','fr','es','pt','ja'].entries()) assert.equal(api.translate(lang,key),text[i]);
  }
  const gpu=await makeBridge?.(api,memory);
  const game=api.Game.new_backdrop(asset('valdoria_runtime.glb'),gpu);
  upload(game,6,'equipment_sets_pack.glb',decode);
  upload(game,17,'equipment_act1_ext_pack.glb',decode);
  for(const [i,hero] of classes.entries()) if(hero) upload(game,10+i,'hero_'+hero+'.glb',decode);
  return {game,api};
}

export { output, read, asset, classes, slots, binary, terrain, gl, components, checkPiece, upload, bootstrap };
