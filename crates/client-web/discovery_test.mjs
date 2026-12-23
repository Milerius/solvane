import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { setImmediate as flush } from 'node:timers/promises';
import { fixture, hero, helm, herb, read, stands } from './test/fixture.mjs';
import { musicId } from './static/js/audio/index.js?v=32';
import { createLibrary } from './static/js/audio/manifest.js?v=32';
import { audioKind, monsterCue } from './static/js/audio/foley.js?v=32';

function shortcuts({app,game,hud,env,get}) {
  get('char-modal').close();
  const close=app.worldOverlays(game,hud,{close(){}});
  app.worldWindows(game,close,assert.fail,hud);
  return code=>env.window.onkeydown({code,key:code.slice(3).toLowerCase(),target:env.document.body,
    preventDefault(){},stopImmediatePropagation(){}});
}

const hound={kind:0,name:'Bell Hound',family_id:'clockwork',zone_id:'valdoria',level_range:[15,25],
  hp:120,follower_hp:90,ai_archetype:'Brute',lore:'Broken Chorus',resists:{solar:10,tide:0,gale:-5,root:0},
  drops:[{percent:25,condition:'Victory',item_id:helm.id}]};
const guide={
  families:[{id:'clockwork',name:'Clockwork Belfry Wardens'},{id:'archmonsters',name:'Archmonsters'},
    {id:'gearwolves',name:'Frost-Bound Gearwolves',zone_id:'rimehold',lore:'Brass hearts'}],
  monsters:[hound,{...hound,is_archmonster:true,name:'Pendulum-Seven'}],packs:[],
  items:[helm,herb],panoplies:[{name:'Vanguard',pieces:[helm.id,'blade','shield'],
    two_piece:{lock:4},three_piece:{dodge:5}}],
  professions:['Harvester','Alchemist','Artificer','Runesmith'],
  workshops:[{key:'forge',station_id:2}],recipes:[],
  workshop_recipes:[{output:helm.id,station_id:2,profession_id:2,minimum_level:2,xp:4,ingredients:[[herb.id,3]]}],
  zones:[{id:'valdoria',name:'Valdoria',level_range:[15,25]},
    {id:'rimehold',charted_only:true,locked:true,name:'Rimehold',level_range:[65,110],unlock_quest:'The Brass Icebreaker'}],
  districts:[],dungeons:[{zone_id:'valdoria',name:'Belfry',level_range:[20,25],rooms:['Spire Crown'],
    tiers:[{tier:3,enemy_pct:150,reward_pct:200,objective_pct:250,tokens:1}]}]
};

test('B filters canonical families, champions and frontier records, searches lore and previews gear',async()=>{
  const f=await fixture(), {game,replies,get,calls}=f, press=shortcuts(f);
  const fitting=[];
  game.preview_equipment=gear=>fitting.push([...gear]);
  game.cancel=()=>fitting.push(null);
  replies.push(guide);
  await press('KeyB');
  const results=get('guide-results'), tabs=get('guide-tabs'), query=get('guide-query');
  assert.equal(get('encyclopedia-modal').open,true);
  assert.equal(tabs.children.length,5);
  assert.match(results.textContent,/25%.*Sun-Crested Helm/);
  assert.match(results.textContent,/Gale -5%/);
  const select=i=>{
    const input=get('guide-filters').querySelectorAll('input')[i];
    input.checked=!input.checked;
    input.onchange();
  };
  select(1);
  assert.equal(results.querySelector('.beast-list').children.length,1);
  assert.match(results.textContent,/Pendulum-Seven/);
  select(2);
  assert.equal(results.querySelector('.beast-list').children.length,2);
  query.value='brass HEARTS';
  query.oninput();
  assert.equal(results.querySelector('.beast-list').children.length,1);
  assert.match(results.textContent,/Gearwolves/);
  tabs.children[1].click();
  assert.match(results.textContent,/Vanguard.*2pc.*3pc/);
  assert.match(results.querySelector('.cycles').style.backgroundImage,/item_icons_atlas.png/);
  results.querySelector('button').click();
  assert.equal(get('guide-view').hidden,false);
  tabs.children[2].click();
  assert.deepEqual(fitting,[[1,0,0,0],null]);
  select(0);
  assert.match(results.textContent,/No matches/);
  select(2);
  assert.match(results.textContent,/Artificer.*Forge.*3 × Ley Herb/);
  tabs.children[3].click();
  assert.match(results.textContent,/Resonance 3.*200%/);
  press('KeyM');
  await flush();
  assert.equal(get('encyclopedia-modal').open,false);
  assert.equal(get('row0').dataset.band,'Lv 15-25');
  const seal=get('frontier').firstElementChild;
  assert.match(seal.title,/Brass Icebreaker/);
  assert.match(seal.textContent,/RimeholdLv 65-110/);
  await press('KeyB');
  assert.equal(calls.filter(c=>c.url==='/api/encyclopedia').length,1);
});

const achievement={id:'districts',category:'exploration',name:'Seven Bells',description:'Visit',
  unlocked_at:100,claimed:false,title:'Isle Cartographer',points:25,xp:50,sunmarks:25};
const ledger={character_id:7,points:5,titles:[],active_title:null,achievements:[achievement,
  {...achievement,id:'locked',title:null,unlocked_at:null},{...achievement,id:'won',points:5,xp:10,sunmarks:5,category:'combat',title:null,claimed:true}]};
const paid={...ledger,points:30,titles:['Isle Cartographer'],achievements:[{...achievement,claimed:true},...ledger.achievements.slice(1)]};
const receipt={character_id:7,achievement_id:achievement.id,claimed:true,newly_claimed:true,character:{...hero,xp:55,kamas:50}};

test('U submits a single authenticated claim and applies the saved sheet, points, title and toast',async()=>{
  const f=await fixture(), {calls,get,replies,state,game}=f;
  const wallets=[];
  game.wallet=(coins,_,level,xp)=>wallets.push([coins,level,xp]);
  replies.push(ledger,receipt,paid);
  await shortcuts(f)('KeyU');
  assert.equal(calls.at(-1).url,'/api/achievements?character_id=7');
  assert.equal(calls.at(-1).auth,'Bearer test');
  const list=get('success-results'), tabs=get('success-tabs');
  assert.equal(tabs.children.length,6);
  assert.deepEqual(list.children.map(c=>c.dataset.state),['unlocked','locked','claimed']);
  assert.equal(list.querySelectorAll('button').length,1);
  const button=list.querySelector('button');
  await Promise.all([button.click(),button.click()]);
  assert.deepEqual(calls.filter(c=>c.method==='POST'),[{url:'/api/achievements/claim',method:'POST',
    auth:'Bearer test',body:{character_id:7,achievement_id:'districts'}}]);
  assert.equal(state.character.xp,55);
  assert.deepEqual(wallets.at(-1),[50n,2,55]);
  assert.equal(get('success-points').textContent,'30 Success Points');
  assert.match(get('title-list').textContent,/Isle Cartographer/);
  assert.match(get('success-toast').textContent,/Seven Bells.*50 XP.*25 Sunmarks/);
  assert.equal(list.firstElementChild.dataset.state,'claimed');
  tabs.children[2].querySelector('.category-choice').click();
  assert.equal(list.querySelector('button'),undefined);
});

test('Successes keeps a rejected claim available and never celebrates a duplicate receipt',async()=>{
  const f=await fixture(), {replies,get,state}=f;
  replies.push(ledger,new Error('offline'),ledger,{...receipt,newly_claimed:false},paid);
  const press=shortcuts(f);
  await press('KeyU');
  const list=get('success-results');
  await list.querySelector('button').click();
  assert.equal(state.character.xp,hero.xp);
  assert.match(get('success-toast').textContent,/could not be confirmed/);
  await list.querySelector('button').click();
  assert.equal(list.firstElementChild.dataset.state,'claimed');
  assert.doesNotMatch(get('success-toast').textContent,/Seven Bells/);
});

test('Walk There follows the live Chronicles selection to a stand, harvest, workshop and travel link',async()=>{
  const f=await fixture(hero,2), {game,state,hud,get}=f;
  const press=shortcuts(f), moves=[];
  game.walk_to_world=(x,z)=>moves.push([x,z]);
  const tracked=id=>get('objectives').children.find(row=>row.children[1].dataset.quest===id);
  const walk=id=>tracked(id).lastElementChild.click();
  assert.equal(get('quest-count').textContent,'1/3');
  await walk('Q0.1');
  assert.deepEqual(moves.at(-1),[-64.25,38.75]);
  game.space=()=>0;
  await walk('Q0.1');
  assert.deepEqual(moves.at(-1),[stands.bridge.x_mm/1000,stands.bridge.z_mm/1000]);
  game.space=()=>2;
  const m=state.character.milestones;
  m['quest_done:Q0.1']=1;
  hud.render();
  press('KeyJ');
  get('quest-list').children[3].children.find(e=>e.dataset.quest==='Q0.S1').click();
  get('chapter').querySelector('button').click();
  assert.equal(get('quest-count').textContent,'2/3');
  await get('chapter').querySelector('.route').children[1].click();
  assert.equal(get('quests-modal').open,true);
  const meta=JSON.parse(read('../../assets/runtime/dawnbreak_v2_meta.json'));
  const wheat=meta.harvest_sites.find(n=>n.resource==='sunwheat' && !n.protected_sample);
  const coords=n=>[n.stand.x,n.stand.z];
  assert.deepEqual(moves.at(-1),coords(wheat));
  m.dawnbreak_gathered_sites=1<<wheat.id;
  hud.render();
  await walk('Q0.S1');
  assert.deepEqual(moves.at(-1),coords(meta.workshops[1]));
  game.patrol_position=id=>id===7?[22,31]:[];
  game.patrol_info=()=>'Wisp';
  const point=await f.app.destination(game,{chapter:0},'echo_wisp',state.character);
  assert.deepEqual([point.x,point.z],[22,31]);
});

test('Placement honors all eight initiative slots, host consent, pad press and Ready shortcut',async()=>{
  const f=await fixture(), {app,env,get,game}=f, press=shortcuts(f);
  const order=[1,4,0,6,2,5,3,7], commands=[];
  Object.assign(game,{formation:()=>new Uint16Array([200,2,0,1,0,0,4,2,...order]),
    combat_name:i=>'Actor '+(i-4), encounter_id:()=>2,
    combat_unit:id=>[id===7?0:45,90,5,0,0,0,0,Number(id<4),...Array(23).fill(0)],
    host_action:(...v)=>commands.push(v), combat_stats:()=>[0,0,1,0,0,0,0],
    combat_action:v=>commands.push(v), combat_click:(x,y)=>commands.push(13*y+x)});
  const team=app.formation(game), line=get('initiative');
  team.paint({phase:0,local:0,acting:0,pending:0});
  team.tick();
  assert.equal(get('deployment-time').textContent,'20s');
  assert.deepEqual(line.children.map(c=>c.dataset.unit),order);
  assert.match(line.firstElementChild.textContent,/✓ Actor 1/);
  assert.equal(line.querySelector('i').style['--life'],'50%');
  assert.equal(line.lastElementChild.classList.contains('fallen'),true);
  get('admission').children[0].click();
  get('admission').children[1].click();
  env.document.body.classList.toggle('combat',true);
  get('world-canvas').onpointerdown({button:0,preventDefault(){},stopImmediatePropagation(){},clientX:12,clientY:12});
  press('Space');
  assert.deepEqual(commands,[[1,1n],[0,0n],168,10]);
  team.paint({phase:1,local:0,acting:6});
  assert.equal(get('admission').hidden,true);
  assert.equal(line.querySelector('.acting').dataset.unit,6);
});

test('Pack cards and nearby join, spectate and delayed round actions use public data',async()=>{
  const {app,game,get,env}=await fixture(), requests=[];
  game.pack_status=()=>[3,3,2,120,1,1,0,1,1];
  game.pack_action=(...args)=>requests.push(args);
  const tip=env.document.createElement('div');
  game.patrol_info=()=>'Pack\nBell Pup 3 7\nWisp 7 4\n30 10';
  app.packCard(game,3,tip,'XP');
  assert.match(tip.textContent,/Archmonster.*Gildwing.*Bell Pup · Lv\. 3.*Wisp · Lv\. 7.*Total level 10.*15%/);
  const box=get('fight-bubble');
  app.fightBubble(game)(false);
  box.children[1].click();
  box.children[2].click();
  game.public_round=()=>[3,7,0,255,1,168,41];
  app.fightBubble(game)(false);
  assert.match(box.textContent,/Round 7/);
  assert.equal(box.querySelector('b').style.gridArea,'13 / 13');
  box.querySelector('button').click();
  assert.deepEqual(requests,[[3,false],[3,true],[255,true]]);
});

test('Boss letterbox consumes Space and Escape once per chamber and closes at 2.5 seconds',async()=>{
  const f=await fixture(), {app,game,get}=f, press=shortcuts(f);
  let expire, delay;
  globalThis.setTimeout=(fn,ms)=>{expire=fn;delay=ms;return 1};
  game.encounter_id=()=>16;
  game.dungeon_stats=()=>[3,1];
  const camera=app.bossCamera(game), bars=get('cinematic');
  camera(1,0);
  assert.equal(delay,2500);
  assert.match(bars.textContent,/Bell-Archon/);
  press('Space');
  camera(2,1);
  assert.equal(bars.hidden,true);
  game.encounter_id=()=>14;
  camera(3,1);
  assert.match(bars.textContent,/Silent Crypt/);
  press('Escape');
  assert.equal(bars.hidden,true);
  assert.ok(!get('system-modal').open);
  camera(0,0);
  camera(1,1);
  assert.equal(bars.hidden,false);
  expire();
  assert.equal(bars.hidden,true);
});

test('v2 catalog merges with ambience and routes six loops and every attack, hit and death to Opus',async()=>{
  await fixture();
  const root='../../assets/runtime/audio/';
  globalThis.fetch=async url=>({ok:true,json:()=>JSON.parse(read(root+url.split('/').at(-1).split('?')[0]))});
  const library=createLibrary('/assets/audio'), {clips,v2}=await library.catalog();
  assert.ok(clips.has('music_combat_tactical'));
  const ids=new Set([musicId(v2,'Dawnbreak',1,false),...[0,1,2].map(n=>musicId(v2,'Exterior',n,false)),
    ...[14,16].map(n=>musicId(v2,'Exterior',0,true,n))]);
  assert.deepEqual(ids,new Set(Object.values(v2.music).map(m=>m.id)));
  for(const [kind,family] of [[16,'hollow_echo'],[2,'briar_thorn'],[0,'bell_hound'],
    [13,'bronze_sentinel'],[1,'tide_lurker'],[12,'bell_archon_boss']]) {
    for(const [i,event] of ['attack','hit','death'].entries()) {
      const id=monsterCue(v2,audioKind(kind),i);
      assert.equal(clips.get(id).file,'monsters/'+family+'_'+event+'.ogg');
      ids.add(id);
    }
  }
  assert.equal(ids.size,24);
  for(const id of ids) {
    const file=clips.get(id).file;
    const bytes=readFileSync(new URL(root+file,import.meta.url));
    assert.equal(bytes.toString('ascii',0,4),'OggS');
    assert.ok(bytes.includes('OpusHead'));
  }
  library.dispose();
});

test('A receipt from the last character cannot replace the current wallet or raise a toast',async()=>{
  const f=await fixture(), {game,replies,get,hud,state}=f;
  let finish;
  replies.push(ledger,new Promise(resolve=>{finish=resolve}));
  await shortcuts(f)('KeyU');
  const pending=get('success-results').querySelector('button').click();
  await flush();
  state.character={...hero,char_id:8,xp:101};
  hud.enter();
  game.wallet=assert.fail;
  finish(receipt);
  await pending;
  assert.equal(state.character.xp,101);
  assert.equal(get('success-toast').hidden,true);
});

test('The closest interactable pack has a card even without a pointer, including pack zero',async()=>{
  const {app,get,game}=await fixture();
  game.patrol_info=id=>'Pack '+id+'\nHound 2\nPup 1\n30 3';
  game.pack_status=()=>[0,2];
  const paint=app.patrolTip(game), tip=get('patrol-tip');
  get('interact').dataset.pack='0';
  paint(255,'en');
  assert.equal(tip.hidden,false);
  assert.ok(tip.classList.contains('targeted'));
  assert.match(tip.textContent,/Pack 0.*Hound · Lv\. 2.*Pup · Lv\. 1.*Total level 3.*10%/);
  get('interact').dataset.pack='';
  paint(255,'en');
  assert.equal(tip.hidden,true);
});

test('Story dialogue focuses a visible NPC and releases the camera after the final dialog closes',async()=>{
  const {app,game,hud,get}=await fixture(hero,2);
  get('char-modal').close();
  const focus=[];
  game.focus_speaker=id=>focus.push(id);
  assert.equal(app.questDialogue(hud,4),true);
  assert.deepEqual(focus,[4]);
  const quest=get('quest-modal'), npc=get('npc-modal');
  quest.close();
  npc.showModal();
  quest.onclose();
  assert.deepEqual(focus,[4]);
  npc.close();
  npc.onclose();
  assert.deepEqual(focus,[4,255]);
});

test('B uses all 22 atlas cells, sound IDs, preview lifecycle, exact rates and item links',async()=>{
  const f=await fixture(), {game,app,get,replies}=f, press=shortcuts(f);
  const meta=JSON.parse(read('../../assets/runtime/monster_portraits_meta.json'));
  app.installPortraits(meta);
  const cries=[], models=[];
  game.preview_monster=kind=>models.push(kind);
  game.cancel=()=>models.push(null);
  app.bus.on('MonsterSound',cue=>cries.push(cue));
  const monsters=Array.from({length:22},(_,id)=>({
    ...hound,id,kind:id<17?id:[7,2,4,0,1][id-17],name:meta[id].name,
    is_archmonster:meta[id].is_archmonster,is_boss:id===11 || id===12,audio_kind_id:audioKind(id),
    spells:[{name:'Chime Cleave',ap_cost:0,range:'Lane',element:'Neutral',power:28,effect_summary:'A marked lane.'}],
    drops:[{chance_bp:10000,condition:'win',item_id:helm.id},{percent:2,condition:'Tier 3 Unowned',item_id:herb.id}]
  }));
  replies.push({...guide,monsters});
  await press('KeyB');
  const results=get('guide-results'), rows=results.querySelectorAll('.beast-row');
  const pane=results.querySelector('.beast-dossier');
  assert.equal(results.querySelectorAll('.gold-star').length,5);
  assert.equal(rows[0].getAttribute('aria-pressed'),'true');
  const cells=new Set();
  for(let id=0;id<22;id++) {
    rows[id].click();
    const art=rows[id].querySelector('.beast-art').style;
    assert.match(art.backgroundImage,/monster_portraits_atlas.png/);
    assert.equal(art.backgroundSize,'400% 600%');
    cells.add(art.backgroundPosition);
    assert.equal(pane.querySelector('.beast-art').style.backgroundPosition,art.backgroundPosition);
    assert.equal(pane.querySelector('h3').textContent,meta[id].name);
    assert.equal(pane.querySelectorAll('.beast-resist').length,4);
    assert.doesNotMatch(pane.textContent,/undefined|NaN| · win/);
  }
  assert.equal(cells.size,22);
  assert.equal(pane.querySelector('.beast-frame').dataset.rank,'champion');
  rows[11].click();
  assert.equal(pane.querySelector('.beast-frame').dataset.rank,'boss');
  rows[12].click();
  assert.equal(pane.querySelector('.beast-frame').dataset.rank,'boss');
  assert.match(pane.textContent,/Chime Cleave.*Power 28.*marked lane/);
  pane.querySelector('.beast-cry').click();
  assert.deepEqual(cries,[{kind:16,event:0}]);
  pane.querySelector('.beast-model').click();
  assert.equal(pane.querySelector('canvas').hidden,false);
  rows[7].click();
  assert.deepEqual(models,[12,null]);
  assert.match(pane.textContent,/100%Victory.*2%Tier 3 Unowned/);
  const link=pane.querySelector('.drop-link');
  assert.match(link.querySelector('.cycles').style.backgroundImage,/item_icons_atlas/);
  link.click();
  assert.equal(results.querySelector('.located').dataset.item,helm.id);
  assert.equal(get('guide-tabs').children[1].getAttribute('aria-pressed'),'true');
});

test('Locate centers the correct chart and resets it on close without travel',async()=>{
  const f=await fixture(), {game,get,replies,travel}=f,press=shortcuts(f);
  const pack={id:10,level:4,base_xp:35,sunmarks:5,members:[{kind:0,leader:true}],zone_id:'dawnbreak',x_mm:1000,z_mm:2000};
  replies.push({...guide,packs:[pack,{...pack,id:0,zone_id:'valdoria'}]});
  game.patrol_position=id=>id===0?[2,3]:[];
  for(const [index,chart,pin] of [[0,'island-chart','isle-pack-pin'],[1,'diamond','atlas-pack-pin']]) {
    await press('KeyB');
    const results=get('guide-results');
    assert.match(results.textContent,/Pack 10.*35 XP · 5 Sunmarks/);
    results.querySelectorAll('.beast-locate')[index].click();
    assert.equal(get('encyclopedia-modal').open,false);
    assert.ok(get('map').classList.contains('visible'));
    assert.equal(get(pin).getAttribute('visibility'),'visible');
    const [x,y,w,h]=get(chart).getAttribute('viewBox').split(' ').map(Number);
    const [cx,cy]=get(pin).getAttribute('transform').slice(10,-1).split(' ').map(Number);
    assert.ok(Math.abs(cx-x-w/2)<.01 && Math.abs(cy-y-h/2)<.01);
    if(!index) assert.deepEqual([cx,cy],[850,760]);
    get('close').click();
    assert.equal(get(pin).getAttribute('visibility'),'hidden');
  }
  assert.deepEqual(travel,[]);
});
