// The worn ornament, title and Trivet hat over the traveling hero and on the sheet.
import { bus, get, inWorld, openDialogs, sessionState, visible } from '../state.js?v=32';
import { nameplate } from './ornaments.js?v=32';

const near=7.5, far=25, home=15.5, focal=Math.tan(17*Math.PI/180);
// ponytail: the exploration camera is mirrored here, since Rust exports no hero
// head point and the WASM budget has no room for one. It follows the wheel, the
// zoom buttons and the hall's tilted frame. Its ceiling is a few pixels of drift
// while the camera eases. Export the projected head once the bundle has space.
export function headLine(distance,pitch,metres=.75) {
  return .5-metres*Math.cos(pitch)/(distance-metres*Math.sin(pitch))/focal/2;
}

/** Nothing covers the open world: no fight, wardrobe, flight, map or dialog. */
export const exploring=()=>inWorld() && !document.body.matches('.combat,.fitting,.arriving')
  && get('combat-result').hidden && !get('map').classList.contains('visible') && openDialogs().next().done;

export function heroPlates(game,store) {
  const plate=get('hero-plate'), sheet=get('sheet-plate'), canvas=get('world-canvas');
  let distance=home, pose, drawn, top;
  const zoom=metres=>{distance=Math.min(far,Math.max(near,distance+metres))};
  canvas.addEventListener('wheel',e=>{
    if(!document.body.matches('.combat,.fitting') && openDialogs().next().done) {
      zoom(Math.max(-3,Math.min(3,e.deltaY*(e.deltaMode?.35:.011))));
    }
  },{passive:true});
  get('plus').addEventListener('click',()=>zoom(-1.5));
  get('minus').addEventListener('click',()=>zoom(1.5));
  get('reset').addEventListener('click',()=>{distance=home});
  bus.on('ListenerChanged',next=>{pose=next});
  function paint() {
    const hero=sessionState.character, id=store.book?.active_title_id;
    if(!hero) return;
    const look={ornament:hero.active_ornament_id,name:hero.name,hat:hero.active_trivet_hat_id,
      title:hero.active_title && (id?store.name('title',id):hero.active_title)};
    const next=JSON.stringify(look);
    if(next===drawn) return;
    drawn=next;
    const worn=!!(look.ornament || look.title);
    plate.dataset.worn=String(worn);
    plate.replaceChildren(...worn?[nameplate(look)]:[]);
    visible(sheet,!!look.ornament);
    sheet.replaceChildren(...look.ornament?[nameplate(look)]:[]);
  }
  bus.on('Prestige',paint);
  return {
    paint,
    enter() {
      distance=home;
      drawn=pose=undefined;
      paint();
    },
    frame() {
      const show=plate.dataset.worn==='true' && exploring();
      visible(plate,show);
      if(!show) return;
      const hall=game.space()===1, pitch=(hall?44:35.3)*Math.PI/180;
      let line=headLine(distance,pitch,game.mounted?.()?1.65:.75);
      if(hall && pose) line+=Math.min(.34,Math.max(0,(pose.z*Math.cos(pose.yawRad)-5)*.09))/2;
      const next=(Math.max(.06,line)*100).toFixed(2)+'%';
      if(next!==top) plate.style.top=top=next;
    }
  };
}
