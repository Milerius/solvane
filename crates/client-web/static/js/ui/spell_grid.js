import { get, node } from '../state.js?v=32';
import { areas, centers, range } from './spell_rules.js?v=32';

const equal=([x,y],[a,b])=>x===a && y===b;
const pillar=([x,y])=>x===1 && y===0;
const origin=[0,0];

// Match the board ray, including a step on both axes at an exact corner.
// This small demonstration has one optional pillar and no intervening units.
export function clearRay([x,y],[a,b],wall) {
  if(!wall) return true;
  const dx=Math.abs(a-x),dy=Math.abs(b-y),sx=Math.sign(a-x),sy=Math.sign(b-y);
  let u=dy,v=dx;
  while(x!==a || y!==b) {
    const h=u<=v,t=v<=u;
    if(h) { x+=sx;u+=2*dy; }
    if(t) { y+=sy;v+=2*dx; }
    if(x===1 && y===0) return false;
  }
  return true;
}
export function canAim(s,[x,y],wall=false) {
  const d=Math.abs(x)+Math.abs(y);
  if(d<s.min_range || d>s.max_range || (wall && pillar([x,y]))) return false;
  if(s.aim==='Linear' && x!==0 && y!==0) return false;
  if(s.aim==='Diagonal' && (x===0 || Math.abs(x)!==Math.abs(y))) return false;
  return !s.los || clearRay(origin,[x,y],wall);
}
export function footprint(s,[x,y],wall=false) {
  const dx=Math.sign(x),dy=Math.sign(y),cells=[];
  for(let a=-2;a<=2;a++) for(let b=-2;b<=2;b++) {
    const d=Math.abs(a)+Math.abs(b),f=a*dx+b*dy,r=Math.abs(a*dy-b*dx),p=[x+a,y+b];
    const hit={Single:!d,Cross1:d<=1,Circle2:d<=2,Ring1:d===2,
      Line3:f>=0 && f<=2 && !r,Cone3:f>=0 && f<=2 && r<=f}[s.area];
    if(hit && clearRay([x,y],p,wall)) cells.push(p);
  }
  return cells;
}
export function gridCells(s,far,wall,desired) {
  const cells=[];
  for(let y=-3;y<=3;y++) for(let x=far?0:-3;x<=(far?6:3);x++) cells.push([x,y]);
  const options=cells.filter(p=>canAim(s,p,wall));
  const start=[Math.min(2,s.max_range),0];
  const distance=([x,y])=>Math.abs(x-start[0])+Math.abs(y);
  const target=desired && options.find(p=>equal(p,desired)) ||
    options.sort((a,b)=>distance(a)-distance(b))[0];
  const area=target?footprint(s,target,wall):[];
  return {cells,options,target,area,visible:area.filter(p=>cells.some(c=>equal(c,p))).length};
}

export function spellGrid(change) {
  const grid=get('range-grid'),facts=get('grid-facts'),far=get('far-edge'),wall=get('test-pillar');
  let edge=false,blocked=false,s,target,buttons=[];
  function paint() {
    far.hidden=s.max_range<=3;
    if(far.hidden) edge=false;
    const data=gridCells(s,edge,blocked,target);
    target=data.target;
    far.setAttribute('aria-pressed',String(edge));
    wall.setAttribute('aria-pressed',String(blocked));
    data.cells.forEach((cell,i)=>{
      const b=buttons[i],caster=equal(cell,origin),aim=!!target && equal(cell,target);
      const barrier=blocked && pillar(cell),affected=data.area.some(p=>equal(p,cell));
      const candidate=canAim(s,cell,blocked);
      b.disabled=!candidate;
      for(const [key,value] of Object.entries({caster,aim,barrier,affected})) b.classList.toggle(key,value);
      b.textContent=caster?'C':barrier?'▥':aim?'✦':affected?'◆':candidate?'·':'';
      b.title=[cell.join(', '),caster?'Caster':'',barrier?'Pillar':'',aim?'Aim center':candidate?'In range':'',affected?'Affected':''].filter(Boolean).join(' · ');
      b.setAttribute('aria-label',b.title);
      b.setAttribute('aria-pressed',String(aim));
      b.onclick=()=>{target=cell;paint();};
    });
    const label=areas[s.area]+' · '+data.area.length+' cells'+(data.visible<data.area.length?' ('+data.visible+' shown)':'');
    const sight=s.los?'Line of sight':'Ignores sight';
    const center=centers[s.center]+(s.center==='G'?' · enemy required':'');
    facts.replaceChildren(node('b',label),node('span','Range '+range(s)+' · '+s.aim),
      node('span',sight+' · '+center),node('small',data.options.length+' aim cells · '+(s.area==='Ring1'?'Empty center':'C = caster')));
    change({...data,wall:blocked});
  }
  far.onclick=()=>{if(s) {edge=!edge;paint();}};
  wall.onclick=()=>{if(s) {blocked=!blocked;paint();}};
  return spell=>{
    if(!buttons.length) {
      buttons=Array.from({length:49},()=>node('button',''));
      grid.replaceChildren(...buttons);
    }
    if(s!==spell) target=undefined;
    s=spell;
    paint();
  };
}
