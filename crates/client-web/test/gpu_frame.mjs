import { readFileSync } from 'node:fs';

const asset=name=>readFileSync(new URL('../../../assets/runtime/'+name+'.glb',import.meta.url));
export const identity=[1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1];

export function frame(count=65) {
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
  const bones=new Float32Array(512);
  for(let i=0;i<32;i++) bones.set(identity,16*i);
  const commands=[
    0,0,3,0,1,3, 26<<16,0,3,1,1,3, 6<<16,0,3,2,1,3,
    15<<16,0,24,3,1,4, 0,0,3,3,1,8, 0,0,4,0,760,16
  ];
  if(count) commands.push(7<<16,0,3,4,count,3);
  return [words,feet,transforms,surfaces,bones,Uint32Array.from(commands)];
}

export function stage(bridge) {
  bridge.resize(1440,900);
  bridge.stage(0,asset('valdoria_runtime'));
  bridge.stage(6,asset('dawnbreak_cast_pack'));
  bridge.stage(7,asset('dawnbreak_v2_foliage'));
  bridge.stage(26,asset('hero_aegiswarden'),Array.from({length:3},()=>({width:512,height:512})));
  bridge.stage(52,new Uint8Array(),{width:512,height:512});
}
