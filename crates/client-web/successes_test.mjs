import test from 'node:test';
import assert from 'node:assert/strict';
import { setImmediate as flush } from 'node:timers/promises';
import { fixture, hero } from './test/fixture.mjs';

const rows=['skiff','group','crafts','belfry','act1'].map((id,i)=>({
  id,category:['exploration','combat','professions','dungeons','chronicles'][i],
  name:'Feat '+i,description:'Objective '+i,xp:20,sunmarks:10,points:10,claimed:false,
  unlocked_at:i<3?i:null,title:[null,'The Victor',null,'Chimebreaker',null][i]
}));
function ledger(n=0,active_title=null) {
  return {character_id:hero.char_id,active_title,points:10*n,titles:n>1?['The Victor']:[],
    achievements:rows.map((r,i)=>({...r,claimed:i<n}))};
}
function receipt(i,first=true) {
  return {character_id:hero.char_id,achievement_id:rows[i].id,claimed:true,newly_claimed:first,
    character:{...hero,xp:hero.xp+20*(i+1),kamas:hero.kamas+10*(i+1)}};
}
async function open(n=0) {
  const f=await fixture(), {get,hud,replies}=f;
  get('char-modal').close();
  get('achievements-modal').showModal();
  // Provide family art if the ledger asks for the optional visual catalog.
  replies.push(ledger(n),{monsters:[],families:[]});
  await hud.achievements();
  await flush();
  return {...f,posts:()=>f.calls.filter(c=>c.method==='POST')};
}

test('only explicit grants display Cycles item art, with a named fallback for an absent cell',async()=>{
  const {get,hud,app,replies}=await open();
  assert.equal(get('success-results').querySelector('.reward-item'),undefined);
  app.installItems({items:{token:{atlas_cell:[1,2]}},atlas:'items.png',grid:[8,8]});
  app.itemsById.set('token',{name:'Token'});
  const data=ledger();
  data.achievements[0].reward_items=['token','badge'];
  replies.push(data);
  await hud.achievements();
  const tiles=get('success-results').querySelectorAll('.reward-item');
  assert.equal(tiles.length,2);
  assert.equal(tiles[0].getAttribute('aria-label'),'Token');
  assert.match(tiles[0].firstElementChild.style.backgroundImage,/items\.png/);
  assert.equal(tiles[1].textContent,'badge');
  data.achievements[0].reward_items=['token',null];
  assert.throws(()=>app.readLedger(data,hero.char_id));
});

test('success filters reuse categories and unchanged cards until the ledger changes',async t=>{
  const {get,env}=await open();
  const tabs=get('success-tabs'), branch=tabs.children[2], filter=branch.querySelector('.category-choice');
  const results=get('success-results'), claimable=get('success-states').children[1];
  const create=env.document.createElement;
  let created=0;
  env.document.createElement=function(...args) { created++;return create.apply(this,args); };
  filter.click();
  const card=results.firstElementChild;
  created=0;
  for(let i=0;i<60;i++) tabs.children[2].querySelector('.category-choice').click();
  t.diagnostic(created+' nodes created by 60 repeated filters');
  assert.equal(created,0);
  assert.equal(tabs.children[2],branch);
  assert.equal(results.firstElementChild,card);
  assert.equal(get('success-states').children[1],claimable);
  assert.equal(claimable.textContent,'Claimable 1');
  claimable.click();
  assert.equal(claimable.getAttribute('aria-pressed'),'true');
  tabs.children[0].querySelector('.category-choice').click();
  assert.equal(claimable.textContent,'Claimable 3');
  assert.equal(claimable.getAttribute('aria-pressed'),'false');
});

test('global Claim All snapshots unsorted categories, runs strictly in order and pays once',async()=>{
  const {get,app,posts,game,state,replies,calls}=await open();
  const sounds=[],wallets=[];
  app.bus.on('AudioCue',n=>sounds.push(n));
  game.wallet=coins=>wallets.push(coins);
  const tabs=get('success-tabs');
  assert.equal(tabs.querySelectorAll('.claim-dot').length,4);
  const combat=tabs.children[2];
  combat.querySelector('.disclosure').click();
  assert.equal(combat.querySelector('.success-subtree').hidden,false);
  combat.querySelector('.category-choice').click();
  assert.equal(get('success-results').children.length,1);
  const all=get('claim-all'), first=Promise.withResolvers(), second=Promise.withResolvers();
  replies.push(first.promise,second.promise,receipt(2),ledger(3));
  assert.match(all.textContent,/3/);
  const pending=all.click();
  all.click();
  await flush();
  assert.deepEqual(posts().map(c=>c.body.achievement_id),['skiff']);
  first.resolve(receipt(0));
  await flush();
  assert.deepEqual(posts().map(c=>c.body.achievement_id),['skiff','group']);
  second.resolve(receipt(1,false));
  await pending;
  assert.deepEqual(posts().map(c=>c.body.achievement_id),['skiff','group','crafts']);
  assert.deepEqual(wallets,[35n,45n,55n]);
  assert.deepEqual(sounds,['quest_complete']);
  assert.equal(calls.at(-1).url,'/api/achievements?character_id=7');
  assert.equal(get('score-current').textContent,'30');
  assert.equal(get('score-percent').textContent,'60%');
  assert.equal(get('success-arc').getAttribute('stroke-dasharray'),'60 100');
  assert.equal(get('title-choice').value,'');
  assert.equal(state.character.active_title ?? null,null);
  assert.match(get('success-toast').textContent,/3 confirmed.*40 XP.*20 Sunmarks/);
  assert.equal(all.disabled,true);
});

test('locked title previews the granting card, equip and clear use authenticated explicit choices',async()=>{
  const {get,posts,replies,state}=await open(2);
  const select=get('title-choice');
  select.value='show:belfry';
  select.onchange();
  assert.equal(posts().length,0);
  assert.equal(get('success-results').firstElementChild.dataset.achievement,'belfry');
  for(const name of ['The Victor',null]) {
    replies.push({character_id:7,active_title:name});
    select.value=name ?? '';
    await select.onchange();
    assert.deepEqual(posts().at(-1),{method:'POST',url:'/api/character/title',auth:'Bearer test',
      body:{character_id:7,title:name}});
    assert.equal(state.characters[0].active_title,name);
    for(const id of ['hero-title','sheet-title']) {
      assert.equal(get(id).hidden,!name);
      assert.equal(get(id).textContent,name ?? '');
    }
  }
});

test('lost title reply reconciles through the ledger and a mismatched character never equips',async()=>{
  const {get,state,replies}=await open(2);
  const select=get('title-choice');
  replies.push({character_id:9,active_title:'The Victor'},ledger(2));
  select.value='The Victor';
  await select.onchange();
  assert.equal(select.value,'');
  assert.equal(state.character.active_title ?? null,null);
  replies.push(Error('lost after write'),ledger(2,'The Victor'));
  select.value='The Victor';
  await select.onchange();
  assert.equal(state.character.active_title,'The Victor');
  assert.equal(get('hero-title').textContent,'The Victor');
});

test('closing mid-batch cancels all unsent transactions and reopening waits for the receipt',async()=>{
  const {get,hud,replies,posts}=await open();
  const wait=Promise.withResolvers();
  replies.push(wait.promise,ledger(1));
  const pending=get('claim-all').click();
  await flush();
  const dialog=get('achievements-modal');
  dialog.close();
  dialog.onclose();
  dialog.showModal();
  const reopening=hud.achievements();
  wait.resolve(receipt(0));
  await Promise.all([pending,reopening]);
  assert.equal(posts().length,1);
  assert.equal(get('score-current').textContent,'10');
  assert.equal(get('success-toast').hidden,true);
  assert.equal(get('claim-all').textContent,'Claim All (2)');
});

test('lost paid reply stops the sequence, reconciles wallet and resumes only outstanding rows',async()=>{
  const {get,posts,replies,state}=await open();
  replies.push(Error('lost'),ledger(1),{characters:[receipt(0).character]});
  await get('claim-all').click();
  assert.equal(posts().length,1);
  assert.equal(state.character.kamas,35);
  assert.match(get('success-toast').textContent,/1 confirmed.*2 unresolved/);
  replies.push(receipt(1),receipt(2),ledger(3));
  await get('claim-all').click();
  assert.deepEqual(posts().map(c=>c.body.achievement_id),['skiff','group','crafts']);
});

test('malformed receipt or disconnect halts the queue and a failed re-read blocks resubmission',async()=>{
  const {get,posts,replies,state,game}=await open();
  replies.push({...receipt(0),achievement_id:'group'},Error('cannot confirm'));
  await get('claim-all').click();
  assert.equal(posts().length,1);
  assert.equal(get('claim-all').disabled,true);
  assert.equal(state.character.kamas,hero.kamas);
  replies.push(ledger());
  await get('success-results').querySelector('button').click();
  const hold=Promise.withResolvers();
  replies.push(hold.promise,ledger(1));
  const pending=get('claim-all').click();
  await flush();
  game.online=()=>false;
  hold.resolve(receipt(0));
  await pending;
  assert.equal(posts().length,2);
  assert.match(get('success-toast').textContent,/2 unresolved/);
});

test('public objectives distinguish unknown species from confirmed progress, including zero totals',async()=>{
  const {get,hud,app,replies}=await open();
  const family=[{name:'Thorn-Wisp'},{name:'Thorn Stalker'}];
  assert.ok(app.checklist(rows[4],hero,family).every(g=>g.unknown && !g.earned));
  assert.ok(app.checklist({...rows[4],unlocked_at:0},hero,family).every(g=>g.earned));
  assert.equal(app.checklist({id:'errands'}, {...hero,milestones:{'quest_done:Q0.S1':1}},[]).filter(g=>g.earned).length,1);
  replies.push({...ledger(),achievements:[]});
  await hud.achievements();
  assert.equal(get('score-percent').textContent,'0%');
  assert.equal(get('score-cap').textContent,'Unavailable');
  assert.equal(get('claim-all').disabled,true);
  for(const bad of [{points:5},{character_id:8},{active_title:'Unclaimed'},{achievements:[rows[0],rows[0]]}]) {
    assert.throws(()=>app.readLedger({...ledger(),...bad},7));
  }
});
