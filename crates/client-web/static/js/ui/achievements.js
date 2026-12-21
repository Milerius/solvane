import { request } from '../api.js?v=30';
import { bus, get, node, sessionState, set } from '../state.js?v=30';
import { syncWallet } from './character.js?v=30';

const categories=['Exploration','Chronicles','Combat','Dungeons','Professions'];
const rewards=a=>['+'+a.xp+' XP','+'+a.sunmarks+' Sunmarks',a.title && 'Title · '+a.title].filter(Boolean).join(' · ');
const unlocked=a=>a.unlocked_at!=null && !a.claimed;

function successCard(a,claim) {
  const box=node('article','','folio-card');
  box.dataset.state=a.claimed?'claimed':unlocked(a)?'unlocked':'locked';
  const state=a.claimed?'✓ Claimed':unlocked(a)?'✦ Unlocked':'◇ Locked';
  box.append(node('small',state+' · '+a.points+' points'),node('h3',a.name),
    node('p',a.description),node('b',rewards(a)));
  if(unlocked(a)) {
    const button=node('button','Claim Reward','primary');
    button.onclick=()=>claim(a);
    box.append(button);
  }
  return box;
}

export function achievements(game,requests) {
  const dialog=get('achievements-modal'), list=get('success-results'), tabs=get('success-tabs');
  const toast=get('success-toast');
  let category=0, revision=0, data, timer, pending;
  function paint() {
    set('success-points',data.points+' Success Points');
    set('title-list','Titles · '+(data.titles.join(' · ') || 'None unlocked'));
    tabs.replaceChildren(...categories.map((name,i)=>{
      const rows=data.achievements.filter(row=>row.category===name.toLowerCase());
      const button=node('button',name+(rows.some(unlocked)?' ✦':''));
      button.setAttribute('aria-pressed',String(category===i));
      button.onclick=()=>{category=i;paint()};
      if(category===i) list.replaceChildren(...rows.map(a=>successCard(a,claim)));
      return button;
    }));
  }
  function announce(message) {
    clearTimeout(timer);
    toast.textContent=message;
    toast.hidden=false;
    timer=setTimeout(()=>toast.hidden=true,3600);
  }
  async function claim(a) {
    if(pending || !dialog.open || data.character_id!==sessionState.character?.char_id || !unlocked(a)) return;
    const current=revision;
    list.inert=true;
    toast.hidden=true;
    let first=false;
    try {
      pending=requests.sync(async character_id=>{
        const receipt=await request('achievements/claim','POST',{character_id,achievement_id:a.id});
        if(!receipt.claimed || receipt.character?.char_id!==character_id ||
          (receipt.achievement_id && receipt.achievement_id!==a.id)) throw new Error('invalid_session');
        first=receipt.newly_claimed;
        return receipt.character;
      });
      const hero=await pending;
      if(!hero) return;
      syncWallet(game,hero);
      if(!dialog.open || current!==revision) return;
      a.claimed=true;
      data.points+=a.points;
      if(a.title) data.titles.push(a.title);
      paint();
      if(first) {
        bus.emit('AudioCue','quest_complete');
        announce('✦ '+a.name+' · '+rewards(a));
      }
    } catch {
      if(current===revision) announce('Claim could not be confirmed. Reopen Successes to refresh.');
    } finally {
      pending=undefined;
      list.inert=false;
    }
  }
  return async()=>{
    const current=++revision, id=sessionState.character.char_id, visit=requests.visit();
    const live=()=>dialog.open && revision===current && visit===requests.visit() && id===sessionState.character?.char_id;
    toast.hidden=true;
    tabs.replaceChildren();
    set('success-points','');
    set('title-list','');
    list.textContent='Checking progress…';
    try {
      if(pending) await pending.catch(()=>{});
      if(!live()) return;
      const response=await request('achievements?character_id='+id);
      if(!live() || response.character_id!==id) return;
      data=response;
      paint();
    } catch {
      if(live()) list.textContent='Successes unavailable. Reopen to retry.';
    }
  };
}
