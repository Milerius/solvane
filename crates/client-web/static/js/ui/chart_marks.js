import { attr, get, move, node, text, toggle, visible } from '../state.js?v=32';
import { bearing, project } from './cartography.js?v=32';
import { placeDetails, travelState } from './poi.js?v=32';
import { engraving, svg, withMark } from './gilded.js?v=32';

export function cluster(points,projected,width,height) {
  const groups=[];
  for(const p of points) {
    const [x,y]=projected(p);
    if(x<-12 || y<-12 || x>width+12 || y>height+12) continue;
    const group=groups.find(g=>Math.hypot(g.x-x,g.y-y)<31);
    if(group) group.members.push(p);
    else groups.push({x,y,point:p,members:[p]});
  }
  return groups;
}
const xy=(x,y)=>'translate('+x+'px,'+y+'px) translate(-50%,-50%)';
export function chartMarks(game,lens,actions) {
  const panel=get('poi-card'), marks=get('chart-marks'), terrain=get('territories');
  const stage=get('chart-stage'), path=get('quest-trail'), hero=get('chart-hero');
  const buttons=new Map(),areas=new Map();
  let selected,anchor,held,timer,restoring,warp,routeText;
  hero.append(engraving('arrow'));
  function hide(focus=false) {
    clearTimeout(timer);
    if(!selected) return false;
    panel.hidden=true;
    selected=held=warp=routeText=undefined;
    if(focus) {
      restoring=true;
      (anchor.hidden?stage:anchor).focus({preventScroll:true});
      restoring=false;
    }
    return true;
  }
  function delay() {
    clearTimeout(timer);
    if(!held) timer=setTimeout(()=>hide(),560);
  }
  panel.onpointerenter=panel.onfocusin=()=>clearTimeout(timer);
  panel.onpointerleave=panel.onfocusout=delay;
  function show(button,lock,p=button.group.point) {
    if(!lock && (held || restoring)) return;
    clearTimeout(timer);
    held=lock;
    anchor=button;
    selected=p;
    const {x,members}=button.group;
    panel.dataset.side=x>stage.clientWidth/2?'left':'right';
    panel.replaceChildren(placeDetails(p,{...actions,hide}));
    if(members.length>1) {
      const row=node('div','','poi-neighbors');
      for(const q of members) {
        const pick=withMark(node('button',q.name),q.layer);
        pick.dataset.layer=q.layer;
        pick.setAttribute('aria-pressed',String(p.id===q.id));
        pick.onclick=()=>show(button,true,q);
        row.append(pick);
      }
      panel.append(row);
    }
    warp=routeText=undefined;
    if(p.stone!=null) {
      warp=panel.querySelector('.fast-travel');
      routeText=panel.querySelector('.poi-route');
    }
    panel.hidden=false;
    status();
  }
  function status() {
    if(selected?.stone==null) return;
    const reason=actions.pending()?'Travel requested…':travelState(game,selected.stone,actions.local());
    if(warp.disabled!==!!reason) warp.disabled=!!reason;
    text(routeText,reason || 'Attuned · Ready to travel');
  }
  function create(p) {
    const b=node('button','','chart-mark');
    b.dataset.layer=p.layer;
    b.dataset.id=p.id;
    b.append(engraving(p.layer),node('span','','cluster-count'));
    b.onclick=()=>show(b,true);
    b.onpointerenter=e=>{if(e.pointerType!=='touch') show(b,false);};
    b.onfocus=()=>show(b,false);
    b.onblur=b.onpointerleave=delay;
    b.classList.toggle('tracked',!!p.tracked);
    marks.append(b);
    buttons.set(p.id,b);
    return b;
  }
  function mark(group) {
    const {point:p,members,x,y}=group;
    const b=buttons.get(p.id) ?? create(p);
    b.group=group;
    visible(b,true);
    move(b,xy(x,y));
    attr(b,'aria-label',members.map(n=>n.name).join(' · '));
    if(p.stone!=null) toggle(b,'unlit',get('stone'+p.stone).getAttribute('class')!=='lit');
    text(b.lastElementChild,members.length>1?String(members.length):'');
    visible(b.lastElementChild,members.length>1);
  }
  function hatching(point,x,y,scale) {
    const id=point.id;
    let shape=areas.get(id);
    if(!shape) {
      shape=svg('ellipse',{fill:'url(#territory-hatch)',stroke:'#ff7385','stroke-dasharray':'5 5','stroke-width':1.5});
      terrain.append(shape);
      areas.set(id,shape);
    }
    const size=Math.max(19,(point.chart==='dawnbreak'?67:47)*scale);
    attr(shape,'rx',size);
    attr(shape,'ry',size*.78);
    attr(shape,'transform','translate('+x+' '+y+') rotate(-22)');
  }
  function clear() {
    hide();
    marks.replaceChildren();
    terrain.replaceChildren();
    areas.clear();
    buttons.clear();
    attr(path,'d','');
    visible(hero,false);
  }
  function frame(player,points,goal,pin) {
    const viewport=lens.screen(), projectAt=p=>viewport.xy(project(lens.key,p));
    let route='';
    visible(hero,player);
    if(player) {
      const [x,y]=projectAt(player);
      const angle=player.angle*Math.PI/180;
      const [u,v]=projectAt({x:player.x+Math.sin(angle),z:player.z-Math.cos(angle)});
      move(hero,xy(x,y)+' rotate('+Math.atan2(u-x,y-v)+'rad)');
      if(goal) route='M'+x+' '+y+'L'+projectAt(goal).join(' ');
    }
    attr(path,'d',route);
    for(const p of points) if(p.layer==='monster') hatching(p,...projectAt(p),viewport.scale);
    // Keep an explicit pin above nearby POIs. Only the active beacon
    // takes priority if the two were placed on the same spot.
    const ordered=pin?points.slice():points;
    if(pin) ordered.splice(points[0]?.tracked?1:0,0,pin);
    const groups=cluster(ordered,projectAt,stage.clientWidth || 1,stage.clientHeight || 1);
    const ids=new Set(groups.map(g=>g.point.id));
    for(const [id,b] of buttons) if(!ids.has(id)) visible(b,false);
    for(const group of groups) mark(group);
    status();
    const distance=get('chart-distance');
    text(distance,pin?'◆ Waypoint · '+(player?bearing(player,pin):actions.crossing()):'Click the chart to mark a waypoint');
    visible(get('chart-clear'),pin);
    const locate=get('chart-objective');
    visible(locate,goal);
    if(goal) text(locate,'★ '+goal.name+' · '+(player?bearing(player,goal):actions.crossing()));
  }
  return {frame,clear,hide,focusTravel:()=>warp?.focus()};
}
