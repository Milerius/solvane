import { get, node, fighting, sessionState } from '../state.js?v=32';

import { displayCode, tryPiece, visualGear } from './wearables.js?v=32';
import { turntable } from './turntable.js?v=32';
import { model } from './paperdoll.js?v=32';
let atlas, extra;
export function installItems(meta,additional={}) {
  extra=additional;
  atlas=meta;
}

export function atlasIcon(id) {
  const cell=extra?.[id], item=cell ?? atlas?.items[id];
  if(!item) return;
  const [col,row]=cell?[cell.col,cell.row]:item.atlas_cell, [w,h]=cell?[cell.cols,cell.rows]:atlas.grid;
  const file=cell?'textures/'+cell.atlas:atlas.atlas;
  const icon=node('span','','tile-art cycles');
  icon.setAttribute('aria-hidden','true');
  icon.style.backgroundImage='url("/assets/'+file+'?v=32")';
  icon.style.backgroundSize=w*100+'% '+h*100+'%';
  icon.style.backgroundPosition=col*100/(w-1)+'% '+row*100/(h-1)+'%';
  return icon;
}

export function rewardTile(id,title) {
  const tile=node('b','','reward-item'), image=atlasIcon(id);
  tile.title=title;
  tile.setAttribute('aria-label',title);
  if(image) tile.append(image);
  else tile.textContent=title;
  return tile;
}

// True modals can still borrow the scene camera. The floating paperdoll
// renders to its own target while the player continues moving.
export function itemPreview(game) {
  const doll=turntable(game);
  let active;
  function clear(owner) {
    if(owner===get('char-modal')) doll.clear();
    if(!active || active.dialog!==owner) return;
    active.canvas.hidden=true;
    active.closed?.();
    active=undefined;
    game.cancel();
  }
  function show(dialog,item) {
    const hero=sessionState.character, sheet=dialog===get('char-modal');
    if(!dialog.open || fighting() || (!sheet && (item?.kind!=='gear' || !game.online()))) return clear(dialog);
    const slot=item?.kind==='gear'?model(item):-1;
    const gear=tryPiece(visualGear(hero),slot,displayCode(item),item?.two_handed);
    if(slot===2 && hero.offhand_locked) gear[1]=0;
    if(sheet) return doll.show(gear,slot===3,item?.name ?? hero.name);
    if(active && active.dialog!==dialog) clear(active.dialog);
    if(active?.gear && gear.every((piece,i)=>piece===active.gear[i]) && active.slot===slot) return;
    try {
      game.preview_equipment(gear,slot===3);
    } catch {
      clear(dialog);
      return;
    }
    const canvas=get(dialog===get('encyclopedia-modal')?'guide-view':'craft-view');
    canvas.hidden=false;
    canvas.setAttribute('aria-label',item?.name ?? hero.name);
    canvas.onpointermove=e=>{if(e.buttons===1) game.rotate_preview?.(e.movementX)};
    active={dialog,canvas,slot,gear};
  }
  function monster(canvas,kind,closed) {
    const dialog=get('encyclopedia-modal');
    clear(dialog);
    if(!dialog.open || !game.online() || fighting() || !game.preview_monster) return false;
    try { game.preview_monster(kind); }
    catch { return false; }
    canvas.hidden=false;
    canvas.onpointermove=e=>{if(e.buttons===1) game.rotate_preview(e.movementX)};
    active={dialog,canvas,monster:true,closed};
    return true;
  }
  function frame(time) {
    if(!active) return doll.frame(time);
    const {dialog,canvas}=active;
    if(!dialog.open || fighting() || !game.online()) return clear(dialog);
    if(active.monster && time && !matchMedia('(prefers-reduced-motion: reduce)').matches) {
      if(active.last) game.rotate_preview?.(Math.min(100,time-active.last)*.047);
      active.last=time;
    }
    const src=get('world-gpu')??get('world-canvas'), side=Math.min(src.width,src.height);
    if(side) canvas.getContext('2d').drawImage(src,(src.width-side)/2,(src.height-side)/2,
      side,side,0,0,canvas.width,canvas.height);
  }
  for(const name of ['workshop-modal','encyclopedia-modal']) {
    const dialog=get(name);
    dialog.addEventListener('close',()=>{if(!dialog.open) clear(dialog)});
  }
  return {show,clear,frame,monster};
}
