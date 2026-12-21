// Read the release register the same way as the existing ten-slot tests.
// Keep tests independent of the dev server and of any private painted assets.
import { read } from './fixture.mjs';
export const ids=[0,1,2,3,4,6],levels=[1,1,1,2,3,5,7,9,11,13,15,18];
const names=[...read('../../data/content/spells.toml').matchAll(/^name = "([^"]+)"$/gm)].map(m=>m[1]);
const ops=['','Damage','Heal','Shield','Push','Pull','Teleport','ApplyState','ConsumeState','PlaceCairn'];
const flags=['Burned','Wet','Shocked','Rooted','Guarded','Hasted','Weakened','Poisoned'];

export const spells=[...read('../sim-core/src/world/combat/ways.rs').matchAll(/^    (\[[\d, ]+\]), \/\/ (\d+)/gm)]
  .map(([,row,key],i)=>{
    const [ap,mp,lp,min_range,max_range,branch,los,aim,center,area,cooldown,casts_per_turn,self,...pairs]=JSON.parse(row);
    const effects=[];
    for(let n=0;n<4;n++) {
      const code=pairs[n*2],v=pairs[n*2+1];
      if(!code) continue;
      const val=code===7 || code===8?flags[Math.log2(v)]:v;
      effects.push((self&(1<<n)?'self ':'')+ops[code]+(val?'('+val+')':''));
    }
    return {id:+key,name:names[i],order:ids[Math.floor(i/12)],unlock_level:levels[i%12],branch,
      element:['Solar','Tide','Gale','Root','Order'][branch],ap,mp,lp,min_range,max_range,los:!!los,
      aim:['Free','Linear','Diagonal'][aim],center:'EASVG'[center],
      area:['Single','Cross1','Circle2','Ring1','Line3','Cone3'][area],cooldown,casts_per_turn,
      effects,summary:effects.join(', ')};
  });
export const passives=ids.flatMap((order,i)=>[4,12].map((unlock_level,j)=>({
  id:128+i*2+j,order,unlock_level,name:'Badge '+j,summary:'Gain shield.'})));
export const kitBook={spells,passives,empty:255};
