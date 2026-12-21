import { get, node, set } from '../state.js?v=32';
import { costs, element, masteryOf, previewPower, readProgram, spellRole, states } from './spell_rules.js?v=32';
import { spellArt } from './spell_art.js?v=32';
import { spellGrid } from './spell_grid.js?v=32';
import { rehearsal } from './spell_rehearsal.js?v=32';

function effectLabel(op,damage) {
  const who=op.self?'Self ':'';
  switch(op.op) {
    case 'ConsumeState':return who+(damage && !op.self?'Spend ':'Clear ')+op.mark;
    case 'ApplyState':return who+op.mark;
    case 'Teleport':return 'Blink';
    case 'PlaceCairn':return 'Place cairn';
    default:return who+op.op+' '+op.n;
  }
}
function reaction(op,damage,kit,select) {
  if(!op.mark) return node('span',effectLabel(op,damage));
  const b=node('button',effectLabel(op,damage));
  const state=states[op.mark];
  b.style.setProperty('--flag',state.color);
  b.title=state.hint;
  const popup=get('state-popup');
  function open(held) {
    if(!held && popup.dataset.held==='true') return;
    popup.dataset.held=String(held);
    popup.hidden=false;
    set('state-name',op.mark);
    set('state-description',state.hint+(damage && op.op==='ConsumeState' && !op.self?' This spell spends it for +25%.':''));
    const related=kit.filter(s=>readProgram(s)?.some(e=>e.mark===op.mark));
    get('state-links').replaceChildren(...related.map(s=>{
      const link=node('button',s.name);
      link.dataset.element=s.branch;
      link.onclick=()=>select(s.id);
      return link;
    }));
    get('state-close').onclick=()=>{b.focus();dismiss();};
  }
  b.onpointerenter=b.onfocus=()=>open(false);
  b.onpointerleave=b.onblur=()=>{if(popup.dataset.held!=='true') dismiss();};
  b.onclick=()=>open(true);
  return b;
}
function dismiss() {
  const popup=get('state-popup');
  if(popup.hidden) return false;
  popup.hidden=true;
  popup.dataset.held='false';
  return true;
}

function readout(value,ops) {
  const labels=[];
  if(value.hit) {
    const steps=[value.damage,value.base];
    if(value.burst!==value.base) steps.push(value.burst);
    if(value.hit!==value.burst) steps.push(value.hit);
    labels.push(steps.join(' → ')+' damage');
  }
  for(const aid of value.aid) labels.push((aid.self?'Self +':'+')+aid.value+(aid.op==='Heal'?' HP':' shield'));
  return labels.join(' · ') || ops.map(op=>effectLabel(op,false)).join(' · ');
}

export function inspector(select) {
  const level=get('mastery-range'), facing=get('aim-facing'), options=get('mark-options');
  const stage=rehearsal(), marks=new Set();
  const grid=spellGrid(data=>{board=data;power();});
  let s,board,owner,hero,rehearsing;
  function reset() {
    if(!s) return;
    level.value=masteryOf(hero,s);
    rehearsing=false;
  }
  function power() {
    if(!s) return;
    const mastery=Number(level.value),boost=hero.stats?.damage_pct ?? 0;
    const value=previewPower(s,{mastery,power:boost,marks:[...marks],facing:Number(facing.value)});
    set('mastery-value',mastery+'%');
    const hint=[];
    const ops=readProgram(s);
    if(value) {
      if(value.damage) hint.push('Power +'+boost+'%',value.spent.length?'Marks +'+value.spent.length*25+'%':'Before resistance');
      if(value.aid.length) hint.push(s.branch===4?'Flat aid':'Half mastery','Before caps');
      if(!value.damage && !value.aid.length) hint.push('Positioning and states only');
    }
    get('power-inputs').hidden=!value?.damage;
    set('power-hint',value?[rehearsing?'Preview':'Hero stats',...hint].join(' · '):'Effect not estimated');
    set('power-value',value?readout(value,ops):s.summary);
    stage.show(s,board,value);
  }
  level.oninput=()=>{rehearsing=true;power();};
  get('mastery-reset').onclick=()=>{reset();power();};
  facing.onchange=power;
  function show(spell,player,kit,rank) {
    const same=spell===s && owner===player.char_id;
    s=spell;
    hero=player;
    owner=player.char_id;
    dismiss();
    if(!same) {
      marks.clear();
      facing.value='0';
    }
    if(!same || !rehearsing) reset();
    const ops=readProgram(s), damaging=ops?.some(op=>op.op==='Damage');
    const panel=get('spell-anatomy');
    panel.dataset.element=s.branch;
    spellArt(get('anatomy-icon'),s.id);
    set('anatomy-type',element(s)+' · '+spellRole(s)+(s.unlock_level>rank?' · Locked Lv '+s.unlock_level:''));
    set('anatomy-name',s.name);
    set('anatomy-cost',costs(s));
    set('anatomy-limit','Cooldown '+s.cooldown+' · '+s.casts_per_turn+' per turn');
    set('mastery-label',s.branch===4?'Utility':s.element+' mastery');
    level.disabled=get('mastery-reset').disabled=s.branch===4 || !ops;
    get('anatomy-ops').replaceChildren(...(ops?.map(op=>reaction(op,damaging,kit,select)) ?? [node('span',s.summary)]));
    const spend=ops?.filter(op=>!op.self && op.op==='ConsumeState' && damaging) ?? [];
    options.replaceChildren(...spend.map(({mark})=>{
      const b=node('button',mark+' +25%');
      b.title='Model a target with '+mark;
      const paint=()=>b.setAttribute('aria-pressed',String(marks.has(mark)));
      b.onclick=()=>{
        if(marks.has(mark)) marks.delete(mark);
        else marks.add(mark);
        paint();
        power();
      };
      paint();
      return b;
    }));
    grid(s);
  }
  return {show,frame:stage.frame,dismiss};
}
