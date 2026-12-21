import { grades, items } from './test/gear.mjs';
import { paperdollFixture } from './test/doll.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';
import {setImmediate as flush} from 'node:timers/promises';
import {fixture, hero, catalog, read, css} from './test/fixture.mjs';

// Exercise the actual Order/Way assignments and names, including the gap at Order 5.
const orders=[0,1,2,3,4,6], levels=[1,1,1,2,3,5,7,9,11,13,15,18];
const names=[...read('../../data/content/spells.toml').matchAll(/^name = "([^"]+)"$/gm)].map(m=>m[1]);
const rules=read('../sim-core/src/world/combat/ways.rs');
const spells=[...rules.matchAll(/^    (\[[\d, ]+\]), \/\/ (\d+)/gm)].map(([,row,key],i)=>{
  const [ap,mp,lp,min_range,max_range,branch,los,aim,center,area,cooldown,casts_per_turn]=JSON.parse(row);
  return {id:+key,name:names[i],order:orders[Math.floor(i/12)],unlock_level:levels[i%12],branch,
    element:['Solar','Tide','Gale','Root','Order'][branch],ap,mp,lp,min_range,max_range,los:!!los,
    aim:['Free','Linear','Diagonal'][aim],center:'EASVG'[center],
    area:['Single','Cross1','Circle2','Ring1','Line3','Cone3'][area],cooldown,casts_per_turn,
    effects:i===8?['Damage(38)','ConsumeState(Burn)']:['Shield(12)']};
});
const passives=orders.flatMap((order,i)=>[4,12].map((unlock_level,j)=>({
  id:128+i*2+j,order,unlock_level,name:'Badge '+j,summary:'Gain shield.'})));
const book={spells,passives,empty:255};
const worn=['helm_sun_crest',null,'weapon_bell_hammer',null,'amulet_unrung_heart',null,null,null,'ring_stillness',null,null,null];
const deck={slots:spells.slice(0,10).map(s=>s.id),passive_id:0};
const build={...hero,version:4,level:45,worn,slots:worn,equipment_items:worn,equipment_bytes:[1,1,0,0],
  deck,offhand_locked:true,stats:{...hero.stats,resist:[0,0,0,0]},inventory:Object.fromEntries(items.map(i=>[i.id,1]))};
const panoplies=Array.from({length:8},(_,i)=>({name:'Set '+i,required_count:5,
  pieces:[worn[0],worn[2],'a','b','c'],thresholds:[{ap:1},{lock:5},{dodge:5},{mp:1}]}));
const snapshot={...catalog,items,panoplies,catalog_rev:'act1.27.1'};
const start=(hero=build)=>fixture(hero,0,snapshot,book);

test('all 72 named icons and costs match the six Orders and four tabs',async()=>{
  const {app,get}=await start();
  assert.equal(spells.length,72);
  const svg=read('static/css/ways.svg');
  const icons=new Set(),paths=new Set();
  for(const order of orders) {
    const tabs=app.orderTabs(book,order);
    assert.deepEqual(tabs.map(t=>t.spells.length),[3,3,3,3]);
    assert.deepEqual(tabs.map(t=>t.passives.length),[0,0,0,2]);
    assert.equal(tabs[3].title,'Utility & Passives');
    assert.equal(new Set(tabs.map(t=>t.branch)).size,4);
  }
  const button=get('spells').children[0];
  for(const spell of spells) {
    app.paintSpell(button,0,spell,{cooldown:2});
    const [art,title,pips,,cooldown]=button.children;
    assert.equal(title.textContent,spell.name);
    assert.ok(svg.includes('<title>'+spell.name+'</title>'));
    const path=svg.match(new RegExp('<path id="s'+spell.id+'"[^>]* d="([^"]+)"'));
    assert.ok(path);
    paths.add(path[1]);
    assert.match(art.style.backgroundImage,/ways\.svg\?v=32/);
    icons.add(art.style.backgroundPosition);
    assert.equal(+button.dataset.element,spell.branch);
    assert.deepEqual(pips.children.map(p=>p.hidden),[!spell.ap,!spell.mp,!spell.lp]);
    assert.equal(cooldown.textContent,'2');
  }
  assert.equal(icons.size,72);
  assert.equal(paths.size,72);
  app.paintSpell(button,8,spells[8]);
  const label=button.getAttribute('aria-label');
  for(const term of ['Solar','4 AP','2 LP','Range 1-4','Cross1','Cooldown 1','ConsumeState(Burn)','+25%']) {
    assert.ok(label.includes(term),term);
  }
});

test('deck swaps, replaces and persists a preferred badge with each authoritative save',async()=>{
  const {get,state,calls,replies}=await start();
  const bar=get('deck-slots'), tabs=get('way-tabs'), cards=get('spell-cards');
  assert.equal(bar.children.length,10);
  assert.equal(get('spells').children.length,10);
  assert.equal(tabs.children.length,4);
  const slots=[41,33,34,35,36,37,38,39,40,32];
  async function save(button,slots,passive_id=0) {
    const deck={slots,passive_id};
    replies.push({character:{...build,deck}});
    await button.click();
    assert.deepEqual(calls.at(-1),{method:'POST',url:'/api/character/deck',auth:'Bearer test',body:{character_id:7,...deck}});
    assert.deepEqual(state.character.deck,deck);
    assert.deepEqual(get('spells').children.map(el=>+el.dataset.spell),slots);
  }
  bar.children[0].click();
  await save(bar.children[9],slots);
  tabs.children[2].click();
  cards.children[2].click();
  const updated=[42,...slots.slice(1)];
  await save(bar.children[0],updated);
  tabs.children[3].click();
  await save(cards.children.at(-1),updated,129);
  assert.equal(calls.filter(c=>c.url==='/api/spells').length,1);
});

test('level gates, empty slots and failed deck edits retain the confirmed deck',async()=>{
  const deck={slots:[32,33,34,...Array(7).fill(255)],passive_id:0};
  const {get,state,calls}=await start({...build,deck,level:1});
  const locked=get('spell-cards').children.find(b=>b.dataset.spell===35);
  assert.equal(locked.dataset.locked,'true');
  assert.equal(locked.draggable,false);
  locked.click();
  assert.match(get('anatomy-type').textContent,/Locked Lv 2/);
  assert.equal(calls.some(c=>c.url==='/api/character/deck'),false);
  assert.equal(+get('spells').children[9].dataset.spell,255);
  const bar=get('deck-slots');
  bar.children[0].click();
  await bar.children[9].click();
  assert.equal(calls.at(-1).body.slots[0],255);
  assert.deepEqual(state.character.deck,deck);
  assert.equal(bar.inert,false);
});

test('Digit1 through Digit0 use physical key codes, ignore repeats and leave Space for end turn',async()=>{
  const {get,game,app,hud,env}=await start();
  get('char-modal').close();
  env.document.body.classList.toggle('combat',true);
  const actions=[];
  game.combat_stats=()=>[1,0,1,1,255,0,1];
  game.combat_action=slot=>actions.push(slot);
  app.worldKeys(game,{},()=>{},()=>{},()=>{},hud);
  const press=(code,repeat=false)=>env.window.onkeydown({code,key:'é',repeat,target:env.document.body,
    preventDefault(){},stopImmediatePropagation(){}});
  for(const n of '1234567890') press('Digit'+n);
  press('Digit8',true);
  press('Space');
  assert.deepEqual(actions,[0,1,2,3,4,5,6,7,8,9,10]);
});

test('all 44 items resolve in the published atlases and seven exact rarity frames',async()=>{
  const {app,get}=await start();
  const base=JSON.parse(read('../../assets/runtime/equipment_sets_meta.json'));
  const addon=JSON.parse(read('../../assets/runtime/item_icons_adr27_meta.json'));
  app.installItems(base,addon);
  assert.equal(items.length,44);
  const slices=new Set();
  for(const item of items) {
    const art=app.atlasIcon(item.id);
    assert.ok(art,item.id);
    slices.add(art.style.backgroundImage+' '+art.style.backgroundPosition);
    const tile=get('gear-grid').children.find(el=>el.dataset.item===item.id);
    assert.equal(tile.dataset.rarity,item.rarity);
  }
  assert.equal(slices.size,44);
  const colors=['#d8d5c8','#3ad29f','#4ea8ff','#f59e0b','#fbbf24','#f43f5e','#c084fc'];
  grades.forEach((g,i)=>assert.ok(css.includes('[data-rarity='+g+']{--quality:'+colors[i]+'}')));
});

test('paperdoll columns reflect slot masks, 2H lock, reserved companion and unique equipment',async()=>{
  const {app,get}=await start();
  const columns=get('gear-slots').children.map(row=>row.firstElementChild);
  assert.deepEqual(columns.map(b=>+b.dataset.slot),[0,4,5,6,7,10,1,2,3,8,9,11]);
  assert.equal(columns[8].title,'Locked by 2H Weapon');
  assert.equal(columns[8].disabled,true);
  assert.equal(columns[11].title,'Act I Reserved');
  assert.equal(columns[11].disabled,true);
  assert.equal(get('chase-limits').textContent,'Relic 1/1Epic 1/1');
  assert.match(app.conflict(build,app.itemsById.get('charm_tideglass'),10),/Relic/);
  assert.match(app.conflict({...build,offhand_locked:false},app.itemsById.get('offhand_bark_sun'),3),/Epic/);
  assert.equal(get('panoply-tiers').children.length,8);
  const set=get('panoply-tiers').firstElementChild;
  assert.deepEqual(set.children.slice(1).map(el=>el.dataset.active),['true','false','false','false']);
  assert.match(set.textContent,/2pc.*3pc.*4pc.*5pc/);
  assert.match(get('masteries').textContent,/Mastery.*Solar/);
});

test('Ring 2 uses slot 9 in preview and commit, and projections never update the live build',async()=>{
  const {get,game,calls,replies,state,saves,hud}=await start();
  const doll=paperdollFixture(game,hud,get);
  hud.equipment.resume();
  assert.deepEqual(doll.frame(),build.equipment_bytes);
  const tile=id=>get('gear-grid').children.find(el=>el.dataset.item===id);
  get('gear-slots').children[10].firstElementChild.click();
  assert.equal(tile('helm_sun_crest').hidden,true);
  assert.equal(tile('ring_echo').hidden,false);
  const projected={...build,stats:{...build.stats,max_hp:191}};
  replies.push({character:projected,auto_removed:null});
  tile('ring_echo').click();
  await flush();
  const body={character_id:7,slot:9,item_id:'ring_echo',catalog_rev:snapshot.catalog_rev,expected_version:'4'};
  assert.equal(calls.at(-1).url,'/api/character/equip/preview');
  assert.deepEqual(calls.at(-1).body,body);
  assert.match(get('compare-body').textContent,/\+19/);
  assert.equal(state.character.worn[9],null);
  const gear=worn.with(9,'ring_echo');
  replies.push({character:{...projected,version:5,worn:gear,slots:gear,equipment_items:gear}});
  await get('apply-item').click();
  await flush();
  const commit=calls.find(c=>c.url==='/api/character/equip').body;
  assert.match(commit.request_id,/^\d+$/);
  assert.deepEqual(commit,{...body,request_id:commit.request_id});
  assert.deepEqual(state.character.worn,gear);
  assert.equal(saves.length,0);
});

test('walk from a sealed pack through a cleared chamber, drink a tonic and open the paid boss receipt once',async()=>{
  const {get,app,game,replies,hud,env}=await start();
  get('char-modal').close();
  let view=[1,0,0,1,56,100,2,0],receipt='';
  const events=[],actions=[];
  app.bus.on('AudioCue',cue=>events.push(cue));
  game.room_stats=()=>view;
  game.room_interact=()=>actions.push(view[2]);
  game.use_tonic=code=>actions.push(code);
  game.take_boss_loot=()=>{const text=receipt;receipt='';return text};
  game.dungeon_stats=()=>[1,0,2,0,0,0,0];
  const draw=app.dungeonRoom(game,hud), action=get('room-action');
  draw(0,0);
  assert.equal(get('room-hud').dataset.seal,'sealed');
  assert.equal(action.hidden,true);
  view[2]=1;
  draw(0,0);
  assert.match(action.textContent,/E \/ F.*Engage Pack/);
  action.click();
  view=[];
  draw(1,0);
  assert.equal(get('room-hud').hidden,true);
  replies.push({character_id:7,tonics:[{item:'tonic',heal:20,code:7,stock:1}]});
  view=[5,0,0,1,56,100,0,0];
  draw(0,0);
  draw(0,0);
  await flush();
  assert.equal(get('room-hud').dataset.seal,'cleared');
  assert.deepEqual(events,['ui_bell_confirm']);
  assert.match(get('room-hint').textContent,/golden arch/);
  get('room-tonics').firstElementChild.click();
  replies.push({characters:[build]});
  view[4]=76;
  draw(0,0);
  await flush();
  assert.equal(get('room-tonics').hidden,true);
  view=[10,1,0,1,76,100,2,0];
  draw(0,0);
  assert.match(get('room-hint').textContent,/party/);
  assert.match(get('room-name').textContent,/2 \/ 3/);
  replies.push({characters:[build]});
  view=[23,0,2,1,76,100,0,0];
  draw(0,0);
  assert.match(action.textContent,/Open Boss Chest/);
  action.click();
  assert.deepEqual(actions,[1,7,2]);
  receipt='1 234 18446744073709551615\nhelm_sun_crest 1';
  view=[55,0,0,1,76,100,0,0];
  draw(0,0);
  assert.ok(get('boss-loot').open);
  assert.match(get('boss-items').textContent,/Helm Sun Crest ×1/);
  assert.equal(get('boss-rewards').textContent,'+234 XP · +18446744073709551615 Sunmarks');
  assert.equal(get('seal-state').textContent,'Exit Arch');
  get('boss-done').click();
  view=[];
  draw(0,0);
  assert.equal(get('boss-loot').open,false);
  assert.equal(env.document.body.classList.contains('walking'),false);
  await flush();
});

test('combat uses the frozen tenth spell, cooldown and MP from the current turn, then restores the saved deck',async()=>{
  const {app,game,hud,get}=await start();
  let active=true, cooldown=2, mp=0;
  const actions=[];
  Object.assign(game,{
    formation:()=>[300,0,0,0,0,0,1,0,0,1],
    combat_stats:()=>active?[18,0,1,1,255,0,1,0,0,0,0,0]:[18,0],
    combat_unit:id=>id?[]:[130,172,0,6,mp,6,6,1,...Array(13).fill(0),2,16,1,0,7],
    combat_spell:slot=>slot===9?[2,0,2,4,0,22,0,0,38,0,2,cooldown,0]:[],
    combat_name:()=>'',combat_revision:()=>1,combat_hover:()=>255,combat_floaters:()=>[],
    combat_action:slot=>actions.push(slot)
  });
  const frame=app.combatHud(game,()=>get('char-modal').close(),hud,{combat(){}});
  frame(true);
  const card=get('spells').children[9];
  card.onpointerenter();
  assert.equal(get('tip-name').textContent,spells[6].name);
  assert.match(get('tip-cost').textContent,/1 MP/);
  assert.match(get('tip-special').textContent,/Ready in 2 turns/);
  assert.equal(card.lastElementChild.textContent,'2');
  card.click();
  cooldown=0;
  frame(true);
  assert.equal(card.getAttribute('aria-disabled'),'true');
  mp=1;
  frame(true);
  assert.ok(card.lastElementChild.hidden);
  card.click();
  assert.deepEqual(actions,[9]);
  active=false;
  frame(true);
  assert.equal(+card.dataset.spell,deck.slots[9]);
});

test('hover on a two-handed weapon removes the model shield only in preview and reports automatic removal',async()=>{
  const gear=worn.with(2,'weapon_eddy_crook').with(3,'offhand_sun_buckler');
  const current={...build,worn:gear,slots:gear,equipment_items:gear,offhand_locked:false,
    equipment_bytes:[1,2,2,0],equipment:[1,2,2,0]};
  const {game,get,replies,state,hud}=await start(current);
  const doll=paperdollFixture(game,hud,get);
  hud.equipment.resume();
  const hammer=get('gear-grid').children.find(el=>el.dataset.item==='weapon_bell_hammer');
  replies.push({character:build,auto_removed:gear[3]});
  hammer.onpointerenter();
  await flush();
  assert.deepEqual(doll.frame(),[1,1,0,0]);
  assert.match(get('compare-body').textContent,/Returns Sun Buckler to bag/);
  hammer.onpointerleave();
  assert.deepEqual(doll.leave(),[1,7,2,0]);
  assert.deepEqual(state.character.worn,gear);
});

test('Continue, Escape and Enter clear victory online and after a mid-result disconnect',async()=>{
  for(const key of [null,'Escape','Enter']) for(const offline of [false,true]) {
    const {app,env,game,get,hud,replies}=await start();
    get('char-modal').close();
    let action,cleared=false,focused=false,online=true;
    const result=get('combat-result');
    const unit=[130,172,0,6,3,6,6,1,...Array(24).fill(0)];
    Object.assign(game,{
      combat_stats:()=>cleared?[4,0]:[4,0,2,0,255,0,2,0,0,0,0,1,35,5,0,0,35,46,8,1,0,0],
      combat_unit:()=>unit,combat_spell:()=>[],combat_revision:()=>1,encounter_id:()=>10,
      online:()=>online,combat_action:slot=>{action=slot;cleared=true}
    });
    app.worldKeys(game,{},assert.fail,()=>{},assert.fail,hud);
    const frame=app.combatHud(game,()=>{},hud,{combat(){}});
    env.document.body.dataset.map='dawnbreak';
    replies.push({characters:[build]});
    frame(true);
    await flush();
    assert.equal(result.hidden,false);
    assert.equal(get('interact').hidden,true);
    get('world-canvas').focus=()=>{focused=true};
    if(offline) { online=false;cleared=true; }
    get('previews').append('stale');
    get('combat-floaters').append('stale');
    if(key) env.window.onkeydown({code:key,key,target:get('continue'),preventDefault(){},stopImmediatePropagation(){}});
    else get('continue').click();
    assert.equal(action,12);
    assert.equal(result.hidden,true);
    assert.equal(env.document.body.classList.contains('combat'),false);
    assert.equal(get('previews').textContent+get('combat-floaters').textContent,'');
    assert.equal(focused,true);
    frame();
    assert.equal(result.hidden,true);
  }
});

test('HUD failures are logged once each while frames, heartbeat driver and siblings keep running',async t=>{
  const {app}=await start();
  const frames=[],times=[],errors=[],story=[],crowd=[];
  globalThis.requestAnimationFrame=fn=>frames.push(fn);
  t.mock.method(console,'error',(...args)=>errors.push(args));
  const fail=()=>{throw new Error('injected HUD fault')};
  const hud={preview:{frame:fail},story:{frame:()=>story.push(1)},glyphs:()=>{}};
  app.startFrames({frame:t=>times.push(t)},hud,fail,t=>crowd.push(t));
  for(const time of [0,2100,4200]) {
    assert.equal(frames.length,1);
    frames.shift()(time);
  }
  assert.deepEqual(times,[0,2100,4200]);
  assert.deepEqual(crowd,times);
  assert.equal(story.length,3);
  assert.equal(errors.length,2);
  assert.equal(frames.length,1);
});

test('a failed reward refresh does not report a live world socket as disconnected',async t=>{
  const {game,hud,replies,app}=await start();
  const notes=[];
  t.mock.method(console,'warn',()=>{});
  game.notify=key=>notes.push(key);
  replies.push(new Error('session refresh unavailable'));
  await hud.victory(4,false);
  assert.deepEqual(notes,['accounts_unavailable']);
  game.room_stats=()=>[3|4|16,0,2,1,100,100,0,0];
  replies.push(new Error('dungeon refresh unavailable'));
  app.dungeonRoom(game,hud)();
  await flush();
  assert.deepEqual(notes,['accounts_unavailable','accounts_unavailable']);
});

test('defeat closes before a failed world redraw and retries the same revision',async()=>{
  const {app,game,hud,get,env}=await start();
  get('char-modal').close();
  let rev=1, attempts=0;
  Object.assign(game,{
    combat_stats:()=>rev===1?[4,0,2,0,255,1,2,0,0,0,0,1]:[4,0],
    combat_unit:()=>[0,172,0,6,3,6,6,1,...Array(24).fill(0)],combat_spell:()=>[],
    combat_revision:()=>rev,encounter_id:()=>10
  });
  const frame=app.combatHud(game,()=>{},{...hud,render(){
    if(++attempts===1) throw new Error('redraw failure');
  }},{combat(){}});
  frame();
  assert.equal(get('combat-result').hidden,false);
  rev++;
  assert.throws(()=>frame(),/redraw failure/);
  assert.equal(get('combat-result').hidden,true);
  assert.equal(env.document.body.classList.contains('combat'),false);
  frame();
  assert.equal(attempts,2);
});

test('an offline terminal receipt releases native menus and restores the pinned layout even on a failed action',async t=>{
  const {app,env,game,get,hud}=await start();
  const result=get('combat-result'),wm=hud.atelier;
  wm.open('char-modal',true);
  get('char-modal-pin').click();
  wm.open('characteristics');
  get('characteristics-shade').click();
  get('system-modal').showModal();
  get('identity-modal').showModal();
  get('privy-modal').showModal();
  const errors=[];
  t.mock.method(console,'error',(...args)=>errors.push(args[0]));
  Object.assign(game,{
    combat_stats:()=>[4,0,3,0,255,1,2,0,0,0,0,1],combat_unit:()=>[0,172,0,6,3,6,6,1,...Array(24).fill(0)],
    combat_spell:()=>[],combat_revision:()=>11,encounter_id:()=>10,online:()=>false,
    combat_action:slot=>{assert.equal(slot,12);throw Error('dropped connection')}
  });
  const frame=app.combatHud(game,()=>{},hud,{combat(){}});
  frame(true);
  assert.equal(app.blockingDialog(),undefined);
  assert.equal(result.hidden,false);
  assert.equal(get('atelier').hidden,true);
  get('continue').click();
  assert.ok(result.hidden);
  frame(true);
  assert.ok(result.hidden);
  assert.deepEqual(errors,['Combat dismissal']);
  assert.ok(!env.document.body.classList.contains('combat') && !get('atelier').hidden);
  assert.ok(get('char-modal').open && get('characteristics').open);
  assert.equal(get('char-modal-pin').getAttribute('aria-pressed'),'true');
  assert.equal(get('characteristics').dataset.shaded,'true');
  await flush();
});
