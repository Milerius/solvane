import { formation, fightBubble } from './formation.js?v=32';
import { bossCamera } from './cinematics.js?v=32';
import { dungeonRoom } from './dungeon_room.js?v=32';
import { dungeonHud, resonance } from './dungeon.js?v=32';
import { angleBadge, challenge, compass, tacticalCopy } from './tactics.js?v=32';
import { decode, sentence, tilePreview } from './battle_preview.js?v=32';
import { attr, bus, fighting, get, node, openDialogs, prop, sessionState, set, text, toggle, tr, visible } from '../state.js?v=32';
import { combatCopy, elements, studioWords, ui, words } from './catalog.js?v=32';
import { elementBadge, gauge, resources, statusChips, vitality } from './widgets.js?v=32';
import { floaters, inspectTarget, patrolTip } from './targets.js?v=32';
import { nameplates } from './plates.js?v=32';
import { closeFighter, paintFighter } from './inspection.js?v=32';
import { cycleView, paintViews, panFrame, releaseKeys } from './fight_controls.js?v=32';
import { packWheel } from './packs.js?v=32';
import { portrait } from './bestiary.js?v=32';
import { timelineTools, turnBanner } from './timeline.js?v=32';
import { paintSpell, spellById } from './deck.js?v=32';

function meter(id,[hp,max,shield]) {
  const [life,guard,label]=get(id).children;
  prop(life.style,'width',100*hp/max+'%');
  prop(guard.style,'width',Math.min(100,100*shield/max)+'%');
  visible(guard,shield);
  text(label,hp+' / '+max+(shield?'  +'+shield:''));
}
function spellCard(game,card,slot,{hero,enabled,selected,copy}) {
  const [ap,lp,min,max,effect,damage,shield,heal,id,push,element,cooldown,casts]=game.combat_spell(slot);
  if(id===undefined) return paintSpell(card,slot,null,{disabled:true});
  const spell=spellById(id) ?? {id,ap,lp,min_range:min,max_range:max,mp:0,branch:element,
    name:id>=32?'Spell '+id:game.combat_name(slot),element:tr(elements[element])};
  const mastery=hero[25+element];
  const power=[damage && damage+' '+tr('damage'),damage && mastery && tacticalCopy().mastery+' +'+mastery+'%',
    !spell.effects && shield && shield+' '+tr('shield'),!spell.effects && heal && heal+' '+copy[3]].filter(Boolean).join(' · ');
  const shortage=[hero[3]<ap && ap+' AP',hero[4]<spell.mp && spell.mp+' MP',hero[5]<lp && lp+' LP'].filter(Boolean);
  const limit=casts>=spell.casts_per_turn;
  const note=[!spell.effects && push && copy[6]+' '+push,damage && tr('combat_backstab')+' +25% / '+tr('combat_flank')+' +10%',
    cooldown?'Ready in '+cooldown+' turns':limit?'Cast limit reached':'',
    shortage.length && ui('need')+' '+shortage.join(' + '),!enabled && (get('actor').textContent || get('prepare-hint').textContent),
    enabled && selected===slot && !max && ui('cast')].filter(Boolean).join(' · ');
  paintSpell(card,slot,spell,{disabled:!enabled || !!shortage.length || !!cooldown || limit,
    selected:selected===slot,casts,shortage,cooldown:cooldown || (limit?'×':0),power,note});
}
function spellControls(game,cards) {
  const tip=get('spell-tip'), dock=get('mmorpg-dock');
  const book=dock.querySelector('button[aria-controls="spells-modal"]');
  let inspected;
  function inspect(card) {
    inspected=card;
    visible(tip,card);
    if(!card) return;
    set('tip-name',card.children[1].textContent);
    elementBadge(get('tip-element'),card.dataset.element);
    for(const [id,value] of [['tip-cost',card.dataset.summary],['tip-power',card.dataset.power],['tip-special',card.dataset.special]]) {
      set(id,value);
      visible(get(id),value);
    }
  }
  cards.forEach((card,slot)=>{
    card.onclick=()=>{
      if(card.getAttribute('aria-disabled')==='true') return bus.emit('AudioCue','ui_wood_deny');
      inspect();
      if(fighting()) return game.combat_action(slot);
      book.click();
      get('deck-slots').children[slot]?.focus();
    };
    paintSpell(card,slot,null);
    card.setAttribute('aria-describedby','spell-tip');
    card.onpointerenter=()=>inspect(card);
    card.onfocus=()=>inspect(card);
    card.onpointerleave=card.onblur=()=>{if(inspected===card) inspect()};
  });
  get('tactical').onclick=()=>cycleView(game,0);
  get('occluders').onclick=()=>cycleView(game,1);
  get('end-turn').onclick=()=>game.combat_action(10);
  const confirm=get('retreat-modal');
  get('retreat').onclick=()=>{
    set('stay',studioWords()[3]);
    confirm.showModal();
  };
  confirm.onkeydown=e=>e.stopPropagation();
  get('stay').onclick=()=>confirm.close();
  get('confirm-retreat').onclick=()=>{
    if(!confirm.open) return;
    if(document.body.classList.contains('walking')) {
      confirm.close();
      if(!get('leave-run').disabled) game.combat_action(11);
      return;
    }
    if(!fighting()) return;
    confirm.close();
    if(!get('retreat').disabled) game.combat_action(11);
  };
  return {hide:()=>inspect(),refresh:()=>{if(inspected) inspect(inspected)}};
}
function combatOutcome(copy,level,xp,coins,region,levelUp,turn,seconds,currentXp,summary=[],encounter=6) {
  const won=xp!==undefined;
  set('outcome',tr(won?'combat_victory':'combat_defeat'));
  get('loot').hidden=get('result-xp').hidden=!won;
  set('result-time',turn?copy[0]+' '+turn+' · '+Math.floor(seconds/60)+':'+String(seconds%60).padStart(2,'0'):'');
  const detail=get('battle-summary');
  detail.hidden=!won || !summary.length;
  detail.firstElementChild.textContent=ui('summary');
  const labels=[ui('dealt'),ui('taken'),ui('defeated'),copy[3],ui('blocked')];
  detail.lastElementChild.replaceChildren(...summary.flatMap((n,i)=>[node('dt',labels[i]),node('dd',n)]));
  if(!won) get('drop-item').hidden=true;
  get('level-up').hidden=!levelUp;
  if(won) {
    set('level-up',tr('combat_level_up')+'  '+copy[7]+' '+level);
    gauge('result-xp',currentXp ?? sessionState.character.xp,level*100);
    set('xp','+'+xp+' '+tr('combat_xp'));
    set('coins','+'+coins+' '+tr('combat_kamas'));
    if(encounter===14 || encounter===16) {
      get('coins').hidden=get('seal').hidden=true;
      set('coins','');
      set('seal','');
      set('xp',encounter===14?'Silent Crypt · Cleared':'Sunken Belfry · Cleared');
      set('continue',copy[1]);
      return;
    }
    const island=document.body.dataset.map==='dawnbreak';
    get('coins').hidden=island && !coins;
    get('seal').hidden=island;
    if(island) {
      if(!xp) set('xp',({
        6:'Resonance Ring · Practice',15:'Silent Crypt · Rehearsal'
      })[encounter]??'Dawnbreak Isle · Rematch');
      if(!coins) set('coins','');
      set('seal','');
    } else set('seal','+1 '+tr('combat_seal')+' · '+tr(['region_valdoria','region_solmere','region_aethelwood'][region]));
  }
  set('continue',copy[won?1:2]);
}
// Who fell, and at which resonance. Both come from the last battle frame.
function battleRecord(game,won) {
  const list=get('result-pack'), badge=get('result-resonance'), tier=game.encounter_id?.()===15?undefined:game.dungeon_stats?.();
  const foes=[0,1,2,3,4,5,6,7].map(id=>[id,game.combat_unit(id)]).filter(([,unit])=>unit[1] && !unit[7]);
  visible(badge,tier?.[0]);
  text(badge,tier?.[0]?tr('resonance_title')+' '+resonance(tier[2]):'');
  visible(list,won && foes.length);
  attr(list,'aria-label',tr('result_defeated'));
  list.replaceChildren(...foes.map(([id,unit])=>{
    const row=node('li','');
    if(unit[29]<255) row.append(portrait({id:unit[29],name:game.combat_name(4+id)}));
    row.append(node('span',game.combat_name(4+id)),node('small',tr('chars_level_short')+' '+unit[14]));
    return row;
  }));
}
function combatMode(active,closeOverlays,hud,chat,controls) {
  document.body.classList.toggle('combat',active);
  if(active) get('tools').after(get('camera'));
  else {
    get('atlas').append(get('camera'));
  }
  for(const button of controls) prop(button,'disabled',active);
  closeOverlays();
  chat.combat(active);
  hud.atelier?.suspend(active);
  if(!active) hud.render(true);
}
function turnControls(game,{turn,heroTurn,phase,enemyPlayback,pending,copy,labels}) {
  const placing=phase===0, mine=!!heroTurn && !enemyPlayback;
  toggle(get('combat-bar'),'mine',mine);
  toggle(get('combat-bar'),'preparing',placing);
  visible(get('preparation'),placing);
  set('prepare-hint',labels[mine?2:3]);
  set('turn-label',placing && !mine?'Unready':tr(placing?'combat_ready':'combat_end_turn'));
  set('actor',placing?'':mine?tr('combat_your_turn'):labels[enemyPlayback?1:0]);
  const room=game.crypt_room?.();
  const heading=room?(game.encounter_id?.()===15?'Rehearsal':'Crypt '+room+'/3'):'';
  set('round',[heading,placing?'':copy[0]+' '+turn].filter(Boolean).join(' · '));
  const flag=get('retreat');
  paintViews(game);
  prop(flag,'title',ui('forfeit'));
  attr(flag,'aria-label',flag.title);
  set('retreat-title',flag.title+'?');
  set('confirm-retreat',flag.title);
  prop(get('end-turn'),'disabled',(!mine && !placing) || !!pending || phase===2);
  prop(flag,'disabled',!!pending || phase===2);
}
function drawForecast(game,cell,selected,copy,{tiles,plates,pill,tip}) {
  inspectTarget(game,cell,copy);
  const armed=selected===255?[]:game.combat_spell(selected);
  const result=decode(game,cell===255?[]:game.combat_forecast(),armed);
  plates.forecast(result.hits,armed[10]);
  tiles.show(result,armed);
  const text=sentence(game,result,armed);
  toggle(pill,'warning',result.ap || result.mp);
  visible(pill,text);
  if(!text) {
    if(pill.textContent) pill.replaceChildren();
    return;
  }
  pill.replaceChildren(text);
  for(const hit of result.hits ?? []) {
    const badge=angleBadge(hit.angle);
    if(badge) pill.append(' ',badge);
  }
  if(armed.length) pill.prepend(elementBadge(document.createElement('span'),armed[10]));
  tip.hide();
}

function openStats(game,refresh,hud) {
  if(fighting()) {
    game.combat_action(12);
    refresh();
  }
  get('level-toast').hidden=true;
  if(hud.atelier) hud.atelier.open('characteristics',true);
  else get('char-button').click();
}

// The result opens after the last impact. Dismissal, redraws and reconnects
// must not play the victory stinger a second time.
export function battleSound() {
  let playing=false;
  return (turn,lost,xp)=>{
    const combat=!!turn && !lost && xp===undefined;
    if(combat===playing) return;
    playing=combat;
    if(combat) bus.emit('BattleStarted');
    else bus.emit('BattleEnded',{victory:xp!==undefined});
  };
}

function combatHud(game,closeOverlays,hud,chat) {
  const room=dungeonRoom(game,hud), dungeon=dungeonHud(game), team=formation(game), nearby=fightBubble(game), intro=bossCamera(game);
  const sound=battleSound();
  const controls=document.querySelectorAll('#mmorpg-dock button:not([aria-controls="system-modal"]),#portrait,#hero-name');
  const cards=Array.from(get('spells').children);
  const result=get('combat-result'), layer=get('combat-floaters'), locale=get('language');
  const plates=nameplates(game), begin=timelineTools(game), wheel=packWheel(game,hud.inspect);
  let revision=-1, language, copy, active=false, effects, started=0, duration;
  const tiles=tilePreview(), banner=turnBanner(game), patrol=patrolTip(game);
  const tip=spellControls(game,cards),pill=get('combat-forecast');
  get('open-stats').onclick=()=>openStats(game,refresh,hud);
  let hovered=-1, armed=255, dismissed;
  bus.on('SpellsLoaded',()=>{revision=-1});
  function clearResult() {
    result.hidden=true;
    document.body.classList.toggle('combat',false);
    get('world-canvas').focus();
    layer.replaceChildren();
    tiles.clear();
    banner.clear();
    plates.clear();
    closeFighter();
    tip.hide();
    for(const id of ['combat-forecast','target-inspector','facing-compass','challenge','patrol-tip','boss-phase','tonic-bar']) get(id).hidden=true;
    if(get('retreat-modal').open) get('retreat-modal').close();
    hud.atelier?.suspend(false);
  }
  get('continue').onclick=()=>{
    try {
      game.combat_action(12);
      if(game.online() && game.combat_stats()[2]!==undefined) return;
    } catch(error) { console.error('Combat dismissal',error); }
    // Never wait on the next frame, a sheet refresh or a server reply to release focus.
    dismissed=revision;
    clearResult();
    revision=-1;
  };
  function refresh() {
    const nextRevision=game.combat_revision();
    hovered=-1;
    language=locale.value;
    copy=combatCopy[language] || combatCopy.en;
    const [level,pending,turn,heroTurn,selected,lost,phase,local,acting,enemyPlayback,objective,status,xp,coins,region,levelUp,currentXp,...summary]=game.combat_stats();
    // A disconnected or faulted renderer can briefly replay the same receipt.
    if(dismissed===nextRevision && turn && (xp!==undefined || lost)) {
      revision=nextRevision;
      return;
    }
    dismissed=undefined;
    if(!turn && !result.hidden) clearResult();
    if(turn) visible(get('interact'),false);
    const enabled=!!heroTurn && !enemyPlayback && !pending && phase===1;
    dungeon(turn,phase,local,enabled);
    intro(turn,phase);
    sound(turn,lost,xp);
    team.paint({phase,local,acting,pending,enemyPlayback});
    if(active!==!!turn) {
      tip.hide();
      combatMode(!!turn,closeOverlays,hud,chat,controls);
      active=!!turn;
      releaseKeys();
      if(active) {
        begin();
        started=performance.now();
        duration=undefined;
        get('battle-summary').open=false;
        hud.resetRewards();
      }
      else hud.showCelebration();
    }
    room(turn,local);
    prop(get('hero'),'disabled',active || !!pending || document.body.classList.contains('walking'));
    const terminal=xp!==undefined || !!lost;
    if(!result.hidden && !terminal) get('world-canvas').focus();
    const opened=result.hidden && terminal;
    if(!terminal) visible(result,false);
    if(phase===2) duration ??= Math.floor((performance.now()-started)/1000);
    if(!active || terminal) {
      tiles.clear();
      banner.clear();
      visible(get('target-inspector'),false);
      plates.clear();
      closeFighter();
      tip.hide();
      visible(pill,false);
      if(!document.body.classList.contains('walking') && get('retreat-modal').open) get('retreat-modal').close();
    }
    if(!active) {
      visible(get('facing-compass'),false);
      if(layer.firstElementChild) layer.replaceChildren();
      revision=nextRevision;
      return;
    }
    const hero=game.combat_unit(local);
    const labels=words();
    turnControls(game,{turn,heroTurn,phase,enemyPlayback,pending,copy,labels});
    challenge(objective,status,terminal);
    compass(game,hero[21],!!heroTurn && !enemyPlayback && phase===1,pending);
    meter('health',hero);
    statusChips('unit-status0',hero);
    vitality(hero[0],hero[1]);
    const stats=sessionState.character.stats;
    resources(hero[3]+'/'+stats.ap,hero[4]+'/'+stats.mp,hero[5]+'/'+hero[6]);
    ['ap','mp'].forEach((key,i)=>{
      const extra=hero[23+i];
      prop(get(key),'title',extra?'+'+extra+' '+tr('combat_'+key)+' · '+ui('gear'):'');
    });

    if(!terminal) {
      plates.paint({phase,acting,selected});
      banner.paint({turn,phase,local,acting,mine:!!heroTurn && !enemyPlayback});
      paintFighter(game);
    }
    armed=selected;
    cards.forEach((card,i)=>spellCard(game,card,i,{hero,enabled,selected,copy}));
    tip.refresh();
    effects=['',tr('combat_flank').toUpperCase(),tr('combat_backstab').toUpperCase()+'!',
      tr('shield'),copy[3],copy[5],copy[6],copy[4],'','',labels[6],labels[7],tr('status_rooted')+'!',tr('combat_tackled')];
    if(!terminal) {revision=nextRevision;return;}
    combatOutcome(copy,level,xp,coins,region,levelUp,turn,duration,currentXp,summary,game.encounter_id?.());
    battleRecord(game,xp!==undefined);
    if(!get('level-toast').hidden) get('level-up').hidden=true;
    result.hidden=false;
    revision=nextRevision;
    if(opened) {
      // A server-side turn can finish while a native modal owns the top layer.
      for(const dialog of openDialogs()) dialog.close();
      get('continue').focus();
      if(xp!==undefined) void hud.victory(level,levelUp);
      else hud.record(tr('combat_defeat'));
    }
  }
  return (reset=false)=>{
    if(reset || revision!==game.combat_revision() || language!==locale.value) refresh();
    nearby(active);
    team.tick();
    patrol(active?255:game.patrol_hover(),language);
    wheel(active);
    if(!active || !result.hidden || dismissed!==undefined) return;
    const cell=game.combat_hover();
    if(cell!==hovered) {
      hovered=cell;
      drawForecast(game,cell,armed,copy,{tiles,plates,pill,tip});
    }
    panFrame(game);
    // The pill exists only while the player holds the lens.
    visible(get('recenter'),game.combat_camera?.(255,0,0)===3);
    const anchors=game.combat_floaters();
    plates.frame(anchors);
    tiles.frame(anchors);
    banner.tick();
    floaters(game,layer,effects,anchors,plates);
  };
}
export { combatHud, combatOutcome };
