import { attr, bus, get, node, sessionState, set, prop, text, toggle, tr, visible } from '../state.js?v=32';
import { dungeonAccess, itemsById } from '../api.js?v=32';
import { itemIcon } from './inventory.js?v=32';
import { syncWallet } from './character.js?v=32';
import { vitality } from './widgets.js?v=32';
import { chosenTier, resonance } from './dungeon.js?v=32';

const names=[['Silt Steps','Counterweight Hall','Slack Bell'],['Navigators’ Nave','Pendulum Gallery','Spire Crown']];
const lore=[
  ['The drowned kept time by two stripes of light. Step between them.',
    'Stone coffins break the line of fire. Take shelter behind them.',
    'When the last bell falls silent, claim the gilded chest before leaving.'],
  ['The falling bronze sweeps the nave. Move clear of the crimson tiles.',
    'The pendulum moves a lane at a time. Watch where the next pulse will land.',
    'Strike the ringing bell to break the Archon’s shield. The gold arch leads home.']
];

// The receipt is already paid. Preserve decimal sunmarks at full precision.
export function bossLoot(receipt) {
  const [header,...items]=receipt.split('\n'), [first,xp,sunmarks]=header.split(' ');
  const modal=get('boss-loot'), list=get('boss-items');
  set('boss-title',first==='1'?'Relic Chest opened':'Relic Chest · Already claimed');
  set('boss-rewards','+'+xp+' XP · +'+sunmarks+' Sunmarks');
  list.replaceChildren(...items.map(line=>{
    const [id,count]=line.split(' '), item=itemsById.get(id);
    const row=node('span','','gate-stack');
    row.dataset.rarity=item?.rarity ?? 'common';
    if(item) row.append(itemIcon(item));
    row.append(node('b',(item?.name ?? id.replaceAll('_',' '))+' ×'+count));
    return row;
  }));
  if(!modal.open) modal.showModal();
  if(first==='1') bus.emit('AudioCue','quest_complete');
}

// The tower badge of a run. The chamber packet has no tier, so the first room
// shows the tier chosen at the gate and every later one the tier fought at.
let ring;
function towerBadge(game,view) {
  const badge=get('resonance-badge'), battle=game.encounter_id?.()===15?undefined:game.dungeon_stats?.();
  const room=view?.length?view[0]&3:battle?.[0];
  if(battle?.[0]) ring=battle[2];
  visible(badge,room);
  if(!room) {
    ring=undefined;
    return;
  }
  const tier=ring ?? chosenTier(), progress=room===3?tr('pack_boss'):room+'/3', key=tier+progress+tr('resonance_title');
  if(badge.dataset.key===key) return;
  badge.dataset.key=key;
  prop(badge.dataset,'tier',tier ?? '');
  text(badge.children[1],resonance(tier));
  text(badge.children[2],progress);
  prop(badge,'title',tr('resonance_title')+' '+(tier===undefined?tr('resonance_unknown'):resonance(tier))+' · '+progress);
  attr(badge,'aria-label',badge.title);
  // A stele in the first chamber lights this many rings.
  bus.emit('Resonance',{tier,room});
}

export function dungeonRoom(game,hud) {
  const panel=get('room-hud'), action=get('room-action'), rest=get('room-tonics');
  let previous, epoch=0, spent=false, tier, drinking;
  action.onclick=()=>game.room_interact();
  const leave=get('leave-run');
  leave.onclick=()=>{
    set('stay','Stay');
    set('retreat-title','Abandon the run? All party members must agree.');
    set('confirm-retreat','Vote to abandon');
    get('retreat-modal').showModal();
  };
  get('boss-done').onclick=()=>get('boss-loot').close();
  async function stock(ticket) {
    try {
      const {tonics}=await dungeonAccess(sessionState.character.char_id);
      if(ticket!==epoch) return;
      rest.replaceChildren(...tonics.map(({item,heal,code,stock})=>{
        const button=node('button',(itemsById.get(item)?.name ?? item)+' +'+heal+' HP ×'+stock);
        button.disabled=!stock;
        button.onclick=()=>{
          drinking=previous.hp;
          rest.inert=true;
          game.use_tonic(code);
        };
        return button;
      }));
    } catch { if(ticket===epoch) rest.textContent='Tonic stock unavailable.'; }
  }
  async function reconcile() {
    const ticket=epoch;
    try {
      const hero=await hud.refresh();
      if(hero && ticket===epoch) syncWallet(game,hero);
    } catch(error) {
      if(ticket!==epoch) return;
      console.warn('Dungeon refresh failed',error);
      game.notify(game.online()?'accounts_unavailable':'network_error');
    }
  }
  return (turn,local)=>{
    const data=game.room_stats?.();
    towerBadge(game,data);
    const loot=game.take_boss_loot?.();
    if(loot) bossLoot(loot);
    const walking=!!data?.length;
    toggle(document.body,'walking',walking);
    visible(panel,walking);
    if(!walking) {
      if(previous && !turn) hud.render();
      if(turn) {
        const battle=game.dungeon_stats?.();
        tier=battle?.[2];
        spent=!!(battle?.[6] & (1<<local));
      } else {
        spent=false;
        tier=undefined;
      }
      previous=drinking=undefined;
      epoch++;
      return;
    }
    const [flags,crossed,near,tower,hp,max,count,pending]=data;
    const room=flags&3, clear=!!(flags&4), chest=!!(flags&16), opened=!!(flags&32);
    const entering=previous?.room!==room || previous.clear!==clear;
    if(!previous) hud.render();
    prop(leave,'disabled',!!pending);
    visible(leave,!chest);
    vitality(hp,max);
    if(entering) {
      epoch++;
      get('room-lore').open=false;
      set('room-inscription',lore[tower][room-1]);
      set('room-name',room+' / 3 · '+names[tower][room-1]);
      rest.replaceChildren();
      if(clear) {
        bus.emit('AudioCue','ui_bell_confirm');
        if(chest) void reconcile();
        else if(hp<max && tier!==0 && !spent) void stock(epoch);
      }
    }
    if(drinking!==undefined && !pending) {
      if(hp>drinking) {
        spent=true;
        void reconcile();
      }
      drinking=undefined;
    }
    previous={room,clear,hp};
    prop(rest,'inert',!!pending);
    visible(rest,clear && !chest && hp!==max && !spent && tier!==0);
    prop(panel.dataset,'seal',clear?'cleared':'sealed');
    set('seal-state',!clear?'Sealed':chest?'Exit Arch':'Cleared');
    set('room-hint',flags&8 || crossed && !clear?'Waiting for the party to cross':
      !clear?'Approach the monster pack · '+count+' waiting':
      chest && !opened?'Approach the gilded chest':'Walk through the golden arch');
    visible(action,near);
    prop(action,'disabled',!!pending);
    text(action,'E / F · '+(near===2?'Open Boss Chest':'Engage Pack'));
  };
}
