import test from 'node:test';
import assert from 'node:assert/strict';
import { setImmediate as flush } from 'node:timers/promises';
import { fixture, hero, helm, herb, catalog } from './fixture.mjs';

const shard={...herb,id:'mat_amber_shard',name:'Amber Shard'};
const cape={...helm,id:'cloak_warden_cape',slot:'cloak',name:'Warden Cape'};
const blade={...helm,id:'weapon_crescent_blades',slot:'weapon',name:'Crescent Blades'};
const key={...herb,id:'key_bell_belfry',name:'Bell Belfry Key',kind:'key',drop_region:null};
const set={id:'dawnbreak_initiate',name:'Dawnbreak Initiate',pieces:[helm.id,cape.id,blade.id],
  two_piece:{max_hp:15,dodge:4},three_piece:{mp:1,mastery:5}};
const stations=['herbal_table','loom','lumber_bench','runes','anvil','frame','fish_table']
  .map((key,station_id)=>({key,station_id}));
const crafts=stations.map(({station_id})=>({
  station_id,profession_id:2,xp:40,recipe_id:station_id===4?helm.id:'recipe_'+station_id,
  ingredients:[[shard.id,2],[herb.id,1]],output:station_id===4?helm.id:cape.id
}));
const data={...catalog,items:[...catalog.items,shard,cape,blade,key],
  professions:['Harvester','Alchemist','Artificer','Runesmith'],workshops:stations,equipment_sets:[set],
  workshop_recipes:[...crafts,{...crafts[4],recipe_id:key.id,output:key.id,profession_id:3,ingredients:[[shard.id,3],[herb.id,3]]}]};
const jobs={character_id:7,professions:data.professions.map((_,profession_id)=>({
  profession_id,level:profession_id===0?20:1,xp:profession_id===2?80:0
}))};
const artisan={...hero,inventory:{...hero.inventory,[shard.id]:2,[cape.id]:3,[blade.id]:1},
  equipment_items:[helm.id,null,null,cape.id],equipment:[1,0,0,1]};

async function visit(character=artisan) {
  const f=await fixture(character,2,data);
  f.get('char-modal').close();
  const open=async station=>{
    f.replies.push(jobs,{characters:[character]});
    let receipt=station;
    f.game.workshop_receipt=()=>{const id=receipt; receipt=undefined; return id};
    f.hud.story.frame();
    await flush();
    f.hud.story.frame();
    return f.get('station-recipes').children;
  };
  return {...f,open};
}

test('all seven workshop receipts filter by station and show matching professions only', async () => {
  const {open,get,calls}=await visit();
  for(const {station_id} of stations) {
    const cards=await open(station_id);
    assert.equal(get('workshop-modal').open,true);
    assert.equal(cards.length,station_id===4?2:1);
    assert.equal(get('station-jobs').children.length,cards.length);
    assert.match(get('station-jobs').textContent,/ArtificerLv. 180 \/ 100 XP/);
    assert.match(cards[0].textContent,station_id===4?/Sun-Crested Helm/:/Warden Cape/);
    assert.match(cards[0].textContent,/\+15 HP.*Dawnbreak Initiate.*2\/3.*Amber Shard2 \/ 2.*Ley Herb3 \/ 1/);
    assert.equal(cards[0].querySelector('button').disabled,false);
    if(station_id===4) {
      assert.match(get('station-jobs').textContent,/Runesmith/);
      assert.match(cards[1].textContent,/Bell Belfry Key/);
      assert.equal(cards[1].querySelector('button').disabled,true);
    }
    get('workshop-modal').close();
  }
  assert.equal(calls.filter(c=>c.url==='/api/professions?character_id=7' && c.auth==='Bearer test').length,7);
});

test('craft serializes a single authenticated spend, swaps inventory and rolls over profession XP', async () => {
  const {app,open,get,calls,replies,state}=await visit();
  const [recipe]=await open(4), action=recipe.querySelector('button');
  const sounds=[];
  app.bus.on('AudioCue',cue=>sounds.push(cue));
  const pending=Promise.withResolvers();
  replies.push(pending.promise);
  const spend=action.click();
  action.click();
  await flush();
  assert.deepEqual(calls.filter(c=>c.method==='POST'),[{
    url:'/api/craft',method:'POST',auth:'Bearer test',
    body:{character_id:7,recipe_id:helm.id,station_id:4}
  }]);
  assert.equal(state.character.inventory[shard.id],2);
  const inventory={...artisan.inventory,[helm.id]:2,[herb.id]:2,[shard.id]:0};
  pending.resolve({character:{...artisan,inventory},inventory,profession:{profession_id:2,level:2,xp:20}});
  await spend;
  assert.deepEqual(state.character.inventory,inventory);
  assert.match(get('craft-toast').textContent,/Crafted Sun-Crested Helm.*Artificer \+40 XP/);
  assert.match(get('station-jobs').textContent,/ArtificerLv. 220 \/ 200 XP/);
  assert.equal(get('station-recipes').querySelector('button').disabled,true);
  assert.deepEqual(sounds,['ui_bell_confirm']);
});

test('reopening a station during a craft waits for the receipt before reading profession XP', async () => {
  const {get,open,hud,replies,calls,game}=await visit();
  const [recipe]=await open(4), action=recipe.querySelector('button');
  game.online=()=>false;
  await action.click();
  assert.match(get('craft-toast').textContent,/Disconnected/);
  assert.equal(calls.some(c=>c.method==='POST'),false);
  game.online=()=>true;
  const pending=Promise.withResolvers(), profession={profession_id:2,level:2,xp:20};
  const inventory={...artisan.inventory,[helm.id]:2,[shard.id]:0};
  const character={...artisan,inventory};
  replies.push(pending.promise,{...jobs,professions:jobs.professions.with(2,profession)},{characters:[character]});
  const spend=action.click();
  await flush();
  get('workshop-modal').close();
  const reopened=hud.workshop.open(4);
  await flush();
  assert.equal(calls.at(-1).url,'/api/craft');
  pending.resolve({character,inventory,profession});
  await Promise.all([spend,reopened]);
  assert.match(get('station-jobs').textContent,/ArtificerLv. 220 \/ 200 XP/);
  assert.equal(get('station-recipes').querySelector('button').disabled,true);
});

test('quest samples remain reserved and a rejected spend refreshes without retrying', async () => {
  const {open,get}=await visit({...artisan,milestones:{dawnbreak_sample_mask:4}});
  const [card]=await open(4);
  assert.match(card.textContent,/1 reserved for quest/);
  assert.equal(card.querySelector('button').disabled,true);
  get('workshop-modal').close();
  const f=await visit();
  const [valid]=await f.open(4);
  f.replies.push(Object.assign(new Error('insufficient_materials'),{status:409}),jobs,{characters:[hero]});
  await valid.querySelector('button').click();
  assert.equal(f.calls.filter(c=>c.method==='POST').length,1);
  assert.equal(f.get('station-recipes').querySelector('button').disabled,true);
  assert.match(f.get('craft-toast').textContent,/Missing materials/);
  assert.equal(f.state.character.inventory[helm.id],1);
});

test('sheet gauges honor the cap, equipped IDs unlock cumulative tiers, and keys cannot equip', async () => {
  const {hud,get,replies,state}=await fixture({...artisan,inventory:{...artisan.inventory,[key.id]:1}},2,data);
  replies.push(jobs);
  await hud.workshop.sheet();
  const strip=get('sheet-jobs');
  assert.equal(strip.children.length,4);
  assert.match(strip.textContent,/HarvesterLv. 20MAX.*Alchemist.*Artificer.*Runesmith/);
  assert.equal(strip.querySelector('progress').value,2000);
  assert.equal(strip.children[2].querySelector('progress').value,80);
  const tile=()=>get('gear-grid').children.find(el=>el.dataset.item===blade.id);
  tile().click();
  const body=get('compare-body');
  assert.match(tile().title,/Dawnbreak Initiate.*2\/3/);
  assert.match(body.textContent,/2\/3.*✓ 2pc.*\+15 HP.*◇ 3pc.*\+5% Mastery/);
  assert.match(body.querySelector('.changes').textContent,/\+5% Solar.*\+1 MP/);
  assert.deepEqual(body.querySelector('.set-bonus').children.slice(1).map(el=>el.dataset.active),['true','false']);
  state.character.equipment_items[1]=blade.id;
  hud.render();
  assert.match(body.textContent,/3\/3.*✓ 3pc/);
  get('bag-tabs').children[4].click();
  get('satchel').children.find(el=>el.dataset.item===key.id).click();
  assert.ok(get('apply-item').hidden);
});

test('wearable recipe previews the cloak on the hero before a spend and restores on focus loss',async()=>{
  const {open,get,game,calls}=await visit();
  const preview=[];
  game.preview_equipment=(gear,back)=>preview.push([[...gear],back]);
  game.cancel=()=>preview.push('cancel');
  const [card]=await open(1);
  card.onpointerenter();
  assert.deepEqual(preview.at(-1),[[1,0,0,1],true]);
  assert.ok(card.querySelector('.cycles'));
  assert.equal(get('craft-view').hidden,false);
  card.onpointerleave();
  assert.equal(preview.at(-1),'cancel');
  card.onfocusin();
  card.onfocusout();
  assert.equal(get('craft-view').hidden,true);
  assert.equal(calls.some(c=>c.method==='POST'),false);
});
