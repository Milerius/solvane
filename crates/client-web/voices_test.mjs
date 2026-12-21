import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { setImmediate as flush } from 'node:timers/promises';
import { fixture, hero, read } from './test/fixture.mjs';

const data = JSON.parse(read('../../assets/runtime/audio/voices_meta.json'));
const elder = data.elder_bellkeeper.lines.quest_fc01_elder;
const local = file => new URL('../../assets/runtime/audio/'+file,import.meta.url);

test('53 unique production recordings have sane 30 Hz jaw tracks, and every present clip matches its digest',async()=>{
  const {app} = await fixture();
  const index = app.voiceCatalog(data);
  assert.equal(index.files.size,53);
  for (const [file,line] of index.files) {
    if (existsSync(local(file))) {
      const digest=createHash('sha256').update(readFileSync(local(file))).digest('hex');
      assert.equal(digest,line.sha256,file);
    }
    const sample = t=>app.visemeAt(line,t);
    assert.deepEqual([-1,0,line.duration,line.duration+10,NaN].map(sample),[0,0,0,0,0]);
    assert.ok(line.track.some(n=>n>0));
    for(let i=0;i<line.track.length-1;i++) {
      const half=(line.track[i]+line.track[i+1])/30;
      assert.ok(Math.abs(sample((i+.5)/30)-half)<1e-8);
    }
  }
  assert.equal(app.matchLine(index,'merchant',elder.text).file,elder.file);
  assert.equal(app.matchLine(index,'merchant','unpublished line'),undefined);
  assert.equal(app.matchLine(index,'bridge_keeper','Hear that gap between the chimes? There is more.',true).file,
    data.bellkeeper.lines.greeting.file);
  for(const field of [{v:2},{fps:24},{duration_ms:1},{file:'../clip.m4a'},{visemes:[0,16,0]},
    {visemes:[1,...elder.visemes.slice(1)]},{visemes:[0,NaN,...elder.visemes.slice(2)]}]) {
    const bad={elder:{lines:{bad:{...elder,...field}}}};
    assert.equal(app.voiceCatalog(bad).files.size,0);
  }
  assert.deepEqual(['bridge_keeper','tide_cantor','root_warden'].map(v=>app.castActor(20,v)),[20,21,22]);
});

function mixer(app) {
  const sources=[],notes=[],events=[];
  const param = () => ({value:1,cancelScheduledValues(){},setValueAtTime(){},
    linearRampToValueAtTime(value,t){events.push([value,t]);},setTargetAtTime(){},exponentialRampToValueAtTime(){}});
  const sink = () => ({gain:param(),connect(){},disconnect(){}});
  const ctx = {currentTime:1,state:'running',createGain:sink,
    createBufferSource() { const s={...sink(),start:t=>sources.push([s,t]),stop:()=>s.stopped=true};return s; },
    createOscillator() { const o={...sink(),frequency:{},start:t=>notes.push([o.frequency.value,t]),stop(){}};return o; },
    async decodeAudioData(){return {duration:elder.duration_ms/1000}}};
  const buses=app.createBuses(ctx,.4);
  return {ctx,buses,notes,sources,events,speech:()=>({ctx,buses})};
}

async function setup({present=false,muted=false}={}) {
  const {app,game}=await fixture();
  // Decode scheduling also runs on clones without any local audio.
  const bytes=new TextEncoder().encode('test audio');
  const copy=structuredClone(data);
  copy.elder_bellkeeper.lines.quest_fc01_elder.sha256=createHash('sha256').update(bytes).digest('hex');
  let requests=0;
  globalThis.fetch=async url=>{
    if(url.includes('voices_meta'))return {ok:true,json:()=>copy};
    if(url.includes('optional'))return {ok:true,json:()=>({spells:false,voices:present?[elder.file]:[]})};
    assert.ok(url.includes(elder.file));
    requests++;
    return {ok:true,arrayBuffer:()=>bytes.buffer};
  };
  const poses=[],audio=mixer(app);
  if(muted) audio.speech=()=>null;
  game.set_npc_mouth=(...args)=>poses.push(args);
  const performer=app.createVoices(game,audio);
  return {performer,audio,poses,requests:()=>requests,play:()=>performer.play({id:4,voice:'elder_bellkeeper',text:elder.text})};
}

test('speech follows the audio clock across skipped frames, replay reuses one decode and releases both buses',async()=>{
  const {performer,audio,poses,requests,play}=await setup({present:true});
  await play();
  assert.equal(audio.sources[0][1],1.04);
  assert.equal(performer.frame().open,0);
  for (const i of [7,11,45,91]) {
    audio.ctx.currentTime=1.04+i/30;
    assert.ok(Math.abs(performer.frame().open-elder.visemes[i]/15)<1e-8);
    assert.equal(poses.at(-1)[0],4);
  }
  await play();
  assert.equal(requests(),1);
  assert.ok(audio.sources[0][0].stopped);
  assert.equal(audio.sources.length,2);
  assert.equal(audio.notes.length,0);
  audio.ctx.currentTime=20;
  assert.equal(performer.frame().done,true);
  assert.deepEqual(poses.at(-1),[4,0]);
  assert.deepEqual(audio.events.slice(-2),[[.72,20.25],[.66,20.25]]);
  assert.equal(audio.buses.masterGain.gain.value,.4);
});

test('missing M4A uses warm partials and the real track, mute uses the same track with no sound',async t=>{
  let time=0;
  t.mock.method(performance,'now',()=>time);
  for (const muted of [false,true]) {
    const {performer,audio,poses,requests,play}=await setup({muted});
    time=0;
    await play();
    time=300;
    audio.ctx.currentTime=1.34;
    assert.ok(Math.abs(performer.frame().open-elder.visemes[9]/15)<1e-8);
    assert.equal(requests(),0);
    assert.equal(audio.sources.length,0);
    if(muted) assert.equal(audio.notes.length,0);
    else assert.deepEqual(audio.notes.slice(0,3).map(([v])=>v),[196,196*2.004,196*3.01]);
    performer.stop();
    assert.deepEqual(poses.at(-1),[4,0]);
  }
});

test('a late decode never starts after the dialogue has closed',async()=>{
  const {performer,audio,play,poses}=await setup({present:true});
  const {promise,resolve}=Promise.withResolvers(), decoding=Promise.withResolvers();
  audio.ctx.decodeAudioData=()=>{decoding.resolve();return promise;};
  const pending=play();
  await decoding.promise;
  performer.stop();
  resolve({duration:elder.duration_ms/1000});
  await pending;
  assert.equal(audio.sources.length,0);
  assert.deepEqual(poses,[[4,0]]);
});

test('a broken source falls back to timed chimes and a closed mixer cannot block exit or replay',async()=>{
  const {performer,audio,play,poses}=await setup({present:true});
  const make=audio.ctx.createBufferSource;
  audio.ctx.createBufferSource=()=>({...make(),start(){throw Error('interrupted');}});
  await play();
  assert.equal(performer.frame().mode,'Chimes');
  assert.ok(audio.notes.length);
  audio.ctx.createBufferSource=make;
  await play();
  const [source]=audio.sources[0];
  source.stop=()=>{throw Error('closed context');};
  audio.buses.musicGain.gain.cancelScheduledValues=()=>{throw Error('closed bus');};
  assert.doesNotThrow(()=>performer.stop());
  assert.deepEqual(poses.at(-1),[4,0]);
  assert.equal(performer.frame().done,true);
  audio.speech=()=>null;
  await play();
  assert.equal(performer.frame().mode,'Captions');
});

test('Space reveals then advances, stops at a choice, and replay cannot commit or outlive disconnect',async()=>{
  const {app,hud,game,get,calls}=await fixture({...hero,milestones:{}},2);
  get('char-modal').close();
  const focus=[],poses=[];
  game.focus_speaker=id=>focus.push(id);
  game.set_npc_mouth=(...v)=>poses.push(v);
  app.questDialogue(hud,4);
  await flush();
  const key=()=>hud.speech.keyboard({code:'Space',preventDefault(){},stopImmediatePropagation(){}});
  const text=get('quest-accessible').textContent;
  assert.ok(key());
  assert.equal(get('quest-line').textContent,text);
  key();
  assert.notEqual(get('quest-accessible').textContent,text);
  let focused=false;
  get('quest-action').focus=()=>{focused=true};
  key();
  key();
  assert.ok(focused);
  get('quest-replay').click();
  assert.equal(calls.filter(c=>c.method==='POST').length,0);
  game.online=()=>false;
  hud.speech.frame();
  const modal=get('quest-modal');
  assert.equal(modal.open,false);
  modal.onclose();
  assert.deepEqual(focus,[4,255]);
  assert.deepEqual(poses.at(-1),[4,0]);
});
