import { packCard } from './packs.js?v=32';
import { get, move, node, prop } from '../state.js?v=32';
import { ui } from './catalog.js?v=32';

function patrolTip(game) {
  const tip=get('patrol-tip');
  let last,locale, pinned=false,x=0,y=0;
  function position() {
    if(pinned) return;
    tip.style.left=Math.max(6,Math.min(x+16,innerWidth-tip.offsetWidth-6))+'px';
    tip.style.top=Math.max(6,y-tip.offsetHeight-12)+'px';
  }
  get('world-canvas').addEventListener('pointermove',e=>{
    x=e.clientX;
    y=e.clientY;
    if(!tip.hidden) position();
  });
  return (id,language)=>{
    const target=get('interact').dataset.pack;
    const lock=id===255 && !!target && !document.body.classList.contains('combat');
    if(lock) id=Number(target);
    if(id===last && language===locale && pinned===lock) return;
    pinned=lock;
    tip.classList.toggle('targeted',lock);
    last=id;
    locale=language;
    tip.hidden=id===255;
    if(tip.hidden) return;
    if(document.body.dataset.map==='dawnbreak' && (id===6 || id===14)) {
      const detail=id===6?'Resonance Ring · Practice':'Silent Crypt · Three rooms';
      tip.replaceChildren(node('strong',id===6?'Hollow Echo':'Latchback'),node('span',detail));
      return position();
    }
    packCard(game,id,tip,ui('expected'));
    position();
  };
}
// Share of maximum health decides the size. A backstab lands with a punch.
function weight(kind,amount,limit) {
  if(kind>2) return '';
  const part=limit?amount/limit:0;
  return 'hit '+(part<.1?'light':part<.25?'solid':'heavy')+(kind===2?' punch':kind===1?' flank':'');
}
// A blow bends right, its guard, its collision and any aid bend left, a KO goes straight up.
const lean=(kind,tint)=>kind===7?0:kind>=10 || kind<3 && (kind || tint)?1:-1;
function floaters(game,layer,effects,data=game.combat_floaters(),plates) {
  const captions=[], crowd=new Map();
  const add=(unit,...caption)=>{
    crowd.set(unit,(crowd.get(unit) ?? 0)+1);
    captions.push([unit,...caption]);
  };
  for(let i=0;i<data.length;i+=5) {
    const code=data[i+2], kind=code&255, unit=code>>8&255, tint=code>>16, at=[data[i],data[i+1],data[i+4]];
    // Plate and tile anchors have no caption.
    if(kind>13) continue;
    const wound=kind<3 || kind===10 || kind===11, amount=wound?data[i+3]&0xffff:data[i+3], absorbed=wound?data[i+3]>>>16:0;
    if(absorbed) add(unit,-1,...at,'−'+absorbed+' '+effects[3],'absorbed',0,false);
    if(absorbed && absorbed===amount) continue;
    const prefix=wound?'−'+(amount-absorbed):kind<5?'+'+amount:'';
    const text=kind===13?[effects[kind],'−'+(amount>>8),game.label('combat_ap'),'−'+(amount&255),game.label('combat_mp')].join(' '):
      (prefix+' '+effects[kind]).trim();
    add(unit,lean(kind,tint),...at,text,kind===7?'ko':kind>=10?['burn','poison','root','tackle'][kind-10]:kind>=3 && kind<=5?'support':
      weight(kind,amount,plates?.limit(unit)),wound?tint:0,kind===2 || kind===7);
  }
  captions.forEach(([unit,side,x,y,age,text,style,tint,punch],i)=>{
    const node=layer.children[i] || layer.appendChild(document.createElement('b'));
    if(node.textContent!==text) node.textContent=text;
    prop(node,'className',style);
    prop(node.dataset,'element',tint?tint-1:'');
    // Every caption of one fighter has its own line, the newest is the lowest.
    const stack=crowd.get(unit)-1;
    crowd.set(unit,stack);
    // A thrown number rises fast, bends outwards and slows near the top.
    const t=age/1100, rise=30*stack+66*t*(2-t), drift=side*(8+38*t);
    const scale=1+(punch?.55:.22)*Math.exp(-age/(punch?70:140));
    move(node,'translate('+Math.round(x+drift)+'px,'+Math.round(y-rise)+'px) translate(-50%,-50%) scale('+scale.toFixed(3)+')');
    prop(node.style,'opacity',Math.min(1,(1100-age)/300));
  });
  while(layer.children.length>captions.length) layer.lastElementChild.remove();
}

export { floaters, patrolTip };
export { inspectTarget } from './inspection.js?v=32';
