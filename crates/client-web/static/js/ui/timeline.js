import { attr, bus, get, node, prop, set, text, toggle, tr, visible } from '../state.js?v=32';
import { portrait } from './bestiary.js?v=32';
import { pinFighter } from './inspection.js?v=32';
import { stateIcons } from './states.js?v=32';
import { sigil } from './widgets.js?v=32';

const FULL=450;

function card(game) {
  const row=node('li',''), button=node('button','','fighter');
  const id=()=>+row.dataset.unit;
  button.append(node('span','','face'),node('i','','life'),node('i','','guard'),node('span','','order'),
    node('span','','tag'),node('span','','clock'),node('span','','states'),node('span','','who'));
  button.children[7].append(node('b',''),node('small',''),node('small','','points'));
  const point=()=>game.combat_card?.(id(),false), leave=()=>game.combat_card?.(255,false);
  button.onpointerenter=button.onfocus=point;
  button.onpointerleave=button.onblur=leave;
  button.onclick=event=>{
    // The second press of a double click only moves the lens.
    if(event?.detail>1) return;
    const [,,,mine,spell]=game.combat_stats();
    if(!mine || spell===255) return pinFighter(game,id());
    // An illegal target keeps the spell armed, exactly like a board press.
    if(!game.combat_card(id(),true)) bus.emit('AudioCue','ui_wood_deny');
  };
  button.ondblclick=()=>game.combat_camera?.(3,id(),0);
  button.onkeydown=event=>{
    const step={ArrowDown:1,ArrowRight:1,ArrowUp:-1,ArrowLeft:-1}[event.code];
    if(!step) return;
    event.preventDefault();
    event.stopPropagation();
    const cards=Array.from(row.parentElement.children), at=cards.indexOf(row);
    cards[(at+step+cards.length)%cards.length].firstElementChild.focus();
  };
  row.append(button);
  return row;
}

function face(el,unit) {
  const key=unit[29]<255?'mob'+unit[29]:'order'+unit[31];
  if(el.dataset.face===key) return;
  el.dataset.face=key;
  el.replaceChildren(unit[29]<255?portrait({id:unit[29],name:'?'}):sigil(unit[31]??0));
}

// The room freezes the order for the whole fight. Living fighters keep it and
// the defeated move to the end, so the next actor is always one card away.
export function timeline(game) {
  const line=get('initiative');
  let deadline, seconds, active, mine;
  function paint({phase,local,acting,playback,order,ready}) {
    const units=new Map(order.map(id=>[id,game.combat_unit(id)]).filter(([,unit])=>unit[1]));
    const living=[...units.keys()].filter(id=>units.get(id)[0]);
    const rows=living.concat([...units.keys()].filter(id=>!units.get(id)[0]));
    const now=phase===1?Math.max(0,living.indexOf(acting)):0;
    active=undefined;
    rows.forEach((id,index)=>{
      if(!line.children[index]) line.append(card(game));
      const row=line.children[index];
      const unit=units.get(id), [hp,max,shield,ap,mp]=unit, ally=!!unit[7];
      const [art,life,guard,number,tag,,states,who]=row.firstElementChild.children;
      const consent=phase===0 && ally && ready&(1<<id), name=game.combat_name(4+id);
      const place=hp?(living.indexOf(id)-now+living.length)%living.length+1:0;
      const rank=unit[33]??0;
      prop(row.dataset,'unit',id);
      for(const [key,on] of [['friend',ally],['foe',!ally],['acting',phase===1 && id===acting],['fallen',!hp],
        ['summon',ally && !!unit[30]],['leader',rank>=8],['champion',(rank&7)>0]]) toggle(row,key,on);
      if(phase===1 && id===acting) active=row;
      face(art,unit);
      for(const [bar,part] of [[life,hp/max],[guard,Math.min(1,shield/max)]]) {
        const value=Math.round(100*part)+'%';
        if(bar.dataset.part!==value) {
          bar.dataset.part=value;
          bar.style.setProperty('--life',value);
        }
      }
      visible(guard,shield);
      text(number,place || '×');
      text(tag,consent?'✓':phase===1 && place===2?tr('fight_next'):'');
      const titles=stateIcons(states,unit,3), vitality=hp+'/'+max+(shield?' +'+shield:'');
      text(who.children[0],(consent?'✓ ':local===id?'◆ ':'')+name);
      text(who.children[1],vitality);
      text(who.children[2],hp?ap+' '+tr('combat_ap')+' · '+mp+' '+tr('combat_mp'):tr('fight_defeated'));
      const label=[name,vitality,...titles].join(' · ');
      prop(row,'title',label);
      attr(row.firstElementChild,'aria-label',(place?place+' · ':'')+label);
      if(phase===1 && id===acting) attr(row.firstElementChild,'aria-current','step');
      else if(row.firstElementChild.getAttribute('aria-current')) row.firstElementChild.removeAttribute('aria-current');
    });
    while(line.children.length>rows.length) line.lastElementChild.remove();
    // Rust counts the announced ticks down, also while an enemy round plays.
    const ticks=phase===1 && !playback?game.turn_clock?.() ?? 0:0;
    deadline=ticks?performance.now()+ticks*100:undefined;
    mine=local===acting;
    if(!ticks) seconds=undefined;
    for(const row of line.children) {
      const timed=ticks && row===active;
      toggle(row,'timed',timed);
      if(!timed) for(const key of ['late','urgent']) toggle(row,key,false);
    }
  }
  function tick() {
    if(deadline===undefined || !active) return;
    const left=Math.max(0,Math.ceil((deadline-performance.now())/1000));
    if(left===seconds) return;
    if(left===5 && seconds>5 && mine) bus.emit('AudioCue','ui_bell_confirm');
    seconds=left;
    active.style.setProperty('--clock',(1000*left/FULL).toFixed(1)+'%');
    toggle(active,'late',left<=10);
    toggle(active,'urgent',left<=5);
    text(active.firstElementChild.children[5],left);
  }
  return {paint,tick};
}

const read=key=>{try { return localStorage.getItem(key); } catch { return null; }};
const save=(key,value)=>{try { localStorage.setItem(key,value); } catch { /* Session only. */ }};

// The profile code of `Camera::profile`, in the same order.
const profiles=['tight','soft','lock'];
export function followProfile(game,next=(+get('follow-active').dataset.profile+1)%3) {
  const button=get('follow-active');
  game.combat_camera?.(2,next,0);
  save('solvane.lens',next);
  prop(button.dataset,'profile',next);
  prop(button,'title',tr('fight_follow_'+profiles[next])+' [V]');
  attr(button,'aria-label',button.title);
}

// Each fight starts with a clean lens. Restore the player's own choices.
export function timelineTools(game) {
  const section=get('timeline'), fold=get('timeline-fold'), recenter=get('recenter');
  get('follow-active').onclick=()=>followProfile(game);
  recenter.onclick=()=>game.combat_camera?.(1,0,0);
  fold.onclick=()=>{
    const compact=!section.classList.contains('compact');
    toggle(section,'compact',compact);
    save('solvane.timeline',compact?'compact':'full');
    attr(fold,'aria-expanded',!compact);
  };
  return ()=>{
    const compact=read('solvane.timeline')==='compact', saved=profiles[read('solvane.lens')]?+read('solvane.lens'):0;
    toggle(section,'compact',compact);
    attr(fold,'aria-expanded',!compact);
    prop(fold,'title',tr('fight_fold'));
    attr(fold,'aria-label',fold.title);
    text(recenter.lastElementChild,tr('fight_recenter')+' (C)');
    set('timeline-title',tr('fight_timeline'));
    followProfile(game,saved);
  };
}

// One line over the board for 850 ms. It ends on the frame clock and never
// takes the pointer. A new turn replaces the last one at once.
export function turnBanner(game) {
  const box=get('turn-flash');
  let last, until;
  function clear() {
    last=undefined;
    visible(box,false);
  }
  function paint({turn,phase,local,acting,mine}) {
    if(phase!==1) return clear();
    const key=turn+':'+acting;
    // The last action of the hero may still play after the turn has passed.
    if(key===last || acting===local && !mine) return;
    last=key;
    const ally=!!game.combat_unit(acting)[7];
    prop(box,'className',mine?'mine':ally?'ally':'foe');
    box.replaceChildren(node('b',mine?tr('combat_your_turn'):tr('fight_turn_of').replace('{name}',()=>game.combat_name(4+acting))));
    until=performance.now()+850;
    visible(box,true);
  }
  return {paint,clear,tick:()=>{if(!box.hidden && performance.now()>=until) visible(box,false);}};
}
