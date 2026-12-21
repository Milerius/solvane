import { get, node, set } from '../state.js?v=32';
import { svg } from './gilded.js?v=32';
import { sigil } from './widgets.js?v=32';

export const orderIds=[0,1,2,3,4,6];
// Public IDs in route and passive links. Presets and starter checks use kit offsets.
export const profiles={
  0:{name:'Aegiswarden',tag:'The shield that strikes back',ratings:[3,5,4,3,4],element:0,focus:40,
    brief:'Burn a foe to earn guard. Hold the line and detonate the mark.',
    routes:[[32,40,'Burned → +25% burst'],[33,34,'Guard yourself, then push 2']],
    partners:[32,33],starters:[0],
    presets:[[0,1,2,3,4,5,6,7,8,9],[0,8,4,2,10,5,9,6,7,1],[1,3,11,5,9,2,10,7,0,8]]},
  1:{name:'Riftweaver',tag:'Storms between the stars',ratings:[5,2,5,2,3],element:2,focus:53,
    brief:'Mark a foe with Tide. Fold space to line up a Gale detonation.',
    routes:[[44,53,'Wet → +25% and Shocked'],[46,52,'Burned → +25% and Wet']],
    partners:[45,53],starters:[0,1,2],
    presets:[[0,1,2,3,4,5,6,7,8,9],[0,9,2,8,6,10,1,4,5,7],[1,3,11,5,7,0,9,10,4,8]]},
  2:{name:'Hearthdruid',tag:'Keep the circle alive',ratings:[3,3,2,5,3],element:3,focus:64,
    brief:'Heal allies with Tide. Turn fire into recovery or bind a poisoned foe.',
    routes:[[56,64,'Burned → +25% and self heal'],[58,66,'Poisoned → +25% and Rooted']],
    partners:[57,65],starters:[0,2],
    presets:[[0,1,2,3,4,5,6,7,8,9],[0,8,2,10,4,5,6,1,9,11],[1,9,11,3,7,2,10,6,0,8]]},
  3:{name:'Golemsmith',tag:'Architect of the front line',ratings:[4,4,4,3,4],element:4,focus:78,
    brief:'Plant a cairn. Push a foe into it or defend an ally crossing it.',
    routes:[[70,78,'Wet → +25% and Shocked'],[71,69,'Push into your cairn for 14']],
    partners:[71,72],starters:[1,2],
    presets:[[0,1,2,3,4,5,6,7,8,9],[0,8,2,10,6,4,3,1,7,9],[3,1,11,5,7,9,6,2,10,0]]},
  4:{name:'Briarhex',tag:'A debt paid in thorns',ratings:[4,2,3,3,5],element:3,focus:90,
    brief:'Poison a foe, then siphon life. Harvest two marks together to recover Ley.',
    routes:[[80,85,'Poisoned → +25% and self heal'],[82,90,'Both marks → +50% total']],
    partners:[80,90],starters:[0,1,2],
    presets:[[0,1,2,3,4,5,6,7,8,9],[0,5,2,10,1,9,8,6,4,3],[4,7,11,3,0,8,1,9,5,2]]},
  6:{name:'Galeblade',tag:'The knife at their back',ratings:[5,2,5,1,3],element:2,focus:100,
    brief:'Blink behind a marked foe. Strike from the rear and step out of reach.',
    routes:[[93,100,'Wet → +25% and Shocked'],[94,96,'Burned → +25% and push 2']],
    partners:[92,100],starters:[0,2],
    presets:[[0,1,2,3,4,5,6,7,8,9],[1,8,2,4,6,10,0,9,5,7],[0,3,7,11,4,1,9,8,2,10]]},
};

export function presetDeck(kit,level,index,passive_id=0) {
  const hints=profiles[kit[0].order].presets[index];
  const unlocked=[...new Set([...hints,...kit.keys()])].filter(i=>kit[i]?.unlock_level<=level);
  const slots=Array.from({length:10},(_,i)=>kit[unlocked[i]]?.id ?? 255);
  return {slots,passive_id};
}
export function deckValid(kit,level,{slots,passive_id=0}) {
  const row=orderIds.indexOf(kit[0]?.order),badge=128+row*2;
  if(row<0 || passive_id!==0 && !(passive_id===badge && level>=4 || passive_id===badge+1 && level>=12)) return false;
  const picked=slots.filter(id=>id!==255),earned=kit.filter(s=>s.unlock_level<=level);
  return slots.length===10 && picked.length===Math.min(10,earned.length) &&
    new Set(picked).size===picked.length && picked.every(id=>earned.some(s=>s.id===id)) &&
    profiles[kit[0].order].starters.some(i=>picked.includes(kit[i]?.id));
}
const axes=['Damage','Protection','Placement','Support','Control'];
export function roleRadar(ratings) {
  const radar=get('role-radar');
  radar.replaceChildren();
  radar.setAttribute('aria-label',axes.map((name,i)=>name+' '+ratings[i]+' of 5').join(' · '));
  const coords=(i,r)=>{
    const a=2*Math.PI*i/5;
    return [159+Math.sin(a)*r,95-Math.cos(a)*r];
  };
  for(let n=1;n<=5;n++) {
    const points=ratings.map((_,i)=>coords(i,n*13)).join(' ');
    radar.append(svg('polygon',{points,fill:n===5?'#9aeccd0a':'none',stroke:'#c9995566'}));
  }
  const line=ratings.map((n,i)=>coords(i,n*13));
  radar.append(svg('polygon',{points:line.join(' '),fill:'#54e4c83d',stroke:'#82ebd2','stroke-width':2.4}));
  // Anchor the wide side labels outside the polygon at every rating.
  const text=[[159,17],[270,77],[226,177],[92,177],[49,77]];
  for(const [i,name] of axes.entries()) {
    const [x,y]=text[i],[cx,cy]=line[i];
    radar.append(svg('line',{x1:159,y1:95,x2:coords(i,65)[0],y2:coords(i,65)[1],stroke:'#b9e8dd42'}),
      svg('circle',{cx,cy,r:4,fill:'#fff1be',stroke:'#965127'}),
      svg('text',{x,y,'text-anchor':'middle',fill:'#ffe6ad',stroke:'none'},name+' '+ratings[i]));
  }
}

const matrix=[
  ['Wet + Gale','Orbital Fault spends Wet for +25% and applies Shocked. Other Gale spells can spend different marks.'],
  ['Burned + Solar','Resonant Furnace spends Burned for +25%. Check each spell for an explicit spend.'],
  ['Rooted + Push','Rooted stops the next MP refill. Push deals 8 on obstruction or 12 into a pit. Rooted adds no collision damage.'],
  ['Backstab +25%','Rear hit. Only one facing bonus applies per target.'],
  ['Flank +10%','Side hit. Facing applies after spending marks and before resistance.']
];
export function identity(order,kit,select) {
  const profile=profiles[order];
  get('book-crest').replaceChildren(sigil(order));
  set('book-order',profile.name);
  set('book-role',profile.tag);
  set('book-lore',profile.brief);
  roleRadar(profile.ratings);
  const rows=profile.routes.map(([first,second,tip])=>{
    const spells=[first,second].map(id=>kit.find(s=>s.id===id));
    const total=key=>spells.reduce((n,s)=>n+s[key],0);
    const cost=['ap','mp','lp'].filter(key=>total(key)).map(key=>total(key)+' '+key.toUpperCase()).join(' · ');
    const row=node('div','','pair-route');
    for(const s of spells) {
      const part=node('button',s.name);
      part.dataset.element=s.branch;
      part.onclick=()=>select(s.id);
      if(s===spells[1]) row.append(node('b','→'));
      row.append(part);
    }
    row.append(node('small',cost+' · '+tip));
    return row;
  });
  get('order-routes').replaceChildren(...rows);
  const hint=get('matrix-tip');
  hint.textContent=matrix[0][1];
  get('combo-matrix').replaceChildren(...matrix.map(([title,tip])=>{
    const button=node('button',title);
    button.title=tip;
    button.onfocus=button.onpointerenter=button.onclick=()=>{hint.textContent=tip;};
    return button;
  }));
}
