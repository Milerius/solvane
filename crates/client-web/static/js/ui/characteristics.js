import { get, node, set, tr } from '../state.js?v=30';
import { elements, studioWords, ui, words } from './catalog.js?v=30';
import { icon, tip } from './atelier_icons.js?v=30';
import { pressed } from './widgets.js?v=30';
import { equipmentSets, itemsById } from '../api.js?v=30';
import { worn } from './paperdoll.js?v=30';

const kinds=['vitality','initiative','lock','dodge','solar','tide','gale','root','power'];
const fields=['max_hp','initiative','lock','dodge','solar_pct','tide_pct','gale_pct','root_pct','damage_pct'];
const sources=()=>['base','bagGear','set','charm','total'].map(ui);
const gains=[5,3,2,2,2,2,2,2,1];
const names=()=>[ui('vitality'),ui('initiative'),words()[10],words()[11],...elements.map(tr),studioWords()[2]];
const tones=['#ff9953','#5ddfff','#87ecb8','#dabb78'];
const baseInitiative=[42,54,46,40,48,0,58];
const blocked=[['tide'],['root'],['gale'],['gale'],['gale'],[],['root']];
const sum=(list,fn)=>list.reduce((total,x)=>total+fn(x),0);

function contribution(stats,key) {
  if(!stats) return 0;
  const i=fields.indexOf(key)-4;
  if(i>=0 && i<4) return (stats.elements?.[i] ?? stats[key] ?? 0)+(stats.mastery ?? 0);
  return stats[key] ?? 0;
}

// gear_bonus includes active set tiers. The sheet's total is authoritative,
// including native class stats, investment, and the server's caps.
export function breakdown(hero,key) {
  const gear=worn(hero), total=hero.stats[key] ?? '?';
  const charm=contribution(hero.stat_bonuses,key);
  if(total==='?' || gear.some(id=>id && !itemsById.has(id))) {
    return ['?','?','?',hero.stat_bonuses?charm:'?',total];
  }
  const bonuses=equipmentSets.flatMap(s=>{
    const count=s.pieces.filter(id=>gear.includes(id)).length;
    return (s.thresholds ?? [s.two_piece,s.three_piece]).slice(0,Math.max(0,count-1));
  });
  const tier=sum(bonuses,b=>contribution(b,key));
  const individual=sum(gear,id=>contribution(itemsById.get(id)?.stats,key));
  const equipment=hero.gear_bonus?contribution(hero.gear_bonus,key):individual+tier;
  const i=fields.indexOf(key);
  const capped=({ap:10,mp:6,damage_pct:50})[key]===total || (i>=4 && i<8 && total===150);
  let base=total-equipment-charm;
  if(capped) base=key==='ap'?6:key==='mp'?3:spent(hero,i)*gains[i];
  const known=tier<=equipment && (!hero.version || equipmentSets.length || !equipment);
  return [base>=0?base:'?',known?equipment-tier:'?',known?tier:'?',charm,total];
}
function spent(hero,i) {
  if(i!==1) return hero.allocated_stats[kinds[i]] ?? 0;
  const start=baseInitiative[hero.appearance_bytes[0]];
  return Math.max(0,Math.floor(((hero.stats.initiative ?? start)-start)/3));
}
export function allowance(hero,i) {
  // Existing Power allocations are visible, but the live writer rejects Power.
  if(kinds[i]==='power') return 0;
  const limit=i===0?Infinity:i<=3?20:50;
  if(blocked[hero.appearance_bytes[0]]?.includes(kinds[i])) return 0;
  return Math.max(0,Math.min(hero.allocated_stats.unspent_points,limit-spent(hero,i)));
}
const help=values=>sources().map((key,i)=>key+' '+values[i]).join(' · ');
function meter(n,max,title) {
  const root=tip(node('span','','dual-meter'),title+' · Scale 0 to '+max+'%'), track=node('span','','track');
  const fill=node('i','');
  fill.style.width=Math.min(100,n*100/max)+'%';
  track.append(fill);
  root.tabIndex=0;
  root.append(track,node('b',n+'%'+(n>max?'↑':'')));
  return root;
}
function dashboard(hero,preview={}) {
  const stats=hero.stats;
  const value=key=>stats[key]===undefined?'?':stats[key]+(preview[key] ?? 0);
  const explain=key=>help(breakdown(hero,key))+(preview[key]?' · Preview +'+preview[key]:'');
  get('stat-vitals').replaceChildren(...['max_hp','ap','mp','lp'].map((key,i)=>{
    const row=tip(node('div',''),explain(key)), orb=node('b',value(key),'orb');
    orb.style.setProperty('--tone',['#db3847','#ee9826','#2cbd8b','#238ddc'][i]);
    row.append(orb,node('small',tr(i?'combat_'+key:'hud_hp')));
    return row;
  }));
  get('summary').replaceChildren(...fields.slice(1,4).map((key,i)=>{
    const row=tip(node('span',names()[i+1]+' '),explain(key));
    row.append(node('b',value(key)));
    return row;
  }));
  const header=node('div','');
  header.append(...['element','mastery','resistance'].map(key=>node('span',ui(key))));
  get('masteries').replaceChildren(header,...elements.map((label,i)=>{
    const row=node('div',''), name=node('span','','row'), key=fields[4+i];
    const resist=stats.resist?.[i] ?? 0;
    row.style.setProperty('--e',tones[i]);
    name.append(icon(['sun','water','wind','leaf'][i]),tr(label));
    row.append(name,meter(preview[key]?Math.min(150,value(key)):value(key),150,explain(key)),meter(resist,60,tr(label)+' resistance · '+resist+'%'));
    return row;
  }));
}
function paintSources(hero) {
  const table=node('table','','sources');
  function row(tag,values) {
    const line=node('tr','');
    line.append(...values.map(v=>node(tag,v)));
    table.append(line);
  }
  row('th',[ui('stat'),...sources()]);
  const labels=[...names(),'AP','MP','LP'];
  [...fields,'ap','mp','lp'].forEach((key,i)=>row('td',[labels[i],...breakdown(hero,key)]));
  get('sources').replaceChildren(table,node('small',ui('sourceNote')));
}

function presets(hero) {
  const list=get('presets'), count=hero.allocated_stats.unspent_points;
  list.replaceChildren(node('p',ui('previewBuild')));
  for(const [label,a,b] of [['Tideweaver',5,3],['Ironbark',0,2],['Emberwind',4,6]]) {
    const button=node('button',label);
    const first=Math.min(Math.ceil(count*2/3),allowance(hero,a));
    const second=Math.min(count-first,allowance(hero,b));
    const text=[[a,first],[b,second]].filter(([,n])=>n).map(([i,n])=>names()[i]+' +'+n*gains[i]).join(' · ');
    button.append(node('small',text || ui('noPoints')));
    button.disabled=!(first || second);
    button.onclick=()=>{
      dashboard(hero,{[fields[a]]:first*gains[a],[fields[b]]:second*gains[b]});
      pressed(list,Array.from(list.children).indexOf(button));
    };
    list.append(button);
  }
  const reset=node('button',ui('restoreBuild'));
  reset.append(icon('reset'));
  reset.onclick=()=>{dashboard(hero);pressed(list,-1)};
  list.append(reset);
}

export function characteristics(hero,allocate,busy) {
  const badge=get('point-badge'), tabs=get('stat-tabs'), select=get('attribute');
  const count=hero.allocated_stats.unspent_points;
  const id=hero.realm_id+'.'+hero.char_id;
  const same=select.dataset.hero===id;
  let index=same?+select.value:0;
  select.dataset.hero=id;
  badge.hidden=!count;
  badge.textContent='+'+count+' '+ui('points');
  set('remaining',count);
  set('point-banner',ui('unspent'));
  select.replaceChildren(...names().map((label,i)=>{
    const unit=i===0?tr('hud_hp'):i>=4?'% '+ui('mastery').toLocaleLowerCase():label;
    const locked=blocked[hero.appearance_bytes[0]]?.includes(kinds[i]);
    const power=kinds[i]==='power';
    const note=power?ui('legacy'):locked?ui('notForOrder'):'+'+gains[i]+' '+unit+' '+ui('rate');
    const option=node('option',label+' · '+note);
    option.disabled=!!locked || power;
    option.value=String(i);
    return option;
  }));
  function choose(i) {
    index=i;
    select.value=String(i);
    const parts=breakdown(hero,fields[i]), max=allowance(hero,i);
    get('stat-parts').replaceChildren(...sources().flatMap((name,j)=>{
      const pill=node('span','');
      pill.append(node('small',name),node('b',parts[j]+(i>=4?'%':'')));
      return j?[j===4?'=':'+',pill]:[pill];
    }));
    get('character-stats').replaceChildren(...[1,5,10,'max'].map(amount=>{
      const points=amount==='max'?max:Math.min(amount,max);
      const button=node('button',amount==='max'?ui('max'):'+'+amount);
      button.dataset.stat=kinds[i];
      button.dataset.amount=String(amount);
      button.disabled=busy() || !points || document.body.classList.contains('walking');
      button.dataset.limit=String(max);
      tip(button,'Spend '+points+' '+ui('points')+' · '+names()[i]);
      button.onclick=()=>allocate(kinds[i],points);
      return button;
    }));
    const hint=count && !max?ui('limit'):max?ui('spendNow').replace('{n}',max):ui('noPoints');
    get('allocation-hint').replaceChildren(node('small',spent(hero,i)+' '+ui('points')+' '+ui('spent')),node('small',hint));
  }
  select.onchange=()=>choose(Number(select.value));
  function page(i) {
    tabs.dataset.active=String(i);
    pressed(tabs,i);
    ['allocation','sources','presets'].forEach((key,j)=>get(key).hidden=i!==j);
    dashboard(hero);
    if(i===1) paintSources(hero);
    if(i===2) presets(hero);
  }
  Array.from(tabs.children).forEach((button,i)=>button.onclick=()=>page(i));
  choose(index);
  page(same?Number(tabs.dataset.active):0);
}
