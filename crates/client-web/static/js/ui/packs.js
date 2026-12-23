import { blockingDialog } from './atelier_wm.js?v=32';
import { portrait } from './bestiary.js?v=32';
import { elements } from './catalog.js?v=32';
import { attr, bus, fighting, get, inWorld, node, tr, visible } from '../state.js?v=32';

export const OFF=255, CHAMBER=254;
const champions=['','Gildwing the First','Bramblemaw the Untamed','Vesper the Unrung',
  'Pendulum-Seven','Skerry the Salt-Crowned'];
const roles=['role_pursuer','role_skirmisher','role_protector','role_controller'];
const bosses=[11,12];
// Role, then the elements a species resists best and worst, by MobKind code.
// fight_camera_test.mjs compares every row with sim-core's species.rs.
export const traits=[[0,0,1],[1,1,3],[3,3,0],[0],[1,2,1],[3,3,0],[2,3,0],[0,0,1],[0,0,1],[2,3,1],[2,0,2],[3,1,0],
  [3],[2,0,2],[3,1,3],[0,3,0],[1]];

// "★Name level species health". Older rooms send fewer numbers.
export function roster(info) {
  const [name,...lines]=info.trim().split('\n');
  const [xp=0,level]=(lines.pop() ?? '').split(' ').map(Number);
  const members=lines.map(line=>{
    const [,star,title,...numbers]=/^(★?)(.*?)(?: (\d+))?(?: (\d+))?(?: (\d+))?$/.exec(line);
    const [rank,kind,hp]=numbers.map(n=>n && Number(n));
    return {star:!!star,title,rank,kind,hp};
  });
  return {name,members,xp,level};
}

function pips(kind) {
  const box=node('span','','pips'), [role,strong,weak]=traits[kind];
  box.append(node('i',tr(roles[role]),'role'));
  for(const [element,mark,key] of [[strong,'▲','fight_resist'],[weak,'▼','fight_weak']]) {
    if(element===undefined) continue;
    const pip=node('i',mark+' '+tr(elements[element]),'element');
    pip.dataset.element=element;
    pip.title=tr(key)+' · '+tr(elements[element]);
    attr(pip,'aria-label',pip.title);
    box.append(pip);
  }
  return box;
}

function member({star,title,rank,kind,hp},leads) {
  const row=node('li',''), boss=bosses.includes(kind);
  if(kind!==undefined) row.append(portrait({id:kind,name:title}));
  if(leads || boss) {
    const crown=node('b','♛','crown');
    crown.title=tr(boss?'pack_boss':'pack_leader');
    attr(crown,'aria-label',crown.title);
    row.append(crown);
  }
  row.append(node('span',(star?'★ ':'')+title),
    node('small',[rank && ' · '+tr('chars_level_short')+' '+rank,hp && ' · '+hp+' '+tr('hud_hp')].filter(Boolean).join('')));
  if(traits[kind]) row.append(pips(kind));
  return row;
}

export function packCard(game,id,tip,expected) {
  const pack=roster(game.patrol_info(id)), chamber=id===CHAMBER;
  const [,stars=0,,,,,,champion]=game.pack_status?.(id) ?? [];
  const list=node('ul','');
  list.append(...pack.members.map((one,i)=>member(one,!i && pack.members.length>1)));
  tip.replaceChildren(node('strong',pack.name));
  if(champion) tip.append(node('mark','✦ Archmonster · '+(champions[champion] ?? pack.name)));
  tip.append(list);
  // The chamber draws four, five and six bodies. Only the listed ones fight.
  const onlookers=chamber?3+(game.room_stats()[0]&3)-pack.members.length:0;
  if(onlookers>0) tip.append(node('small','+'+onlookers+' '+tr('pack_onlookers')));
  tip.append(node('b',[tr('pack_total_level')+' '+(pack.level || 1+Math.floor(id/2)),pack.xp && expected+' +'+pack.xp].filter(Boolean).join(' · ')));
  if(!chamber) tip.append(node('small','★'.repeat(stars)+'☆'.repeat(3-stars)+'   +'+stars*5+'% XP'));
}

let chase, joining=false, limit=0, due=0;
/** Walk up to a pack, then fight it. A join never turns into a private fight. */
export function approach(id,join=false) {
  chase=id;
  joining=join;
  due=0;
  limit=performance.now()+20000;
}
function shut() {
  const wheel=get('pack-wheel');
  if(wheel.hidden) return false;
  wheel.hidden=true;
  get('world-canvas').focus();
  return true;
}

// Steering cancels the walk to a pack. An open wheel takes the menu keys. Any
// other key closes it and keeps its own meaning, so E and F still engage.
export function wheelKey(e) {
  if(/^(?:Key[WASDEF]|Arrow)/.test(e.code)) chase=undefined;
  const wheel=get('pack-wheel');
  if(wheel.hidden) return false;
  const turn=e.code==='Tab' || e.code?.startsWith('Arrow'), press=['Enter','NumpadEnter','Space'].includes(e.code);
  const leave=e.code==='Escape' || e.key==='Escape';
  if(leave || !turn && !press) shut();
  if(!leave && !turn && !press) return false;
  e.stopImmediatePropagation();
  if(!press) e.preventDefault();
  if(turn) [...wheel.children].find(button=>button!==document.activeElement).focus();
  return true;
}

// One press on a pack opens two choices at the pointer. Rust has already
// decided what the press hit and has left the hero where they stand.
export function packWheel(game,inspect) {
  const wheel=get('pack-wheel'), canvas=get('world-canvas'), [engage,codex]=wheel.children;
  let id=OFF;
  chase=undefined;
  window.addEventListener('pointerdown',e=>{
    if(wheel.contains(e.target)) return;
    shut();
    chase=undefined;
    if(e.target!==canvas || e.button!==0 || !inWorld() || fighting() || blockingDialog()) return;
    id=game.patrol_hover();
    if(id===OFF) return;
    for(const [button,key] of [[engage,'pack_engage'],[codex,'pack_inspect']]) {
      button.lastElementChild.textContent=tr(key);
      button.title=tr(key);
    }
    attr(wheel,'aria-label',tr('pack_actions'));
    const inset=(at,size)=>Math.max(100,Math.min(at,size-100))+'px';
    wheel.style.left=inset(e.clientX,innerWidth);
    wheel.style.top=inset(e.clientY,innerHeight);
    wheel.hidden=false;
    bus.emit('AudioCue','ui_bell_confirm');
    engage.focus();
  });
  wheel.oncontextmenu=e=>{
    e.preventDefault();
    shut();
  };
  engage.onclick=()=>{
    shut();
    approach(id);
  };
  codex.onclick=()=>{
    const [leader]=roster(game.patrol_info(id)).members, champion=game.pack_status?.(id)?.[7];
    shut();
    inspect({id:champion?16+champion:leader?.kind});
  };
  // Walk up to the pack, then fight. A roaming pack is followed as it moves.
  return (active,now=performance.now())=>{
    if(active) {
      chase=undefined;
      visible(wheel,false);
    }
    if(chase===undefined || now<due) return;
    due=now+400;
    const gone=joining && !game.pack_status(chase)[4];
    if(gone || now>limit || blockingDialog() || !game.online() || game.engage(chase)) chase=undefined;
  };
}
