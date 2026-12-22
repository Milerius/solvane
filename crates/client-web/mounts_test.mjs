import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { gpuHost } from './test/gpu_device.mjs';
import { fixture } from './test/fixture.mjs';
import { mountItems } from './test/gear.mjs';
import { prepareWebGPU } from './static/js/gpu/webgpu_bridge.js?v=32';

const { app, env }=await fixture();
const { gaitWeights, installMounts, mounts, poseMount, previewMount, sessionState }=app;
const runtime=name=>readFileSync(new URL('../../assets/runtime/'+name,import.meta.url));
const meta=JSON.parse(runtime('mounts_meta.json'));
const SEAT=512, JOINTS=528, WORDS=JOINTS+72;
const words=()=>new Float32Array(WORDS);
const json=bytes=>JSON.parse(new TextDecoder().decode(bytes.subarray(20,20+new DataView(bytes.buffer,bytes.byteOffset).getUint32(12,true))));
const pose=(id,kind,t,speed=0,emote=-1)=>{
  const out=words();
  assert.equal(poseMount(id,kind,t,speed,emote,out),kind);
  assert.ok(out.every(Number.isFinite));
  return out;
};
const distance=(a,b,end=SEAT)=>Math.max(...a.subarray(0,end).map((v,i)=>Math.abs(v-b[i])));

const early=poseMount(1,1,0,0,-1,words());
const pack=installMounts(new Uint8Array(runtime('mounts_pack.glb')));

test('a hero stays on foot until the pack is resident',()=>{
  assert.equal(early,0);
  assert.equal(poseMount(1,1,0,0,-1,words()),1);
});

test('the pack becomes three plain meshes with every vertex byte intact',()=>{
  const source=new Uint8Array(runtime('mounts_pack.glb'));
  const doc=json(pack), before=json(source);
  assert.deepEqual(doc.nodes,meta.mounts.map((m,mesh)=>({name:m.node_name,mesh})));
  assert.ok(!doc.skins && !doc.animations);
  assert.deepEqual(doc.meshes,before.meshes);
  const tail=bytes=>bytes.subarray(20+new DataView(bytes.buffer,bytes.byteOffset).getUint32(12,true));
  assert.deepEqual(Buffer.from(tail(pack)),Buffer.from(tail(source)));
  assert.equal(new DataView(pack.buffer).getUint32(8,true),pack.length);
});

test('card copy matches the authoritative registry and the asset metadata',()=>{
  assert.equal(mountItems.length,3);
  mounts.forEach((m,i)=>{
    const {key,speed_bonus_permille,stat_bonus,animations}=meta.mounts[i];
    assert.deepEqual([m.key,m.bonus*10,{vitality:m.vitality,speed:m.speed,mastery:m.mastery}],[key,speed_bonus_permille,stat_bonus]);
    assert.deepEqual(m.gaits,Object.keys(animations));
    const {max_hp,initiative,mastery}=mountItems[i].stats;
    assert.deepEqual([m.vitality,m.speed,m.mastery],[max_hp,initiative,mastery]);
  });
});

test('the animated seat follows the authored saddle of all three rigs',()=>{
  meta.mounts.forEach((m,i)=>{
    const idle=pose(10+i,i+1,0), [x,y,z]=idle.subarray(SEAT+12,SEAT+15);
    const [ox,oy,oz]=m.rider_offset_m;
    assert.ok(Math.hypot(x-ox,y-oy,z-oz)<.06,m.key+' seat '+[x,y,z]);
    for(let t=0;t<3;t+=.1) for(const speed of [0,4.03,6.82]) {
      const out=pose(10+i,i+1,t,speed), drift=Math.hypot(...m.rider_offset_m.map((v,k)=>out[SEAT+12+k]-v));
      assert.ok(drift<.35,m.key+' saddle drift '+drift);
    }
    for(let j=0;j<18;j++) assert.ok(Math.abs(Math.hypot(...idle.subarray(JOINTS+4*j,JOINTS+4*j+4))-1)<1e-3);
  });
});

test('ground speed blends idle, trot and the top gait without a jump',()=>{
  assert.deepEqual(gaitWeights(0),[0,0]);
  assert.deepEqual(gaitWeights(3.64),[1,0]);
  for(const run of [6.16,6.38,6.82]) assert.deepEqual(gaitWeights(run),[1,1]);
  for(let v=0;v<7;v+=.02) gaitWeights(v+.02).forEach((w,i)=>{
    const step=w-gaitWeights(v)[i];
    assert.ok(step>=0 && step<.05);
  });
  for(const kind of [1,2,3]) {
    const still=pose(20,kind,1), trot=pose(20,kind,1,3.7), run=pose(20,kind,1,6.5);
    assert.ok(distance(still,trot)>.01 && distance(trot,run)>.01,'three gaits');
    let last=pose(30,kind,0,6.5);
    for(let t=1/60;t<2;t+=1/60) {
      const next=pose(30,kind,t,6.5);
      assert.ok(distance(last,next)<.5,'continuous '+kind+' at '+t);
      last=next;
    }
  }
});

test('an emote plays once from its start and settles back to the gait',()=>{
  for(const kind of [1,2,3]) {
    const id=40+kind, calm=50+kind;
    pose(id,kind,5);
    pose(calm,kind,5);
    assert.ok(distance(pose(id,kind,5.1,0,900),pose(calm,kind,5.1))<.2,'eases in');
    let peak=0;
    for(let t=5.2;t<6.5;t+=.1) peak=Math.max(peak,distance(pose(id,kind,t,0,900),pose(calm,kind,t)));
    assert.ok(peak>.05,'visible flourish '+peak);
    assert.ok(distance(pose(id,kind,25,0,900),pose(calm,kind,25))<1e-5,'the same tick never replays');
  }
});

test('a preview only appears under the local hero, and a broken pose leaves riders on foot',()=>{
  const {character}=sessionState;
  sessionState.character={char_id:'77'};
  previewMount(3);
  assert.equal(poseMount(77,0,0,0,-1,words()),3);
  assert.equal(poseMount(78,0,0,0,-1,words()),0);
  assert.equal(poseMount(78,2,0,0,-1,words()),2,'peers keep their own mount');
  previewMount(0);
  assert.equal(poseMount(77,0,0,0,-1,words()),0);
  sessionState.character=character;
  const {error}=console, reports=[];
  console.error=(...args)=>reports.push(args);
  try {
    assert.equal(env.window.mountPose(1,9,0,0,-1,words()),0);
    assert.equal(env.window.mountPose(1,9,0,0,-1,words()),0);
  } finally { console.error=error; }
  assert.equal(reports.length,1,'one report, not one per frame');
});

test('WebGPU stages the stable and draws each mount with a full 32-bone palette',async()=>{
  const {boot,calls,badge}=gpuHost();
  const bridge=await prepareWebGPU(boot);
  bridge.resize(1440,900);
  bridge.stage(34,pack,json(pack).images.map(()=>({width:512,height:512})));
  const identity=[1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1];
  const frame=new Float32Array(116);
  frame.set(identity);
  frame.set(identity,16);
  frame.set([0,2,4,0,0,0,1,.25,470,0,0,0,1],32);
  frame[41]=3;
  frame[42]=1;
  frame.set([1,.016,1,0,0,1,0,0],108);
  const models=new Float32Array(48), surfaces=new Float32Array(120), bones=new Float32Array(3*512), commands=[];
  const doc=json(pack);
  for(let i=0;i<3;i++) {
    for(let c=0;c<4;c++) models[4*(c*3+i)+c]=1;
    surfaces.set([1,1,1,1,.5,0,0,0,0,0,0,0,32*i],40*i);
    bones.set(pose(60+i,i+1,1,6.5).subarray(0,SEAT),512*i);
    const {count}=doc.accessors[doc.meshes[i].primitives[0].indices];
    commands.push(34<<16|i<<8,0,count,i,1,3);
  }
  const submit=()=>bridge.submit(frame,Float32Array.of(0,0,0,1),models,surfaces,bones,Uint32Array.from(commands));
  assert.equal(submit(),true,badge.title);
  assert.equal(calls.submit,1);
  assert.equal(calls.draws.filter(([name])=>name==='hero').length,3,'one skinned color draw per mount');
  surfaces[12]=65;
  assert.equal(submit(),false,'a palette may not run past its buffer');
  bridge.shutdown();
});
