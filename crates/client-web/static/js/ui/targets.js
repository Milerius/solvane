import { packDetails } from './formation.js?v=32';
import { angleBadge, tacticalCopy } from './tactics.js?v=32';
import { get, move, node, prop, set, tr, visible } from '../state.js?v=32';
import { elements, ui, words } from './catalog.js?v=32';
import { elementBadge, statusChips } from './widgets.js?v=32';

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
    const [name,...members]=game.patrol_info(id).split('\n');
    const [xp,tier=1+Math.floor(id/2)]=(members.pop()||'').split(' ');
    packDetails(game,id,tip,name,members,tier,xp,{level:ui('level'),expected:ui('expected')});
    position();
  };
}
function inspectTarget(game,cell,copy) {
  const strip=get('target-inspector');
  if(cell===255) return visible(strip,false);
  for(let id=1;id<8;id++) {
    const unit=game.combat_unit(id);
    if(unit[7] || unit[11]!==cell || !unit[19]) continue;
    set('target-name',game.combat_name(4+id)+' · '+copy[7]+' '+unit[14]);
    const stats=[unit[19]+'/'+unit[1]+' '+tr('hud_hp'),tr('shield')+' '+unit[20],
      unit[3]+' '+tr('combat_ap'),unit[4]+' '+tr('combat_mp'),words()[10]+' '+unit[12],words()[11]+' '+unit[13]];
    if(unit[21]!==undefined) stats.push(tacticalCopy().facing+' '+tacticalCopy().direction[unit[21]]);
    set('target-stats',stats.join(' · '));
    const legend=get('threat-key');
    legend.hidden=game.combat_stats()[4]!==4;
    if(!legend.hidden) legend.replaceChildren(node('span',ui('threat')),node('span',ui('afterMove')));
    get('target-resists').setAttribute('aria-label',tr('combat_resist'));
    get('target-resists').replaceChildren(...elements.map((_,i)=>{
      const badge=elementBadge(node('span',''),i), n=unit[15+i]-100;
      badge.append(' '+(n>0?'+':'')+n+'%');
      return badge;
    }));
    statusChips('target-status',unit);
    visible(strip,true);
    return;
  }
  visible(strip,false);
}
function hitPreview(game,previews,id,amount,push,collision,hp,shield,angle) {
  const unit=game.combat_unit(id), absorbed=unit[20]-shield;
  const box=node('div','',hp?'prediction':'prediction lethal');
  // The current deterministic rules give identical minimum and maximum damage.
  const total=amount+collision;
  box.append(node('strong',game.combat_name(id+4)+' · '+total+'-'+total+' '+tr('combat_dmg')));
  const bar=node('i','');
  bar.style.setProperty('--now',100*unit[19]/unit[1]+'%');
  bar.style.setProperty('--left',100*hp/unit[1]+'%');
  const guard=absorbed?(shield?tr('shield'):ui('broken'))+' -'+absorbed:'';
  box.append(bar,node('span',[hp?hp+' / '+unit[1]+' '+tr('hud_hp'):ui('lethal'),guard].filter(Boolean).join(' · ')));
  const badge=angleBadge(angle);
  if(badge) box.append(badge);
  box.dataset.unit=id;
  box.hidden=true;
  previews.append(box);
  if(push || collision) {
    const stop=node('div','','stop');
    stop.dataset.unit=id;
    stop.hidden=true;
    stop.append(node('i','','landing'));
    if(collision) stop.append(node('span','+'+collision+' '+tr('combat_collision'),'stop-badge'));
    previews.append(stop);
  }
  return absorbed;
}
function forecast(game,copy,previews,angles) {
  const tr=key=>game.label(key);
  const [kind,...data]=game.combat_forecast();
  if(kind===1) {
    const [total,ap,mp]=data;
    const warning=ap || mp?' · ⚠ '+tr('combat_tackled')+' -'+ap+' '+tr('combat_ap')+' / -'+mp+' '+tr('combat_mp'):'';
    return tr('move')+' · '+total+' '+tr('combat_mp')+warning;
  }
  if(kind===2) return tr('combat_in_range');
  if(kind===3) return tr('combat_blocked');
  if(kind===4) return tr('combat_teleport_here');
  if(kind===5) return [(data[0] || !data[1]) && copy[3]+' +'+data[0],data[1] && tr('shield')+' +'+data[1]].filter(Boolean).join(' · ');
  if(kind!==6) return '';
  const heal=data.shift();
  if(!data.length) return tr('combat_no_foes');
  const damage=n=>n+' '+tr('combat_dmg');
  const affinity=n=>n===100?'':words()[n<100?4:5]+' '+Math.abs(n-100)+'%';
  const hit=([id,amount,angle,push,collision,resist,hp,shield])=>{
    const absorbed=hitPreview(game,previews,id,amount,push,collision,hp,shield,angle);
    const badge=angleBadge(angle);
    if(badge) angles.push(badge);
    return [game.combat_name(id+4),damage(amount),affinity(resist),
      push && '+ '+copy[6]+' '+push,collision && '+'+collision+' '+tr('combat_collision'),
      absorbed && tr('shield')+' −'+absorbed].filter(Boolean).join(' · ');
  };
  const hits=[];
  while(data.length) hits.push(hit(data.splice(0,8)));
  return (hits.length>1?tr('combat_two_foes'):hits[0])+(heal?' · '+copy[3]+' +'+heal:'');
}
function floaters(game,layer,effects) {
  const data=game.combat_floaters();
  let used=0;
  const anchors=get('previews').children;
  let placed,shown;
  for(let i=0;i<data.length;i+=5) {
    const x=data[i],y=data[i+1],kind=data[i+2],amount=data[i+3],age=data[i+4];
    if(kind===14 || kind===15) {
      for(const anchor of anchors) {
        if(+anchor.dataset.unit!==amount || anchor.classList.contains('stop')!==(kind===15)) continue;
        let top=y;
        if(kind===14) {
          placed ??=[];
          for(const [px,py] of placed) if(Math.abs(x-px)<155 && Math.abs(top-py)<75) top=py-75;
          placed.push([x,top]);
        }
        (shown ??= new Set()).add(anchor);
        move(anchor,'translate('+x+'px,'+top+'px)');
      }
      continue;
    }
    const node=layer.children[used] || layer.appendChild(document.createElement('b'));
    const prefix=kind<3 || kind===10 || kind===11?'−'+amount:kind<5?'+'+amount:'';
    const text=kind===13?[effects[kind],'−'+(amount>>8),game.label('combat_ap'),'−'+(amount&255),game.label('combat_mp')].join(' '):
      (prefix+' '+effects[kind]).trim();
    if(node.textContent!==text) node.textContent=text;
    prop(node,'className',kind>=10?['burn','poison','root','tackle'][kind-10]:kind>=3 && kind<=5?'support':'');
    // Keep simultaneous healing, guard and defeat captions off the damage baseline.
    const lane=kind>=10?(kind-10)*30:kind===7?48:kind===3?34:kind===6?32:0;
    const lift=age*.15+lane, scale=1+.22*Math.exp(-age/140);
    move(node,'translate('+x+'px,'+(y-lift)+'px) translate(-50%,-50%) scale('+scale+')');
    prop(node.style,'opacity',Math.min(1,(1100-age)/300));
    used++;
  }
  for(const anchor of anchors) visible(anchor,shown?.has(anchor));
  while(layer.children.length>used) layer.lastElementChild.remove();
}

export { floaters, forecast, inspectTarget, patrolTip };
