// Open-world fights that still take allies, over the place they happen (ADR-0042).
// Rust lists only fights in placement with a free seat. The room decides the join.
import { attr, bus, get, move, node, text, tr } from '../state.js?v=32';
import { engraving } from './gilded.js?v=32';
import { exploring } from './nameplate.js?v=32';
import { approach, roster } from './packs.js?v=32';

// Fights with a bubble on screen. The reach panel leaves their join to it.
export const floating=new Set();

function build(game,id) {
  const {name,level}=roster(game.patrol_info(id)), bubble=node('div','','join-bubble');
  const seats=node('b',''), clock=node('time',''), join=node('button',tr('fight_join'));
  const title=[name,tr('chars_level_short')+' '+level].join(' · ');
  bubble.dataset.mob=id;
  join.onclick=()=>{
    bus.emit('AudioCue','ui_bell_confirm');
    approach(id,true);
    get('world-canvas').focus();
  };
  const facts=node('span','');
  facts.append(engraving('swords'),seats,clock);
  bubble.append(node('strong',title),facts,join);
  return {bubble,paint(taken,ticks) {
    const allies=taken+'/4';
    text(seats,allies);
    text(clock,Math.ceil(ticks/10)+'s');
    attr(join,'aria-label',[tr('fight_join'),title,tr('fight_allies')+' '+allies].join(' · '));
  }};
}

export function joinBubbles(game) {
  const layer=get('join-bubbles'), bubbles=new Map();
  function clear(kept) {
    for(const [id,{bubble}] of bubbles) if(!kept?.has(id)) {
      bubble.remove();
      bubbles.delete(id);
      floating.delete(id);
    }
  }
  get('language').addEventListener('change',()=>clear());
  return ()=>{
    const seen=new Set(), rows=exploring()?game.fight_bubbles():[];
    for(let i=0;i<rows.length;i+=5) {
      const [id,x,y,taken,ticks]=rows.slice(i,i+5);
      let one=bubbles.get(id);
      if(!one) {
        bubbles.set(id,one=build(game,id));
        layer.append(one.bubble);
        floating.add(id);
      }
      seen.add(id);
      one.paint(taken,ticks);
      move(one.bubble,'translate('+x+'px,'+y+'px) translate(-50%,-100%)');
    }
    clear(seen);
  };
}
