export const states={
  Burned:{flag:1,color:'#ffb464',hint:'2 activation starts · 8 Solar each before mastery and resistance. Gear can raise the base to 10.'},
  Wet:{flag:2,color:'#6ce4ff',hint:'Through the next activation. No tick. Only a listed consumer spends Wet.'},
  Shocked:{flag:4,color:'#d3acff',hint:'Suppresses Lock through the next activation. No tick.'},
  Rooted:{flag:8,color:'#96ee93',hint:'Next activation starts at 0 MP after Hasted. No tick damage or automatic push bonus.'},
  Guarded:{flag:16,color:'#ffdf9a',hint:'While shield remains. Absorbs damage before HP. No tick.'},
  Hasted:{flag:32,color:'#8ffbe2',hint:'Next activation gains 1 MP before Rooted. No tick.'},
  Weakened:{flag:64,color:'#ff9b92',hint:'Next damaging cast loses 25%. Expires at the end of the next activation. No tick.'},
  Poisoned:{flag:128,color:'#c1ef73',hint:'2 activation starts · 7 Root each before mastery and resistance.'}
};
export const centers={E:'Enemy',A:'Ally',G:'Ground',V:'Vacant',S:'Self'};
export const areas={Single:'Single',Cross1:'Cross',Circle2:'Circle 2',Ring1:'Ring',Line3:'Line 3',Cone3:'Cone 3'};
const parsed=new WeakMap();

// The wire format is a list of fixed opcodes, never an expression evaluator.
// Unknown syntax leaves the authoritative summary intact and disables estimates.
export function readProgram(s) {
  if(parsed.has(s)) return parsed.get(s);
  const ops=[];
  for(const raw of s.effects ?? []) {
    const match=/^(self )?(?:(Damage|Heal|Shield|Push|Pull)\(([1-9]\d{0,3})\)|(ApplyState|ConsumeState)\(([A-Za-z]+)\)|(PlaceCairn|Teleport))$/.exec(raw);
    if(!match || match[5] && !Object.hasOwn(states,match[5])) {
      parsed.set(s,null);
      return null;
    }
    const [,self,op,n,verb,mark,fixed]=match;
    ops.push({op:op ?? verb ?? fixed,self:!!self,n:Number(n) || 0,mark});
  }
  const program=ops.length?ops:null;
  parsed.set(s,program);
  return program;
}

export function previewPower(s,{mastery=0,power=0,facing=0,marks=[],weakened=false}={}) {
  const ops=readProgram(s);
  if(!ops) return;
  const damage=ops.find(op=>op.op==='Damage')?.n ?? 0;
  const spent=ops.filter(op=>damage && !op.self && op.op==='ConsumeState' && marks.includes(op.mark));
  const mastered=s.branch===4?0:Math.min(150,Math.max(0,Math.floor(mastery)));
  const base=Math.floor(damage*(100+power+mastered)/100);
  const primed=weakened?Math.floor(base*.75):base;
  const burst=Math.floor(primed*(4+spent.length)/4);
  const hit=Math.floor(burst*(100+facing)/100);
  const aid=ops.filter(op=>op.op==='Heal' || op.op==='Shield').map(op=>({
    ...op,value:Math.floor(op.n*(100+Math.floor(mastered/2))/100)
  }));
  return {damage,base,primed,burst,hit,spent,aid};
}

export const range=s=>s.max_range?s.min_range+' to '+s.max_range:'Self';
export const costs=s=>[s.ap+' AP',s.mp && s.mp+' MP',s.lp && s.lp+' LP'].filter(Boolean).join(' · ');
export const element=s=>s.branch===4?'Utility':s.element;
export const masteryOf=(hero,s)=>s.branch===4?0:hero.stats?.[s.element.toLowerCase()+'_pct'] ?? 0;
export function spellRole(s) {
  const ops=readProgram(s);
  if(!ops) return 'Technique';
  const has=name=>ops.some(op=>op.op===name);
  if(has('PlaceCairn')) return 'Cairn';
  if(has('Teleport')) return 'Blink';
  if(has('Pull')) return 'Pull';
  if(has('Push')) return 'Push';
  if(has('Heal')) return has('Damage')?'Siphon':'Heal';
  if(has('Damage')) return s.area==='Single'?s.max_range>1?'Projectile':'Strike':'Burst';
  return has('Shield')?'Ward':'Cleanse';
}
