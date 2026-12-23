// Audition the production buffers in the same order as the Dawn sheet.
// Four 4 m casts, then four isolated contacts. No master or room effects.
import assert from 'node:assert/strict';
import { mkdirSync, writeFileSync } from 'node:fs';
import { forgeSpells, spellNotes } from '../../crates/client-web/static/js/audio/elemental.js';

const bank=forgeSpells({
  createBuffer(channels,length,sampleRate) {
    assert.equal(channels,1);
    const data=new Float32Array(length);
    return {getChannelData:()=>data,sampleRate};
  }
});
const cues=[
  ['Solar',1,0],['Gale',3,0],['Root',4,0],['Tide',2,0],
  ['Shield',0,3],['Heal',0,4],['Heavy backstab',0,2],['Blink',0,5]
];
const hz=48000, interval=1.25, bus=.86;
const mix=new Float32Array(hz*interval*cues.length);
const bytes=Object.values(bank).reduce((n,c)=>n+c.buffer.getChannelData(0).byteLength,0);
console.log('Mono bank',bytes,'bytes');

function play(seconds,cast,mask) {
  const start=Math.round(seconds*hz);
  spellNotes(bank,cast,mask,({buffer,gain},rate,scale)=>{
    const data=buffer.getChannelData(0);
    const step=buffer.sampleRate*rate/hz;
    for(let i=0;i*step<data.length-1;i++) {
      const sample=i*step,j=Math.floor(sample);
      const value=data[j]+(data[j+1]-data[j])*(sample-j);
      mix[start+i]+=value*gain*scale*bus;
    }
  });
}

for(const [i,[name,tint,kind]] of cues.entries()) {
  const time=i*interval+.06;
  console.log(time.toFixed(2)+' s',name);
  if(tint) play(time,true,tint);
  const heavy=kind===2?1<<19:0;
  play(time+(tint ? .33 : 0),false,(1<<kind)|(1<<(14+tint))|heavy);
}

const peak=mix.reduce((m,x)=>Math.max(m,Math.abs(x)),0);
assert.ok(peak>.1 && peak<1,'invalid sample peak '+peak);
const wav=Buffer.alloc(44+mix.length*2);
wav.write('RIFF',0);
wav.writeUInt32LE(wav.length-8,4);
wav.write('WAVEfmt ',8);
wav.writeUInt32LE(16,16);
wav.writeUInt16LE(1,20);
wav.writeUInt16LE(1,22);
wav.writeUInt32LE(hz,24);
wav.writeUInt32LE(hz*2,28);
wav.writeUInt16LE(2,32);
wav.writeUInt16LE(16,34);
wav.write('data',36);
wav.writeUInt32LE(wav.length-44,40);
mix.forEach((v,i)=>wav.writeInt16LE(Math.round(v*32767),44+2*i));
mkdirSync('target/vfx',{recursive:true});
const output='target/vfx/wave36_sfx_preview.wav';
writeFileSync(output,wav);
console.log(output,'peak',peak.toFixed(4));
