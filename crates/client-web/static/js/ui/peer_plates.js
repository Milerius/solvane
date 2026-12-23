// Earned ornaments and titles over nearby players (ADR-0042). Rust projects the
// heads and passes catalog codes. The lore pack turns a code into art and words.
import { bus, get, move } from '../state.js?v=32';
import { exploring } from './nameplate.js?v=32';
import { nameplate } from './ornaments.js?v=32';

export function peerPlates(game,store) {
  const layer=get('peer-plates'), plates=new Map();
  function clear(kept) {
    for(const [id,{plate}] of plates) if(!kept?.has(id)) {
      plate.remove();
      plates.delete(id);
    }
  }
  // A new language or a late pack changes every title at once.
  bus.on('Prestige',()=>clear());
  return ()=>{
    const seen=new Set();
    if(exploring()) for(const row of game.peer_plates().split('\n')) {
      if(!row) continue;
      const [id,x,y,ornament,title,...name]=row.split(' '), look=[ornament,title,...name].join(' ');
      let worn=plates.get(id);
      if(worn?.look!==look) {
        worn?.plate.remove();
        const words=store.worn('title',title);
        worn={look,plate:nameplate({ornament:store.worn('ornament',ornament),name:name.join(' '),title:words && store.name('title',words)})};
        plates.set(id,worn);
        layer.append(worn.plate);
      }
      seen.add(id);
      move(worn.plate,'translate('+x+'px,'+y+'px) translate(-50%,-100%)');
    }
    clear(seen);
  };
}
