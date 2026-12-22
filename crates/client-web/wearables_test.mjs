import test from 'node:test';
import assert from 'node:assert/strict';
import { setImmediate as flush } from 'node:timers/promises';
import { fixture, hero, catalog, herb, read } from './test/fixture.mjs';
import { paperdollFixture } from './test/doll.mjs';
import { grades, items } from './test/gear.mjs';

const signatures=['helm_thistledown','helm_amber_bough','cloak_wake_silk',
  'weapon_eddy_crook','weapon_canopy_maul','offhand_bark_sun'];
const modern=[0,0,1,2,2,3], model=[0,0,3,1,1,2];
const key={...herb,id:'key_bell_belfry',name:'Belfry Key',kind:'key'};
const tonic={...herb,id:'tonic_sundew',name:'Sun-Dew Tonic',kind:'tonic'};
const all=[...items,herb,key,tonic];
const panoplies=Array.from({length:8},(_,i)=>({id:i,name:'Set '+(i+1),required_count:5,
  pieces:items.slice(i*5,i*5+(i===2?6:5)).map(p=>p.id),thresholds:[{ap:1},{lock:5},{dodge:5},{mp:1}]}));
const snapshot={...catalog,items:all,panoplies,catalog_rev:'act1.29.1'};
const worn=Array(12).fill(null),equipment=[0,0,0,0];
const current={...hero,version:4,level:45,worn,slots:worn,equipment_items:worn,equipment,equipment_bytes:equipment,
  stats:{...hero.stats,resist:[0,0,0,0]},inventory:Object.fromEntries(all.map(i=>[i.id,i.kind==='gear'?1:2]))};
const start=(build=current)=>fixture(build,0,snapshot);
const tile=(get,id)=>get('gear-grid').children.find(el=>el.dataset.item===id);
const receipt=(base,stats={})=>({character:{...base,stats:{...base.stats,...stats}},auto_removed:null});

test('the bootstrap publishes the exact extension pack at the renderer index with released bitmaps',async()=>{
  const {app,uploads,game}=await start();
  const pack=await app.wardrobe();
  assert.equal(pack.nodes.length,6);
  assert.deepEqual(app.signaturePieces().map(piece=>piece.id),signatures);
  const closed=[];
  pack.bitmaps.forEach((bitmap,i)=>bitmap.close=()=>closed.push(i));
  app.upload(game,17,pack);
  assert.deepEqual(uploads,[[17,pack.bytes.byteLength]]);
  assert.ok(closed.length && closed.length===pack.bitmaps.length);
  const meta=JSON.parse(read('../../assets/runtime/equipment_act1_ext_meta.json'));
  assert.throws(()=>app.installWearables(meta,[...pack.nodes].reverse()));
  const wrong=structuredClone(meta);
  wrong.items.offhand_bark_sun.rig_socket='Socket_HandR';
  assert.throws(()=>app.installWearables(wrong,pack.nodes));
  assert.throws(()=>app.installWearables(meta,pack.nodes.map(n=>({...n,mesh:0}))));
  meta.items.helm_amber_bough.suppress_hair=false;
  assert.throws(()=>app.installWearables(meta,pack.nodes));
  assert.deepEqual(app.signaturePieces().map(piece=>piece.id),signatures);
  assert.match(read('static/js/main.js'),/upload\(game,17,extraGear\)/);
});
test('six distinct local codes round-trip from server slots and never leak into four-byte movement gear',async()=>{
  const {app,hud,state,game}=await start();
  const views=[];
  game.wearables=v=>views.push([...v]);
  for(const [i,id] of signatures.entries()) {
    const item=app.itemsById.get(id);
    assert.equal(item.slot_id,modern[i]);
    const raw=equipment.with(model[i],item.piece_index);
    const slots=worn.with(modern[i],id);
    const build={...current,worn:slots,equipment_items:slots,equipment:raw,equipment_bytes:raw};
    state.character=build;
    hud.render();
    const expected=equipment.with(model[i],i+4);
    assert.deepEqual(views.at(-1),expected,id);
    assert.deepEqual([...app.visualGear(build)],expected);
    assert.deepEqual(app.gearOf(build),raw);
    assert.ok(app.gearOf(build).every(n=>n<4));
  }
  assert.deepEqual([...app.tryPiece([0,2,9,0],1,8)],[0,8,0,0]);
  assert.deepEqual([...app.tryPiece([0,8,0,0],2,9)],[0,0,9,0]);
});
test('all six hover projections reuse the world rig without changing movement or the roster',async()=>{
  const {hud,game,get,replies,state}=await start();
  const doll=paperdollFixture(game,hud,get);
  hud.equipment.resume();
  for(const [i,id] of signatures.entries()) {
    const button=tile(get,id);
    replies.push(receipt(current,{max_hp:211}));
    button.onpointerenter();
    await flush();
    assert.deepEqual(doll.frame(),equipment.with(model[i],4+i));
    if(i===2) assert.equal(doll.samples.at(-1).yaw,Math.PI);
    assert.equal(state.character.worn[modern[i]],null);
    assert.match(get('gear-delta').textContent,/\+39/);
    button.onpointerleave();
    assert.deepEqual(doll.leave(),equipment);
  }
  get('char-modal-close').click();
  assert.equal(doll.live.size,0);
});
test('turntable drops stale transfers, supports drag and arrows and frees every target after a draw fault',async()=>{
  const {get,game,hud,replies}=await start();
  const doll=paperdollFixture(game,hud,get), canvas=get('item-view');
  hud.equipment.resume();
  doll.frame();
  doll.setReady(false);
  replies.push(receipt(current));
  tile(get,signatures[0]).onpointerenter();
  doll.frame();
  assert.equal(doll.samples.length,1);
  doll.setReady(true);
  assert.deepEqual(doll.frame(),[4,0,0,0]);
  assert.equal(doll.calls.filter(([name])=>name==='display').length,0);
  canvas.onpointerdown({button:0,pointerId:3,clientX:21,preventDefault(){}});
  canvas.onpointermove({pointerId:3,clientX:65});
  doll.frame();
  const first=doll.samples.at(-1).yaw;
  assert.ok(first>0);
  canvas.onkeydown({key:'ArrowRight',preventDefault(){},stopPropagation(){}});
  doll.frame();
  assert.ok(doll.samples.at(-1).yaw>first);
  assert.ok(doll.calls.some(c=>c[0]==='display'));
  game.draw_portrait=()=>{throw Error('GPU lost')};
  assert.throws(doll.frame,/GPU lost/);
  assert.equal(doll.live.size,0);
  assert.equal(doll.bound(),null);
  assert.equal(canvas.hidden,true);
  assert.deepEqual(doll.calls.filter(c=>c[0]==='viewport').at(-1),['viewport',0,0,1440,900]);
  await flush();
});
test('one preview receipt powers card and strip, late replies after hover or close are ignored',async()=>{
  const {get,state,replies,calls}=await start();
  const [cap,bough,silk]=signatures.map(id=>tile(get,id));
  let release;
  replies.push(new Promise(resolve=>{release=resolve}),receipt(current,{max_hp:179,lock:31}));
  cap.onpointerenter();
  bough.onpointerenter();
  await flush();
  const card=get('compare-body'),strip=get('gear-delta');
  assert.match(card.querySelector('.gain').textContent,/\+7/);
  assert.match(card.querySelector('.loss').textContent,/-3/);
  assert.match(strip.textContent,/\+7.*-3/);
  release(receipt(current,{max_hp:300}));
  await flush();
  assert.doesNotMatch(card.textContent+strip.textContent,/\+128/);
  assert.equal(state.character.stats.max_hp,172);
  bough.click();
  cap.onfocus();
  await flush();
  assert.match(strip.textContent,/\+128/);
  assert.equal(calls.filter(call=>call.url.endsWith('equip/preview')).length,2);
  replies.push(new Promise(resolve=>{release=resolve}));
  silk.click();
  get('char-modal-close').click();
  release(receipt(current,{lock:42}));
  await flush();
  assert.equal(get('comparison').hidden,true);
  assert.equal(strip.hidden,true);
  assert.equal(strip.textContent,'');
  assert.equal(get('sheet-order').hidden,false);
});
test('bad version or unavailable preview cannot turn into a stat delta or a write',async()=>{
  const {get,replies,calls}=await start();
  replies.push(receipt({...current,version:3},{max_hp:400}));
  tile(get,signatures[0]).click();
  await flush();
  assert.match(get('compare-body').textContent,/Preview unavailable/);
  assert.equal(get('gear-delta').hidden,true);
  assert.equal(calls.filter(call=>call.url.endsWith('/equip')).length,0);
});
test('bag combines five categories, seven toggleable grades, socket and query without hiding the footer',async()=>{
  const {get}=await start();
  const tabs=get('bag-tabs').children, dots=get('rarity-filter').children;
  const visible=()=>get('bag-grid').querySelectorAll('button:not([hidden])');
  assert.equal(visible().length,47);
  for(const [index,n] of [47,44,1,1,1].entries()) {
    tabs[index].click();
    assert.equal(visible().length,n);
  }
  tabs[1].click();
  for(const [i,dot] of dots.entries()) {
    dot.click();
    assert.ok(visible().length);
    assert.ok(visible().every(item=>item.dataset.rarity===grades[i]));
    dot.click();
    assert.equal(visible().length,44);
  }
  assert.equal(dots.length,7);
  const search=get('bag-search');
  search.value='CaNoPy';
  search.oninput();
  assert.equal(visible()[0].dataset.item,'weapon_canopy_maul');
  get('gear-slots').firstElementChild.firstElementChild.click();
  assert.ok(visible().every(tile=>Number(tile.dataset.slot)===0));
  search.value='impossible';
  search.oninput();
  assert.equal(get('bag-empty').hidden,false);
  get('clear-filters').click();
  assert.equal(visible().length,47);
  assert.match(get('inv-wallet').textContent,/Sunmarks/);
  assert.match(get('pods').textContent,/50 Pods/);
});
test('all eight sets expose member icons, prospective states and click-through comparison',async()=>{
  const {get,replies}=await start();
  replies.push(receipt(current));
  tile(get,items[0].id).click();
  await flush();
  const panel=get('set-picker'), browse=get('compare-sets');
  assert.equal(panel.querySelector('.setCheck').firstElementChild.dataset.check,'+');
  for(let i=0;i<8;i++) {
    browse.click();
    assert.equal(panel.firstElementChild.children.length,8);
    panel.firstElementChild.children[i].click();
    const checklist=panel.querySelector('.setCheck');
    assert.equal(checklist.children.length,panoplies[i].pieces.length);
    assert.ok(checklist.children.every(button=>button.querySelector('.cycles')));
    if(i===2) assert.match(panel.querySelector('.setName').textContent,/\/5/);
  }
  const member=panel.querySelector('.setCheck').firstElementChild;
  replies.push(receipt(current));
  member.click();
  await flush();
  const piece=items.find(item=>item.id===member.dataset.item);
  assert.ok(get('compare-body').textContent.includes(piece.name));
});

test('shading the bag puts the comparison away and expanding restores its pinned item',async()=>{
  const {get,replies}=await start();
  replies.push(receipt(current,{max_hp:190}));
  tile(get,signatures[0]).click();
  await flush();
  const card=get('comparison'), toggle=get('char-modal-shade');
  assert.equal(card.hidden,false);
  toggle.click();
  assert.equal(card.hidden,true);
  assert.equal(get('item-view').hidden,true);
  toggle.click();
  await flush();
  assert.equal(card.hidden,false);
  assert.match(get('compare-body').textContent,/Thistledown Cap/);
  assert.match(get('gear-delta').textContent,/\+18/);
});
