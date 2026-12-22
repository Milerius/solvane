import { get, node, prop, set, text, toggle, tr, visible } from '../state.js?v=32';
import { catalog } from './catalog.js?v=32';
import { timeline } from './timeline.js?v=32';

const policies=['Open','Friends','Invite only','Closed'];
const champions=['','Gildwing the First','Bramblemaw the Untamed','Vesper the Unrung',
  'Pendulum-Seven','Skerry the Salt-Crowned'];

function action(label,fn) {
  const button=node('button',label);
  button.onclick=fn;
  return button;
}

function hostControls(game,box,access,watch,track,tier,companion,host) {
  box.replaceChildren();
  const mob=game.encounter_id?.();
  const policy=policies[access];
  if(tier) {
    const button=action('Bonus · '+(track?'Materials':'XP'),()=>game.host_action(6,track?0n:1n));
    button.disabled=!host || game.dungeon_stats?.()[0]>1;
    box.append(button);
  }
  if(mob===undefined || [6,14,15,16].includes(mob)) return;
  if(!host) return box.append(node('span',policy+' · Spectators '+(watch?'on':'off')));
  const admission=action('Allies · '+policy,()=>game.host_action((access+1)%4,BigInt(watch)));
  admission.title='Open, Friends, Invite only or Closed. Friends require an invitation.';
  const viewers=action('Spectators · '+(watch?'On':'Off'),()=>game.host_action(access,watch?0n:1n));
  viewers.setAttribute('aria-pressed',String(!!watch));
  const guest=node('input','');
  guest.placeholder='Hero ID';
  guest.inputMode='numeric';
  guest.setAttribute('aria-label','Saved character ID');
  const invite=action('Invite',()=>{
    if(!/^[1-9]\d{0,19}$/.test(guest.value) || BigInt(guest.value)>18446744073709551615n) {
      guest.focus();
      return;
    }
    game.host_action(4,BigInt(guest.value));
    guest.value='';
  });
  box.append(admission,viewers);
  if(access===1 || access===2) box.append(guest,invite);
  if(companion) return box.append(action('Dismiss ally',()=>game.host_action(5,255n)));
  const classes=node('select','');
  classes.setAttribute('aria-label','Add a companion');
  classes.append(node('option','+ Companion'));
  for(const [id,order] of catalog) {
    const option=node('option',order.name());
    option.value=id;
    classes.append(option);
  }
  classes.onchange=()=>{
    if(classes.selectedIndex>0) game.host_action(5,BigInt(classes.value));
    classes.selectedIndex=0;
  };
  box.append(classes);
}

// Sturdy orders take the pads nearest to the enemy, the others the farthest.
const FRONT=[0,3,6];
const span=(a,b)=>Math.abs(a%13-b%13)+Math.abs(Math.floor(a/13)-Math.floor(b/13));
export function bestPad(pads,taken,order) {
  const red=pads.slice(6), reach=p=>Math.min(...red.map(q=>span(p,q)));
  const free=pads.slice(0,6).filter(p=>!taken.includes(p));
  free.sort((a,b)=>FRONT.includes(order)?reach(a)-reach(b):reach(b)-reach(a));
  return free[0];
}

export function formation(game) {
  const box=get('admission'), clock=get('deployment-time'), auto=get('auto-place'), go=get('end-turn');
  const fighters=timeline(game);
  let deadline,policyKey,seconds,home,urge;
  auto.onclick=()=>{
    const local=game.combat_stats()[7], pads=Array.from(game.deployment?.() ?? []);
    const units=[0,1,2,3].map(id=>game.combat_unit(id)).filter(u=>u[7]);
    const me=game.combat_unit(local), pad=bestPad(pads,units.map(u=>u[11]).filter(p=>p!==me[11]),me[31]);
    if(pad!==undefined && pad!==me[11]) game.deploy?.(pad);
  };
  function banner(local,ready,order) {
    const cell=game.combat_unit(local)[11], pads=Array.from(game.deployment?.() ?? []);
    const pad=pads.slice(0,6).indexOf(cell)+1;
    const team=order.filter(id=>{const u=game.combat_unit(id);return u[7] && !u[30];});
    home ??= cell;
    set('prepare-count',[pad && tr('fight_pad')+' '+pad+'/6',
      tr('fight_ready_count')+' '+team.filter(id=>ready&(1<<id)).length+'/'+team.length].filter(Boolean).join(' · '));
    text(auto,tr('fight_auto_place'));
    urge=!(ready&(1<<local)) && cell!==home;
    prop(auto,'disabled',!!(ready&(1<<local)));
  }
  function paint({phase,local,acting,pending,enemyPlayback}) {
    const [ticks,ready,access,watch,track,tier,,,...order]=game.formation?.() ?? [];
    const deploying=phase===0;
    visible(clock,deploying);
    visible(box,deploying);
    visible(auto,deploying && game.deployment);
    if(deploying) {
      // Selection changes can repaint the same snapshot between server ticks.
      deadline=Math.min(deadline??Infinity,performance.now()+ticks*100);
      banner(local,ready,order);
    } else {
      deadline=policyKey=seconds=home=urge=undefined;
      toggle(go,'urge',false);
    }
    fighters.paint({phase,local,acting,playback:enemyPlayback,order,ready});
    if(!deploying) return;
    const companion=order.some(id=>{const u=game.combat_unit(id);return u[7] && u[30];});
    prop(clock,'title',companion?tr('fight_swap_hint'):'');
    const key=[access,watch,track,tier,companion,local,game.encounter_id?.()].join();
    if(key!==policyKey) hostControls(game,box,access,watch,track,tier,companion,local===0);
    policyKey=key;
    prop(box,'inert',!!pending);
  }
  function tick() {
    fighters.tick();
    if(deadline===undefined) return;
    const now=Math.max(0,Math.ceil((deadline-performance.now())/1000));
    if(now!==seconds) clock.textContent=now+'s';
    toggle(go,'urge',urge || now<=10);
    seconds=now;
  }
  return {paint,tick};
}

function spectator(game,box,[mob,turn,...actors]) {
  const field=node('div','','public-board');
  for(let i=0;i<actors.length;i+=5) {
    const [actor,job,kind,cell,hp]=actors.slice(i,i+5);
    const dot=node('b',hp?actor+1:'×',kind===255?'friend':'foe');
    dot.style.gridArea=(1+Math.floor(cell/13))+' / '+(1+cell%13);
    dot.title=(catalog.get(job)?.name() ?? 'Monster '+kind)+' · '+hp+' HP';
    field.append(dot);
  }
  box.replaceChildren(node('strong',turn?'Round '+turn+' · Delayed':'Waiting for a completed round'),
    action('Stop watching',()=>game.pack_action(255,true)));
  if(turn) box.append(field);
  box.dataset.mob=mob;
}

export function fightBubble(game) {
  const box=get('fight-bubble');
  let last, next=0;
  return active=>{
    if(active) {
      if(!box.hidden) box.hidden=true;
      last=undefined;
      return;
    }
    const now=performance.now();
    if(now<next) return;
    next=now+100;
    const publicData=game.public_round?.() ?? [];
    const [id,,seats,ticks,join,watch,access]=game.pack_status?.(255) ?? [];
    const key=publicData.length?'watch'+publicData.join():[id,seats,Math.ceil(ticks/10),join,watch,access].join();
    if(key===last) return;
    last=key;
    box.hidden=id===undefined && !publicData.length;
    if(box.hidden) return;
    if(publicData.length) return spectator(game,box,Array.from(publicData));
    box.replaceChildren(node('strong',policies[access]+' · '+seats+'/4'+(ticks?' · '+Math.ceil(ticks/10)+'s':'')));
    if(join) box.append(action('Join Fight',()=>game.pack_action(id,false)));
    if(watch) box.append(action('Spectate',()=>game.pack_action(id,true)));
  };
}

export function packDetails(game,id,tip,name,members,tier,xp,labels) {
  const [,stars=0,,,,,,champion]=game.pack_status?.(id) ?? [];
  tip.replaceChildren(node('strong',name));
  if(champion) tip.append(node('mark','✦ Archmonster · '+(champions[champion] ?? name)));
  for(const member of members) tip.append(node('span',member.replace(/ (\d+)$/,' · Lv $1')));
  tip.append(node('b',labels.level+' '+tier+' · '+labels.expected+' +'+xp),
    node('small','★'.repeat(stars)+'☆'.repeat(3-stars)+'   +'+stars*5+'% XP'));
}
