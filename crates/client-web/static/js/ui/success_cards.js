import { node } from '../state.js?v=32';
import { engraving, withMark } from './gilded.js?v=32';
import { portrait } from './bestiary.js?v=32';
import { itemsById } from '../api.js?v=32';
import { rewardTile } from './items.js?v=32';

export const categories = {
  all: ['All categories','cup'], exploration: ['Exploration','map'], combat: ['Monsters & Families','monster'],
  dungeons: ['Dungeons','dungeon'], professions: ['Professions','work'], chronicles: ['Act I Chronicles','book']
};
export const states = {all:'All',unlocked:'Claimable',locked:'In progress',claimed:'Claimed'};
export const ready = a => a.unlocked_at != null && !a.claimed;
export const status = a => a.claimed ? 'claimed' : ready(a) ? 'unlocked' : 'locked';
export const pool = (rows,category,state='all') => rows.filter(a =>
  (category==='all' || a.category===category) && (state==='all' || status(a)===state));

export function checklist(a, hero, monsters) {
  const m=hero.milestones, done=a.unlocked_at!=null;
  const goal=(label,earned=done)=>({label,earned:done || !!earned});
  const quest=id=>m['quest_done:Q'+id];
  const count=(n,max,label)=>Array.from({length:max},(_,i)=>goal(label+' '+(i+1),n>i));
  if(monsters.length) {
    // The public ledger gives a completion timestamp, not a per-kind kill
    // history. A diamond denotes an objective whose individual state is unknown.
    return monsters.map(monster=>({...goal(monster.name),unknown:!done,monster}));
  }
  switch(a.id) {
    case 'districts': return [...'ABCDEFG'].map(id=>({...goal('District '+id),unknown:!done}));
    case 'prologue': return ['Meet the Elder','Gather samples','Win the Ring','Forge a charm','Board the skiff']
      .map((label,i)=>goal(label,quest('0.'+(i+1))));
    case 'act1': return [goal('Bridge',quest('1.3')),goal('Tide',quest('2.2')),
      goal('Grove',quest('2.4')),goal('Belfry',quest('3.1'))];
    case 'errands': return count(Object.keys(m).filter(k=>/^quest_done:Q\d+\.S/.test(k) && m[k]).length,5,'Errand');
    case 'belfry': return count(m.belfry_room_clear,3,'Chamber').concat(goal('Bell-Archon',m.belfry_cleared));
    case 'skiff': return [goal(a.description,m.dawnbreak_board_skiff)];
    default: return [goal(a.description)];
  }
}

function medal(icon, monster) {
  const rim=node('div','','success-medal');
  rim.append(monster ? portrait(monster) : engraving(icon));
  return rim;
}

function rewards(a) {
  const bar=node('div','','success-rewards');
  if (a.xp) bar.append(withMark(node('b','+'+a.xp+' XP'),'xp'));
  if (a.sunmarks) bar.append(withMark(node('b','+'+a.sunmarks+' Sunmarks'),'coin'));
  // Only a published grant can put an item on this reward ribbon.
  for(const id of a.reward_items ?? []) bar.append(rewardTile(id,itemsById.get(id)?.name ?? id));
  if (a.title) bar.append(withMark(node('span',a.title),a.claimed?'cup':'lock'));
  return bar;
}

export function successCard(a, hero, guide, claim, inspect, fresh, claims) {
  const card=node('article','','success-card'), end=node('div','','success-end');
  const [name,icon]=categories[a.category];
  card.dataset.state=status(a);
  card.dataset.achievement=a.id;
  card.classList.toggle('stamped',fresh.has(a.id));
  const family=guide?.families.find(f=>f.achievement_id===a.id);
  const monsters=family ? guide.monsters.filter(m=>m.family_id===family.id && !m.is_archmonster) : [];
  const boss={belfry:12,crypt:11,archmonster:7}[a.id];
  const subject=monsters[0] ?? guide?.monsters.find(m=>m.kind===boss && m.is_archmonster===(a.id==='archmonster'));
  const entry=node('div','','success-entry'), checks=node('div','','goal-checks');
  const goals=checklist(a,hero,monsters);
  const done=goals.filter(g=>g.earned).length;
  for(const g of goals) {
    const row=node(g.monster?'button':'span',g.label);
    const box=node('i',g.earned?'✓':g.unknown?'◇':'');
    box.setAttribute('role','img');
    box.setAttribute('aria-label',g.earned?'Complete':g.unknown?'Objective':'Incomplete');
    row.classList.toggle('met',g.earned);
    row.prepend(box);
    if(g.monster) {
      row.title='Inspect '+g.label+' in the Bestiary';
      row.onclick=()=>inspect(g.monster);
    }
    checks.append(row);
  }
  entry.append(node('small',name),node('h3',a.name.replace(/^Family Completion: /,'')));
  if(goals.length>1) entry.append(node('p',a.description));
  entry.append(checks,rewards(a));
  end.append(node('b',(a.claimed?'':'+')+a.points+' pts'));
  if(ready(a)) {
    const button=node('button','Claim Reward','wax-claim');
    button.setAttribute('aria-label','Claim '+a.name);
    button.onclick=()=>claim([a]);
    claims.push(button);
    end.append(button);
  } else if(a.claimed) end.append(withMark(node('span','Claimed','paid-seal'),'check'));
  else if(goals.some(g=>g.unknown)) end.append(withMark(node('small','In progress'),'lock'));
  else {
    const progress=node('progress','');
    progress.max=goals.length;
    progress.value=done;
    progress.setAttribute('aria-label',a.name);
    end.append(progress,node('small',done+' / '+goals.length+' completed'));
  }
  card.append(medal(icon,subject),entry,end);
  return card;
}
