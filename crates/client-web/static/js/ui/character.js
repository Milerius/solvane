import { itemSlot, worn, conflict, equipFields } from './paperdoll.js?v=32';
import { requestId } from '../api.js?v=32';
import { paintChest } from './dungeon.js?v=32';
import { setBadge } from './sets.js?v=32';
import { fighting, get, inWorld, node, notice, regionLabel, regionNames, sessionState, set, tr } from '../state.js?v=32';
import { bonuses, charmIcon, gearOf, itemIcon, pieceName, prices, slotKeys, socketName } from './inventory.js?v=32';
import { dungeonAccess, errorKey, itemsById, loadCatalog, rememberHero, request } from '../api.js?v=32';
import { mounts } from '../mounts.js?v=32';
import { gauge } from './widgets.js?v=32';
import { ui, words } from './catalog.js?v=32';

// Serialize reads with writes so a delayed harvest refresh cannot roll back a later edit.
function characterRequests(game,render,record) {
  let entry=0, tail=Promise.resolve();
  function sync(fetchHero,publish=false) {
    const visit=entry, {char_id}=sessionState.character;
    const active=()=>inWorld() && visit===entry && sessionState.character?.char_id===char_id;
    const next=tail.then(async()=>{
      if(!active()) return;
      const previous=gearOf(sessionState.character);
      const hero=await fetchHero(char_id);
      if(!active()) return;
      if(hero?.char_id!==char_id) throw new Error('invalid_session');
      rememberHero(hero);
      render();
      if(publish) {
        const gear=gearOf(hero);
        game.save(hero.name,new Uint8Array(hero.appearance_bytes),new Uint8Array(gear));
        const changes=gear.flatMap((piece,i)=>piece===previous[i]?[]:[socketName(i)+' · '+pieceName(i,piece)]);
        record([hero.name,tr('hud_equip_applied'),...changes].join(' · '));
      }
      return hero;
    });
    tail=next.catch(()=>{});
    return next;
  }
  async function readCharacter(id) {
    const session=await request('auth/session');
    return session.characters.find(c=>c.char_id===id);
  }
  const refresh=()=>sync(readCharacter);
  function post(path,fields) {
    return sync(async char_id=>{
      const before=sessionState.character;
      try {
        const body=path==='deck' || path==='equip' && before.version?{character_id:char_id,...fields}:{char_id,...fields};
        const {character}=await request('character/'+path,'POST',body);
        return character;
      } catch(error) {
        // A lost response can follow a commit. Confirm the result without repeating a spend.
        if(error.status && error.status<500) throw error;
        const saved=await readCharacter(char_id);
        if(path==='equip' && saved?.equipment_items[typeof fields.slot==='number'?fields.slot:slotKeys.indexOf(fields.slot)]===fields.item_id) return saved;
        if(path==='deck' && saved?.deck?.passive_id===fields.passive_id &&
          fields.slots.every((id,i)=>saved.deck.slots[i]===id)) return saved;
        if(path==='stats' && saved) {
          const delta=fields.stat==='initiative'?(saved.stats.initiative-before.stats.initiative)/3:
            saved.allocated_stats[fields.stat]-before.allocated_stats[fields.stat];
          if(delta>=fields.points) return saved;
        }
        if(path==='milestone' && saved?.milestones[fields.milestone_id]>=fields.progress) return saved;
        throw error;
      }
    },path==='equip' && !sessionState.character.version);
  }
  async function persist(fields) {
    try {
      return await request('character','PUT',fields);
    } catch(error) {
      if(error.status && error.status<500) throw error;
      const saved=await readCharacter(fields.char_id);
      if(saved?.name!==fields.name || ['appearance_bytes','equipment_bytes'].some(key=>fields[key] &&
        (saved[key].length!==fields[key].length || saved[key].some((byte,i)=>byte!==fields[key][i])))) throw error;
      return saved;
    }
  }
  async function save(name,look,gear) {
    if(fighting() || !game.online()) throw new Error('network_error');
    // Omit ambiguous model bytes for a versioned build. A concurrent gear
    // change must not be reverted by a dye, haircut or name edit.
    return sync(char_id=>persist({char_id,name,appearance_bytes:Array.from(look),
      ...(sessionState.character.version?{}:{equipment_bytes:Array.from(gear)})}),true);
  }
  return {sync,refresh,post,save,visit:()=>entry,enter:()=>{entry++;tail=Promise.resolve()}};
}
function sheetActions(game,requests) {
  const sheet=get('char-modal'), stats=get('characteristics'), doll=get('paperdoll');
  let saving=false;
  function disable(active) {
    saving=doll.inert=active;
    for(const panel of [sheet,stats]) panel.setAttribute('aria-busy',String(active));
    for(const button of get('character-stats').querySelectorAll('button')) {
      button.disabled=active || !Number(button.dataset.limit) || !sessionState.character.allocated_stats.unspent_points || document.body.classList.contains('walking');
    }
  }
  async function apply(path,fields) {
    const panel=path==='equip'?sheet:stats;
    if(saving || !panel.open || panel.dataset.shaded==='true' || fighting() || document.body.classList.contains('walking')) return;
    const visit=requests.visit(), gear=path==='equip', note=gear?'equip-note':'stat-note';
    disable(true);
    notice(note);
    try {
      if(!game.online()) throw new Error('network_error');
      const hero=await requests.post(path,fields);
      if(hero && gear) notice(note,'hud_equip_applied',true);
    } catch(error) {
      if(!inWorld() || visit!==requests.visit()) return;
      notice(note,errorKey(error));
      if(gear && error.status===409) {
        set(note,'Loadout changed or unavailable. Refreshing gear…');
        await requests.refresh().catch(()=>{});
      }
      if(error.message==='insufficient_stat_points') await requests.refresh().catch(()=>{});
    } finally {
      if(inWorld() && visit===requests.visit()) {
        disable(false);
        if(panel.open && panel.classList.contains('front') && !fighting() && get('combat-result').hidden &&
           panel.dataset.shaded!=='true' && (!document.activeElement || document.activeElement===document.body)) {
          const button=gear?get('apply-item'):Array.from(get('character-stats').querySelectorAll('button'))
            .find(b=>b.dataset.stat===fields.stat);
          if(!button?.hidden && !button?.disabled) button?.focus({preventScroll:true});
        }
      }
    }
  }
  function equip(item,remove,at) {
    const hero=sessionState.character, slot=at ?? itemSlot(hero,item);
    // The first saddling claims an open stall, so the bag can still be empty.
    const stall=mounts.findIndex(m=>m.key===item.id), owned=hero.inventory[item.id]>0 || !!hero.mount_stalls?.[stall];
    if(!(owned || remove) || (worn(hero)[slot]===item.id)!==remove || conflict(hero,item,slot)) return;
    const fields=equipFields(hero,slot,remove?null:item.id);
    if(fields.expected_version) fields.request_id=requestId();
    return apply('equip',fields);
  }
  function allocate(stat,amount=1) {
    const balance=sessionState.character.allocated_stats.unspent_points;
    const points=amount==='max'?balance:Math.min(amount,balance);
    if(Number.isInteger(points) && points>0) return apply('stats',{stat,points});
  }
  return {equip,allocate,busy:()=>saving,reset:()=>disable(false)};
}
function battleRewards(game,requests,record) {
  const drop=get('drop-item'), toast=get('level-toast');
  let timer, battle=0;
  function resetRewards() {
    battle++;
    clearTimeout(timer);
    toast.hidden=drop.hidden=true;
    paintChest(get('relic-chest'),null);
    drop.replaceChildren();
  }
  function showCelebration() {
    if(toast.hidden) return;
    if(fighting()) {
      get('result-card').insertBefore(toast,get('continue'));
      get('level-up').hidden=true;
    } else {
      document.body.append(toast);
      timer=setTimeout(()=>toast.hidden=true,12000);
    }
  }
  function showDrop(item) {
    drop.hidden=!item;
    if(!item) return;
    drop.dataset.rarity=item.rarity;
    const detail=node('div','');
    detail.append(node('strong',item.name),node('small',ui(item.rarity)+' · '+(bonuses(item.stats) || item.desc)));
    setBadge(detail,item,sessionState.character);
    drop.replaceChildren(itemIcon(item),detail);
  }
  function celebrate(level,levels) {
    set('level-title',tr('combat_level_up')+' · '+ui('level')+' '+level);
    set('level-gains','+'+12*levels+' '+tr('hud_hp')+' · +'+5*levels+' '+ui('gained'));
    set('open-stats',ui('openStats')+' [C]');
    toast.hidden=false;
    showCelebration();
  }
  async function victory(level,levelUp) {
    record(['outcome','xp','coins','seal'].map(id=>get(id).textContent).filter(Boolean).join(' · '));
    const before=sessionState.character.level, current=battle;
    const mob=game.encounter_id?.(),tier=game.dungeon_stats?.()[2];
    if(levelUp) celebrate(level,Math.max(1,level-before));
    try {
      const hero=await requests.refresh();
      if(!hero || current!==battle) return;
      gauge('result-xp',hero.xp,hero.level*100);
      if(!levelUp && hero.level>before) celebrate(hero.level,hero.level-before);
      if(mob===14 || mob===16) {
        syncWallet(game,hero);
        const {last_chest:chest}=await dungeonAccess(hero.char_id);
        if(inWorld() && current===battle && chest?.mob===mob && chest.tier===tier) {
          paintChest(get('relic-chest'),chest);
        }
        return;
      }
      await loadCatalog();
      if(inWorld() && current===battle && document.body.dataset.map!=='dawnbreak') showDrop(itemsById.get(hero.last_drop_item));
    } catch(error) {
      if(!inWorld() || current!==battle) return;
      console.warn('Victory refresh failed',error);
      game.notify(game.online()?'accounts_unavailable':'network_error');
    }
  }
  return {victory,resetRewards,showCelebration,celebrate};
}
function syncWallet(game,hero) {
  game.wallet(BigInt(hero.kamas),new Uint16Array(hero.seals),hero.level,hero.xp);
}
function craftRecipe(hud,request,recipe_id) {
  const tx_id=crypto.getRandomValues(new Uint32Array(4)).join('-');
  return hud.sync(char_id=>request('character/craft','POST',{char_id,recipe_id,tx_id}));
}
function altarDrawer(game,request,hud) {
  const drawer=get('altar-modal'), wallet=get('wallet'), list=get('recipes'), note=get('altar-note');
  const tr=key=>game.label(key);
  let catalog=[], revision=0;
  function paint(hero) {
    const copy=words();
    syncWallet(game,hero);
    const owned=hero.unlocked_charms.filter(id=>catalog.some(r=>r.id===id));
    wallet.replaceChildren(node('b',hero.kamas+' '+tr('combat_kamas')+' · '+copy[14]+' '+owned.length+'/'+catalog.length));
    regionNames.forEach((name,i)=>wallet.append(node('span',regionLabel(name)+' ◆ '+hero.seals[i])));
    list.replaceChildren();
    for(const r of catalog) {
      const row=node('div','','recipe'), info=node('div',''), stats=r.stat_bonuses;
      info.append(node('strong',tr(r.name_key)),node('span',bonuses(stats)));
      if(!owned.includes(r.id)) info.append(prices(hero,r));
      row.append(charmIcon(r),info);
      if(owned.includes(r.id)) row.append(node('span',copy[12],'owned'));
      else {
        const button=node('button',tr('altar_craft'));
        button.disabled=!!info.querySelector('.short');
        button.title=button.disabled?tr('altar_need_funds'):tr(r.name_key);
        button.onclick=()=>craft(r.id);
        row.append(button);
      }
      list.append(row);
    }
  }
  async function refresh(current) {
    const [rows,hero]=await Promise.all([loadCatalog(),hud.refresh()]);
    if(!hero || current!==revision || !drawer.open) return;
    catalog=rows;
    paint(hero);
  }
  async function craft(recipe_id) {
    if(list.inert) return;
    const visit=hud.visit();
    const current=++revision;
    list.inert=true;
    note.textContent='…';
    try {
      const hero=await craftRecipe(hud,request,recipe_id);
      if(!hero || visit!==hud.visit()) return;
      hud.record(tr('altar_crafted')+' · '+tr(catalog.find(r=>r.id===recipe_id).name_key));
      if(current!==revision || !drawer.open) {
        syncWallet(game,hero);
        return;
      }
      paint(hero);
      note.textContent=tr('altar_crafted');
    } catch(error) {
      if(current!==revision || !drawer.open) return;
      note.textContent=tr(error.status===409?'altar_owned':error.message==='insufficient_funds'?'altar_need_funds':'accounts_unavailable');
      try { await refresh(current); }
      catch { if(current===revision && drawer.open) note.textContent=tr('network_error'); }
    } finally {
      if(current===revision) list.inert=false;
    }
  }
  return async()=>{
    wallet.replaceChildren();
    list.replaceChildren();
    list.inert=false;
    note.textContent='';
    drawer.showModal();
    await refresh(++revision);
  };
}

export { altarDrawer, battleRewards, characterRequests, craftRecipe, sheetActions, syncWallet };
