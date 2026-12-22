import { affinity, chip } from './battle_preview.js?v=32';
import { get, move, node, prop, text, toggle, tr, visible } from '../state.js?v=32';
import { elements } from './catalog.js?v=32';
import { stateIcons } from './states.js?v=32';

const WIDTH=96, STEP=22;

function plate(layer,id) {
  const box=node('div','','nameplate');
  box.dataset.unit=id;
  const life=node('i','','life'), low=node('div','','below');
  life.append(node('em',''),node('small',''));
  low.append(node('span','','facing'),node('b','','cue'));
  const note=node('div','','chip');
  note.hidden=true;
  box.append(node('span','','states'),life,node('i','','guard'),low,note);
  layer.append(box);
  return box;
}

function bar(el,key,part) {
  const value=Math.round(1000*Math.max(0,Math.min(1,part)))/10+'%';
  if(el.dataset[key]===value) return;
  el.dataset[key]=value;
  el.style.setProperty('--'+key,value);
}

// Plates have a fixed screen size and never read layout. Rust supplies one
// anchor per living fighter, the page resolves overlaps and moves the nodes.
export function nameplates(game) {
  const layer=get('nameplates'), plates=new Map(), limits=new Map(), spent=new Map(), tops=new Map();
  function paint({phase,acting,selected}) {
    const [,,,,,damage,,,,,element]=selected===255?[]:game.combat_spell(selected);
    const seen=new Set();
    for(let id=0;id<8;id++) {
      const unit=game.combat_unit(id), [hp,max,shield,ap,mp]=unit;
      if(!max) continue;
      seen.add(id);
      limits.set(id,max);
      const box=plates.get(id) ?? plate(layer,id);
      plates.set(id,box);
      const [states,life,guard,low]=box.children, ally=!!unit[7];
      toggle(box,'friend',ally);
      toggle(box,'foe',!ally);
      toggle(box,'acting',phase===1 && id===acting);
      toggle(box,'wounded',hp*10<max*3);
      bar(life,'life',hp/max);
      bar(guard,'life',shield/max);
      visible(guard,shield);
      text(life.lastElementChild,hp+(shield?' +'+shield:''));
      stateIcons(states,unit);
      // Show affinity only while the armed spell can deal damage.
      const resist=damage && !ally && elements[element]?unit[15+element]-100:0;
      const cue=low.lastElementChild;
      visible(cue,resist);
      if(resist) {
        text(cue,affinity(resist));
        prop(cue,'className',resist<0?'cue weak':'cue');
        prop(cue.dataset,'element',element);
      }
      spend(box,id,phase===1 && id===acting,ap,mp);
    }
    for(const [id,box] of plates) if(!seen.has(id)) {
      box.remove();
      for(const store of [plates,limits,spent]) store.delete(id);
    }
  }
  // Only a decrease during the same turn is a cost. A refill shows nothing.
  function spend(box,id,active,ap,mp) {
    const last=spent.get(id);
    spent.set(id,{active,ap,mp});
    if(!active || !last?.active) return;
    const cost=[[last.ap-ap,'combat_ap'],[last.mp-mp,'combat_mp']].filter(([n])=>n>0);
    if(!cost.length || cost.some(([n])=>n>20)) return;
    for(const old of box.children) if(old.className==='spent') old.remove();
    const note=node('span',cost.map(([n,key])=>'−'+n+' '+tr(key)).join(' '),'spent');
    note.onanimationend=()=>note.remove();
    box.append(note);
  }
  // Draw the exact result of the hovered cast on every fighter it changes.
  function forecast(hits=[],element='') {
    for(const [id,box] of plates) {
      const hit=hits.find(hit=>hit.id===id);
      toggle(box,'threatened',hit && (hit.struck || hit.loss));
      toggle(box,'lethal',hit && !hit.hp);
      toggle(box,'mending',hit?.heal);
      bar(box.children[1],'left',hit?.part ?? 1);
      chip(box.children[4],hit,element);
    }
  }
  function frame(data) {
    const rows=[];
    for(let i=0;i<data.length;i+=5) if((data[i+2]&255)===16) rows.push(i);
    // Near plates keep their place. A farther one moves up, at most three steps.
    rows.sort((a,b)=>data[b+1]-data[a+1]);
    tops.clear();
    const placed=[];
    for(const i of rows) {
      const x=data[i], id=data[i+3];
      let y=data[i+1];
      for(let step=0;step<3;step++) {
        if(!placed.some(([px,py])=>Math.abs(px-x)<WIDTH && Math.abs(py-y)<STEP)) break;
        y-=STEP;
      }
      placed.push([x,y]);
      tops.set(id,y);
      const box=plates.get(id);
      if(!box) continue;
      move(box,'translate('+x+'px,'+y+'px)');
      const turn=Math.round(data[i+4]/5)*5;
      if(box.dataset.turn!==String(turn)) {
        box.dataset.turn=turn;
        box.style.setProperty('--turn',turn+'deg');
      }
    }
    for(const [id,box] of plates) visible(box,tops.has(id));
  }
  function clear() {
    layer.replaceChildren();
    for(const store of [plates,limits,spent,tops]) store.clear();
  }
  return {paint,forecast,frame,clear,limit:id=>limits.get(id),top:id=>tops.get(id)};
}
