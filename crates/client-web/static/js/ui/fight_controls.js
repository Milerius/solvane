import { attr, bus, fighting, get, prop, tr } from '../state.js?v=32';
import { blockingDialog } from './atelier_wm.js?v=32';
import { followProfile } from './timeline.js?v=32';

// Rust owns the lens, and tells a mouse click from a drag. This file turns
// keys and touches into pans, in fractions of the visible height, and decides
// what Space means right now.
const directions={KeyW:[0,1],ArrowUp:[0,1],KeyS:[0,-1],ArrowDown:[0,-1],
  KeyD:[1,0],ArrowRight:[1,0],KeyA:[-1,0],ArrowLeft:[-1,0]};
const held=new Set();
let last=0;

export function releaseKeys() {
  held.clear();
  document.body.classList.toggle('details',false);
}

export function panFrame(game,now=performance.now()) {
  const seconds=Math.min(.1,(now-last)/1000);
  last=now;
  if(!held.size) return;
  let x=0,y=0;
  for(const code of held) {
    x+=directions[code][0];
    y+=directions[code][1];
  }
  const length=Math.hypot(x,y);
  if(length) game.combat_camera?.(0,.5*seconds*x/length,.5*seconds*y/length);
}

// The code of `Game.board_view`: the board style plus three times the walls.
const views=[['tactical','T','view',['scenic','semi','full']],['occluders','O','walls',['ghost','hidden','solid']]];
export function paintViews(game,code=game.board_view?.(255) ?? 0) {
  views.forEach(([id,hotkey,key,names],i)=>{
    const button=get(id), state=i?Math.floor(code/3):code%3;
    prop(button.dataset,'state',state);
    prop(button,'title',tr('fight_'+key+'_'+names[state])+' ['+hotkey+']');
    attr(button,'aria-label',button.title);
  });
}
export function cycleView(game,which) {
  paintViews(game,game.board_view?.(which));
  bus.emit('AudioCue','ui_bell_confirm');
}

// Space readies during placement and ends the player's own turn. In every
// other live state it recenters. A held key repeats and can do neither.
export function spaceAction([,pending,turn,mine,,,phase,,,playing]) {
  if(!turn || phase===2) return '';
  if(phase===0) return pending?'':'act';
  if(mine && !playing) return pending?'':'act';
  return 'recenter';
}

export function combatKey(game,e) {
  // Hold Alt to read every number on the board.
  if(e.key==='Alt') {
    e.preventDefault();
    document.body.classList.toggle('details',true);
    return true;
  }
  const match=/^(?:Digit|Numpad)([0-9])$/.exec(e.code);
  const slot=match?(Number(match[1])+9)%10:
    [...'1234567890',...'&é"\'(-è_çà'].indexOf(e.key)%10;
  const tactical=e.code==='KeyT' || e.key==='t' || e.key==='T';
  const space=e.code==='Space' || e.key===' ';
  const walls=e.code==='KeyO' || e.key==='o' || e.key==='O', follow=e.code==='KeyV', pan=directions[e.code];
  // C opens the level reward while the result is shown. In a live fight it is the lens.
  const home=e.code==='Home' || (e.code==='KeyC' && get('combat-result').hidden);
  // Space presses a control that has keyboard focus, like Enter does.
  if(space && e.target?.matches?.('button:focus-visible:not(#end-turn),summary:focus-visible')) return false;
  if(slot<0 && !tactical && !walls && !space && !home && !follow && !pan) return false;
  // Arrows walk the initiative cards while one of them has focus.
  if(pan && e.code.startsWith('Arrow') && e.target?.closest?.('#initiative')) return false;
  if(blockingDialog() || !get('combat-result').hidden) {
    e.stopImmediatePropagation();
    return true;
  }
  e.preventDefault();
  e.stopImmediatePropagation();
  // macOS sends no keyup for a letter released under Cmd.
  if(e.metaKey) held.clear();
  if(e.repeat || e.altKey || e.ctrlKey || e.metaKey) return true;
  if(pan) held.add(e.code);
  else if(tactical || walls) cycleView(game,walls?1:0);
  else if(home) game.combat_camera?.(1,0,0);
  else if(follow) followProfile(game);
  else if(space) {
    const action=spaceAction(game.combat_stats());
    if(action==='act') game.combat_action(10);
    else if(action) game.combat_camera?.(1,0,0);
  } else {
    const [,pending,turn,mine,,,phase,,,playing]=game.combat_stats();
    if(turn && !pending && !playing && phase===1 && mine) game.combat_action(slot);
  }
  return true;
}

export function combatPointer(game,canvas) {
  const touches=new Map();
  const blocked=()=>!get('combat-result').hidden || blockingDialog();
  function press(e) {
    // A rejected cast consumes this press, even if the square is also walkable.
    if(!game.combat_click(e.clientX,e.clientY)) game.cancel_selection();
  }
  canvas.addEventListener('pointerdown',e=>{
    if(!fighting()) return;
    e.preventDefault();
    // The lens stays free behind the victory banner.
    if((e.button===1 || e.button===2) && !blockingDialog()) return;
    e.stopImmediatePropagation();
    if(e.button!==0) return;
    if(blocked()) return;
    canvas.focus();
    if(e.pointerType==='touch') {
      // Wait for the release. The first finger of a pinch must not cast.
      touches.set(e.pointerId,{x:e.clientX,y:e.clientY,from:[e.clientX,e.clientY],moved:false});
      if(touches.size>1) for(const point of touches.values()) point.moved=true;
      return;
    }
    press(e);
  },true);
  const slide=(dx,dy)=>game.combat_camera?.(0,-dx/innerHeight,dy/innerHeight);
  window.addEventListener('pointermove',e=>{
    const point=touches.get(e.pointerId);
    if(!point) return;
    const dx=e.clientX-point.x, dy=e.clientY-point.y;
    // The 14 pixels of `pointer::Drag`, measured from the press.
    point.moved ||= Math.hypot(e.clientX-point.from[0],e.clientY-point.from[1])>=14;
    if(touches.size===2) {
      const other=[...touches.values()].find(p=>p!==point);
      const before=Math.hypot(point.x-other.x,point.y-other.y);
      const after=Math.hypot(e.clientX-other.x,e.clientY-other.y);
      slide(dx/2,dy/2);
      game.combat_camera?.(4,(before-after)*.05,0);
    }
    point.x=e.clientX;
    point.y=e.clientY;
  });
  const lift=e=>{
    const point=touches.get(e.pointerId);
    touches.delete(e.pointerId);
    if(point && e.type==='pointerup' && !point.moved && fighting() && !blocked()) press(e);
  };
  window.addEventListener('pointerup',lift);
  window.addEventListener('pointercancel',lift);
  window.addEventListener('keyup',e=>{
    held.delete(e.code);
    if(e.key==='Meta') held.clear();
    if(e.key==='Alt') document.body.classList.toggle('details',false);
  });
  window.addEventListener('blur',releaseKeys);
}
