import { bus, get, node } from '../state.js?v=30';

let timer;
export function skipIntro() {
  const bars=get('cinematic');
  if(bars.hidden) return false;
  clearTimeout(timer);
  bars.hidden=true;
  return true;
}

export function bossCamera(game) {
  const bars=get('cinematic');
  let previous, music;
  bars.onclick=skipIntro;
  return (turn,phase)=>{
    const mob=turn && game.encounter_id?.();
    const [room,boss]=turn && game.dungeon_stats?.() || [];
    const crown=mob===16 && (boss>0 || room===3);
    const crypt=(mob===14 || mob===15) && (room===3 || game.crypt_room?.()===3);
    const score=crown?16:(mob===14 || mob===15)?14:0;
    if(score!==music) bus.emit('ChamberChanged',music=score);
    const title=phase!==2 && (crown?'Bell-Archon':crypt?'Latchback':'');
    if(title===previous) return;
    previous=title;
    skipIntro();
    if(!title) return;
    bars.replaceChildren(node('small',crown?'Belfry · Spire Crown':'Silent Crypt · Final chamber'),
      node('strong',title),node('span','Skip  [Space / Esc]'));
    bars.hidden=false;
    timer=setTimeout(skipIntro,2500);
  };
}

export function dialogueCamera(game) {
  const dialogs=[get('quest-modal'),get('npc-modal')];
  for(const dialog of dialogs) dialog.addEventListener('close',()=>{
    if(!dialogs.some(d=>d.open)) game.focus_speaker?.(255);
  });
  return site=>game.focus_speaker?.(site);
}
