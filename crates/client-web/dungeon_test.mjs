import { paperdollFixture } from './test/doll.mjs';
import './test/coverage.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import { setImmediate as flush } from 'node:timers/promises';
import { fixture, hero, quests, read, catalog, helm } from './test/fixture.mjs';

const meta=JSON.parse(read('../../assets/runtime/equipment_sets_meta.json'));
const chest={mob:16,tier:2,xp:525,sunmarks:70,items:[['token_boss_relic',2]]};
const status={
  character_id:hero.char_id, last_chest:chest,
  dungeons:[{mob:16,story:false,max_tier:2,key:'key_bell_belfry',keys:2}],
  tiers:['Resonant','Harmonic','Ascendant'].map((name,i)=>({
    name,tier:i+1,enemy_percent:[120,145,175][i],reward_percent:[140,175,210][i]
  })),
  tonics:[{item:'tonic_sundew',stock:1,code:1,heal:36},{item:'tonic_saltleaf',stock:2,code:16,heal:60}]
};
const route='/api/dungeons?character_id=7';

test('hatch shares the streamed hall and both casts, shows server tier costs and sends one typed descent',async()=>{
  const {hud,game,app,get,replies,calls,zoneRequests,uploads,env}=await fixture();
  get('char-modal').close();
  app.worldOverlays(game,hud,{close(){}});
  const sent=[];
  game.descend=(...args)=>sent.push(args);
  replies.push(status);
  env.window.openWorldSite(19);
  const rooms=await app.loadBelfry(game);
  await flush();
  assert.deepEqual(rooms.map(r=>r.tile_origin),[[-6,0,-6],[-6,1,-26],[-7,2.4,-48]]);
  assert.deepEqual(zoneRequests,[['GET','/api/zone-meta/belfry']]);
  assert.deepEqual(uploads.map(([i])=>i).sort(),[6,8,9]);
  assert.ok(uploads.every(([,bytes])=>bytes>1000));
  assert.equal(get('dungeon-modal').open,true);
  assert.match(get('gate-rooms').textContent,/Navigators Nave.*Pendulum Gallery.*Spire Crown/);
  assert.equal(calls.at(-1).auth,'Bearer test');
  assert.equal(calls.at(-1).url,route);
  const cards=get('gate-tiers').children;
  assert.equal(cards.length,4);
  assert.deepEqual(cards.map(c=>c.disabled),[true,false,false,true]);
  assert.match(cards[2].textContent,/Harmonic.*145%.*175%.*1 key/);
  assert.match(get('gate-stock').textContent,/×2/);
  assert.match(get('gate-chest').textContent,/Tier 2.*525 XP.*70 Sunmarks/);
  cards[2].click();
  cards[1].click();
  assert.deepEqual(sent,[[16,2]]);
  assert.equal(get('dungeon-modal').open,false);
});

test('crypt lobby waits for stonework and shares its boss pack with Dawnbreak',async()=>{
  const {hud,game,get,replies,uploads,zoneRequests,app}=await fixture();
  get('char-modal').close();
  const sent=[];
  game.descend=(...args)=>sent.push(args);
  replies.push({...status,dungeons:[{...status.dungeons[0],mob:14,story:true,key:'key_silent_crypt'}]});
  await hud.dungeon(14);
  assert.deepEqual(zoneRequests,[['GET','/api/zone-meta/crypt']]);
  assert.deepEqual(uploads.map(([i])=>i).sort((a,b)=>a-b),[8,10]);
  await app.loadIsland(game);
  assert.equal(uploads.filter(([i])=>i===8).length,1);
  assert.match(get('gate-rooms').textContent,/Silt Steps.*Counterweight Hall.*Wardens Vault/);
  get('gate-tiers').children[0].click();
  assert.deepEqual(sent,[[14,0]]);
});

test('zero stock gates replays, host IDs keep all 64 bits and stale receipts cannot admit',async()=>{
  const {hud,game,get,replies}=await fixture();
  get('char-modal').close();
  const joined=[];
  game.dungeon_host=()=>7n;
  game.join_dungeon=id=>joined.push(id);
  replies.push({...status,dungeons:[{...status.dungeons[0],keys:0}]});
  await hud.dungeon(16);
  assert.ok(get('gate-tiers').children.every(c=>c.disabled));
  for(const id of ['7','13.5','18446744073709551616','9007199254740993']) {
    get('gate-host').value=id;
    get('gate-join').click();
  }
  assert.deepEqual(joined,[9007199254740993n]);
  const late=Promise.withResolvers();
  replies.push(late.promise);
  const open=hud.dungeon(16);
  get('dungeon-modal').close();
  late.resolve(status);
  await open;
  assert.equal(get('gate-tiers').children.length,0);
});

test('placement, north chime, thirteen warning rows and local tonic use follow the snapshot',async()=>{
  const {app,game,get,replies,calls}=await fixture();
  const stats=new Int16Array([3,2,2,21,0,1,1,6,1,0,0,0,0,0,0,0,0,0,0,0,0,4096]);
  const unit=new Uint32Array(25),sent=[];
  unit[1]=100;
  unit[3]=3;
  unit[7]=1;
  unit[19]=20;
  Object.assign(game,{dungeon_host:()=>15n,encounter_id:()=>16,dungeon_stats:()=>stats,
    combat_unit:id=>id<2?unit:[],use_tonic:code=>sent.push(code)});
  replies.push(status);
  const paint=app.dungeonHud(game),banner=get('boss-phase'),bar=get('tonic-bar');
  paint(1,0,1,false);
  await flush();
  assert.match(banner.textContent,/Spire Crown.*Tier 2.*Host ID 15.*Ready 1\/2/);
  assert.equal(bar.hidden,true);
  paint(2,1,1,true);
  assert.match(banner.textContent,/Phase 2.*Chime Shield.*North.*Pulse 21/);
  assert.equal(banner.classList.contains('pulse'),true);
  assert.match(bar.textContent,/2 AP.*1\/run.*Sundew \+36 HP.*Saltleaf \+60 HP/);
  bar.children[2].click();
  bar.children[2].click();
  assert.deepEqual(sent,[16]);
  stats[6]=3;
  stats[7]=-2;
  stats[4]=2;
  stats[21]=0;
  paint(3,1,1,true);
  assert.match(banner.textContent,/Exposed · 2/);
  assert.equal(banner.classList.contains('pulse'),false);
  assert.ok(bar.querySelectorAll('button').every(b=>b.disabled));
  stats[6]=0;
  unit[3]=1;
  paint(4,1,1,true);
  assert.ok(bar.querySelectorAll('button').every(b=>b.disabled));
  unit[3]=2;
  paint(4,1,1,true);
  bar.children[1].click();
  assert.deepEqual(sent,[16,1]);
  stats[2]=0;
  paint(5,1,1,true);
  assert.equal(bar.hidden,true);
  paint(5,2,1,false);
  assert.equal(banner.hidden,true);
  assert.equal(calls.filter(c=>c.url===route).length,1);
});

test('a managed victory displays the authenticated chest and skips the regional seal and prior drop',async()=>{
  const {app,game,get,replies,hud}=await fixture();
  game.encounter_id=()=>16;
  game.dungeon_stats=()=>[3,3,2];
  app.combatOutcome(['Turn','Continue'],2,0,0,0,false,3,29,25,[],16);
  replies.push({characters:[{...hero,last_drop_item:helm.id}]},status);
  await hud.victory(2,false);
  assert.equal(get('seal').hidden,true);
  assert.equal(get('drop-item').hidden,true);
  assert.match(get('relic-chest').textContent,/Relic Chest.*525 XP.*token boss relic ×2/);
  hud.resetRewards();
  assert.equal(get('relic-chest').hidden,true);
});

test('one StoryStep is sent at the acknowledged stand and the sheet refresh waits for the reply',async()=>{
  const {game,hud,app,get,calls,replies}=await fixture({...hero,milestones:{'quest_done:Q0.5':1}});
  get('char-modal').close();
  const sent=[],panel=get('story-steps');
  let ack=false;
  app.storySteps.push({key:'span_map_talk',requires:'quest_done:Q0.5',space_id:0,code:1,x_mm:5250,z_mm:-250});
  game.story_near=(x,z)=>x===5250 && z===-250;
  game.story_pending=()=>!ack;
  game.story_step=code=>sent.push(code);
  hud.story.frame();
  panel.firstElementChild.click();
  panel.firstElementChild.click();
  hud.story.frame();
  assert.deepEqual(sent,[1]);
  assert.equal(calls.length,2);
  ack=true;
  replies.push({characters:[{...hero,milestones:{span_map_talk:1}}]});
  hud.story.frame();
  await flush();
  hud.story.frame();
  assert.equal(calls.at(-1).url,'/api/auth/session');
  assert.equal(panel.hidden,true);
});

for(const answer of ['knock','lift']) test('Act I finale commits only the chosen answer '+answer,async()=>{
  const completed=Object.fromEntries(quests.map(q=>['quest_done:'+q.id,1]));
  const saved={...hero,milestones:{...completed,belfry_cleared:1,bellkeeper:1}};
  const {app,hud,get,calls,replies}=await fixture(saved);
  get('char-modal').close();
  app.actQuests.push({...quests[0],chapter:3,id:'Q3.1',region:'Valdoria',npc_id:'bellkeeper',npc_name:'Keeper'});
  assert.equal(app.questDialogue(hud,0),true);
  get('quest-action').click();
  assert.match(get('quest-lore').textContent,/Knock twice/);
  assert.match(get('quest-action').textContent,/Lift the bell/);
  replies.push({character:{...saved,milestones:{...saved.milestones,'quest_done:Q3.1':1}}});
  await get(answer==='knock'?'quest-lore':'quest-action').click();
  assert.deepEqual(calls.at(-1).body,{char_id:7,quest_id:'Q3.1',answer});
  assert.equal(get('quest-modal').open,false);
});

test('all 16 Cycles cells and 12 socket previews match the shipped metadata without saving',async()=>{
  const items=Object.entries(meta.items).map(([id,{node}])=>{
    const [,slot,n]=node.split('_');
    return {...helm,id,kind:node.startsWith('Equip_')?'gear':'key',
      slot:slot==='Helm'?'head':slot.toLowerCase(),piece_index:Number(n)};
  });
  const inventory=Object.fromEntries(items.map(i=>[i.id,1]));
  const {app,game,get,state,saves,hud}=await fixture({...hero,inventory},0,{...catalog,items});
  const doll=paperdollFixture(game,hud,get),cells=new Set();
  for(const [id,{atlas_cell:[x,y]}] of Object.entries(meta.items)) {
    const {style}=app.atlasIcon(id);
    assert.match(style.backgroundImage,/textures\/item_icons_atlas\.png\?v=32/);
    assert.equal(style.backgroundPosition,x*100/3+'% '+y*100/3+'%');
    cells.add(style.backgroundPosition);
  }
  assert.equal(cells.size,16);
  assert.equal(get('gear-slots').querySelectorAll('.cycles').length,1);
  const socket=get('gear-slots').firstElementChild.firstElementChild;
  socket.onpointerenter();
  assert.deepEqual(doll.frame(),hero.equipment);
  socket.onpointerleave();
  assert.deepEqual(doll.leave(),hero.equipment);
  const grid=get('gear-grid');
  assert.equal(grid.children.length,12);
  for(const tile of grid.children) {
    tile.onpointerenter();
    const expected=hero.equipment.slice();
    expected[+tile.dataset.slot]=+tile.dataset.piece;
    assert.deepEqual(doll.frame(),expected);
    if(+tile.dataset.slot===3) assert.equal(doll.samples.at(-1).yaw,Math.PI);
    doll.frame();
    assert.equal(get('item-view').hidden,false);
    tile.onpointerleave();
    assert.deepEqual(doll.leave(),hero.equipment);
  }
  grid.children[2].click();
  assert.equal(get('item-view').hidden,false);
  grid.children[2].onblur();
  doll.leave();
  assert.equal(get('item-view').hidden,false);
  grid.children[1].onfocus();
  get('char-modal').close();
  hud.preview.frame();
  assert.equal(doll.live.size,0);
  assert.equal(get('item-view').hidden,true);
  assert.deepEqual(state.character.equipment,hero.equipment);
  assert.deepEqual(saves,[]);
});
