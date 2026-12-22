import { dungeonAccess, itemsById } from '../api.js?v=32';
import { loadBelfry, loadCrypt } from '../assets.js?v=32';
import { get, node, sessionState, set, tr, inWorld, fighting, text, toggle, visible } from '../state.js?v=32';
import { atlasIcon } from './items.js?v=32';

// The numeral on the badge, the banner and the lobby. Story is the first ring.
export const resonance=tier=>['I','II','III','IV'][tier] ?? '?';
let chosen;
export const chosenTier=()=>chosen;

const tower=['Navigators Nave','Pendulum Gallery','Spire Crown'];
const label=id=>itemsById.get(id)?.name ?? id.replaceAll('_',' ');
function stack(id,qty) {
  const box=node('span','','gate-stack'), icon=atlasIcon(id);
  box.dataset.rarity=itemsById.get(id)?.rarity ?? 'common';
  if(icon) box.append(icon);
  box.append(node('b',label(id)+' ×'+qty));
  return box;
}

export function paintChest(el,chest) {
  el.replaceChildren();
  el.hidden=!chest;
  if(!chest) return;
  el.append(node('strong','Relic Chest · '+(chest.tier?'Tier '+chest.tier:'Story')),
    node('span','+'+chest.xp+' XP · +'+chest.sunmarks+' Sunmarks'),
    ...chest.items.map(([id,n])=>stack(id,n)));
}

function tierButton(access,mode,enter) {
  const {tier,name,enemy_percent,reward_percent}=mode;
  const unlocked=tier?access.max_tier>=tier:access.story;
  const button=node('button','','tier');
  button.disabled=!unlocked || (tier>0 && !access.keys);
  button.dataset.tier=tier;
  const title=tier?'Tier '+tier+' · '+name:'Story Mode';
  const first=access.mob===14?'Rune Pack · 125 XP · 40 Sunmarks':'Wearable gear';
  const chest=tier?reward_percent+'% rewards · '+tier+' relic '+(tier===1?'token':'tokens')+
    (tier===3?' · Set piece or extra token':''):first;
  button.append(node('i',resonance(tier),'numeral'),node('strong',title),node('span',enemy_percent+'% enemies'),
    node('small','Relic Chest · '+chest),node('b',!unlocked?'Locked':!tier?'Free':access.keys?'1 key':'No keys'));
  button.onclick=()=>enter(tier);
  return button;
}

export function dungeonLobby(game,requests,atlas) {
  const dialog=get('dungeon-modal'), tiers=get('gate-tiers'), input=get('gate-host');
  let revision=0;
  return async mob=>{
    if(!game.online() || fighting() || dialog.open) return;
    const id=sessionState.character.char_id, visit=requests.visit(), ticket=++revision;
    const live=()=>dialog.open && inWorld() && visit===requests.visit() && ticket===revision &&
      sessionState.character.char_id===id && game.online() && !fighting();
    const belfry=mob===16;
    set('gate-title',belfry?'Sunken Belfry':'Silent Crypt');
    set('gate-rooms','');
    set('gate-note','Checking keys and resonance…');
    tiers.replaceChildren();
    get('gate-stock').replaceChildren();
    get('gate-party').hidden=!belfry;
    get('gate-map').onclick=()=>{dialog.close();atlas.open()};
    get('gate-join').disabled=true;
    input.value='';
    paintChest(get('gate-chest'),null);
    dialog.showModal();
    try {
      const [data,rooms]=await Promise.all([dungeonAccess(id),belfry?loadBelfry(game):loadCrypt(game)]);
      if(!live()) return;
      const access=data.dungeons.find(d=>d?.mob===mob);
      const route=rooms.map(r=>r.name.replaceAll('_',' ')).join('  /  ');
      set('gate-rooms',belfry?route:route+' · Avoid the glowing stripes');
      get('gate-stock').append(stack(access.key,access.keys),...data.tonics.map(t=>stack(t.item,t.stock)));
      const modes=[{tier:0,enemy_percent:100},...data.tiers];
      const enter=tier=>{
        if(!live()) return;
        chosen=tier;
        game.descend(mob,tier);
        dialog.close();
      };
      tiers.replaceChildren(...modes.map(mode=>tierButton(access,mode,enter)));
      set('gate-note',!access.story && !access.max_tier?
        (belfry?'Complete the three regional trials and answer the Keeper after your first clear.':'Reach level 4 to enter.') :
        'Replay keys are charged at Ready. Each hero can drink one tonic per replay.');
      if(belfry) {
        const join=get('gate-join');
        join.disabled=false;
        join.onclick=()=>{
          if(!live()) return;
          const host=input.value.trim();
          if(!/^[1-9]\d{0,19}$/.test(host) || BigInt(host)>18446744073709551615n || BigInt(host)===game.dungeon_host()) {
            return set('gate-note','Enter the other player’s host ID from their placement banner.');
          }
          chosen=undefined;
          game.join_dungeon(BigInt(host));
          dialog.close();
        };
      }
      paintChest(get('gate-chest'),data.last_chest?.mob===mob?data.last_chest:null);
    } catch {
      if(live()) set('gate-note',tr('network_error'));
    }
  };
}

function statusLine(game,data,placing,local) {
  const [room,phase,tier,pulse,exposed,ready,,x,z,...warning]=data;
  const belfry=game.encounter_id()===16;
  const parts=[belfry?tower[room-1]:'Silent Crypt',tier?'Tier '+tier:'Story'];
  if(placing && belfry) {
    const allies=[0,1,2,3].filter(id=>game.combat_unit(id)?.[7]);
    const count=allies.length,consent=allies.filter(id=>ready & (1<<id)).length;
    parts.push('Host ID '+game.dungeon_host(),'Ready '+consent+'/'+count);
    if(ready&(1<<local)) parts.push('Waiting for ally');
    else if(count===1 && room===1) parts.push('Invite before Ready');
  }
  if(phase) parts.push('Phase '+phase);
  if(x!==-2) {
    const bell=x===4?'West':x===8?'East':z<=1?'North':'South';
    parts.push('Chime Shield · '+bell+' bell','Strike the bell or step beside it');
  } else if(exposed) parts.push('Exposed · '+exposed+' turns');
  if(warning.some(Boolean)) parts.push('Pulse '+pulse+' · Leave crimson tiles');
  return parts.join('   ·   ');
}

// Refresh stock on entry, including reconnects. A spent bit wins over stale HTTP.
export function dungeonHud(game) {
  const banner=get('boss-phase'), bar=get('tonic-bar');
  let context,tonics,requestId=0;
  function paint() {
    bar.replaceChildren();
    const c=context;
    bar.hidden=!c || !c.data[2] || c.placing;
    if(bar.hidden) return;
    const spent=!!(c.data[6] & (1<<c.local));
    bar.append(node('small',spent?'Tonic used':'2 AP · 1/run'));
    for(const {item,heal,code,stock} of tonics??[]) {
      const button=node('button',''), icon=atlasIcon(item);
      if(icon) button.append(icon);
      button.append(node('span',(code===1?'Sundew':'Saltleaf')+' +'+heal+' HP ×'+stock));
      button.disabled=spent || !stock || !c.enabled || c.hero[3]<2 || !c.hero[19] || c.hero[19]>=c.hero[1];
      button.onclick=()=>{button.disabled=true;game.use_tonic(code)};
      bar.append(button);
    }
    if(!tonics) bar.append(node('small','…'));
  }
  return (turn,phase,local,enabled)=>{
    const data=turn && game.dungeon_stats?.();
    if(!data?.[0] || phase===2 || game.encounter_id()===15) {
      visible(banner,false);
      visible(bar,false);
      context=tonics=undefined;
      requestId++;
      return;
    }
    const entering=!context;
    context={data,local,enabled,placing:phase===0,hero:game.combat_unit(local)};
    visible(banner,true);
    text(banner,statusLine(game,data,phase===0,local));
    toggle(banner,'pulse',data.slice(9).some(Boolean));
    if(entering && data[2]) {
      const ticket=++requestId, id=sessionState.character.char_id;
      dungeonAccess(id).then(receipt=>{
        if(requestId!==ticket || sessionState.character?.char_id!==id) return;
        tonics=receipt.tonics;
        paint();
      }).catch(()=>{if(ticket===requestId) bar.textContent=tr('network_error')});
    }
    paint();
  };
}
