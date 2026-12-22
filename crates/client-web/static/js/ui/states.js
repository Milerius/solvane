import { attr, node, prop, text, tr, visible } from '../state.js?v=32';
import { tacticalCopy } from './tactics.js?v=32';

const styles=['burn','wet','shock','root','guard','haste','weak','poison'];

// Burned, Rooted and Poisoned count down on the wire. Wet, Shocked and Weakened
// fade after the carrier's next full turn, Hasted is spent at its next refill.
// Guarded has no turn limit, so it must not show a number.
export function fighterStates(unit) {
  const turns=[unit[8],0,0,unit[10],0,0,0,unit[9]], rows=[];
  tacticalCopy().flags.forEach((name,id)=>{
    if(!turns[id] && !(unit[22] & (1<<id))) return;
    const until=[1,2,6].includes(id)?tr('fight_ends_next_turn'):id===5?tr('fight_next_refill'):'';
    rows.push({id,style:styles[id],turns:turns[id] || (until?1:0),
      title:[name,turns[id] || until].filter(Boolean).join(' · ')});
  });
  return rows;
}

// One fixed row. Reuse every node, so a selection change writes nothing.
export function stateIcons(row,unit,limit=4) {
  const all=fighterStates(unit), rows=all.slice(0,limit);
  rows.forEach((state,i)=>{
    let icon=row.children[i];
    if(!icon) {
      icon=node('b','');
      const svg=document.createElementNS('http://www.w3.org/2000/svg','svg');
      svg.append(document.createElementNS(svg.namespaceURI ?? 'http://www.w3.org/2000/svg','use'));
      svg.setAttribute('aria-hidden','true');
      icon.append(svg,node('span',''));
      row.append(icon);
    }
    prop(icon,'className','state '+state.style);
    prop(icon,'title',state.title);
    attr(icon.firstElementChild.firstElementChild,'href','#state-'+state.id);
    text(icon.lastElementChild,state.turns || '');
  });
  while(row.children.length>rows.length) row.lastElementChild.remove();
  prop(row.dataset,'more',all.length>limit?'+'+(all.length-limit):'');
  visible(row,all.length);
  return all.map(state=>state.title);
}
