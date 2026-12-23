// Run after cargo build -p server-zone. The child has a throwaway ledger
// and an ephemeral verification key. No user DB, OAuth secret or browser.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { server, appId, signed } from './live_zone.mjs';
import { fixture } from './fixture.mjs';
import { names } from '../static/js/templates/social.js?v=32';

const timers={setTimeout,clearTimeout};
const address='0x'+'Fe'.repeat(20);
const ids=Object.keys(names);
const profile=[...ids.map(provider=>({type:provider+'_oauth',subject:'test-'+provider})),
  {type:'email',address:'mira@example.org'},
  {type:'wallet',chain_type:'ethereum',wallet_client_type:'privy',address}];

function shape(object,fields) {
  for(const name of fields.split(' ')) assert.ok(Object.hasOwn(object,name),'Missing '+name+' in '+Object.keys(object));
}
function roster(response) {
  shape(response,'account_id username email session_token characters active_char_id preferred_realm active_char_by_realm is_guest identities wallet_address max_characters_per_realm');
  const char=response.characters[0];
  shape(char,'char_id active_title realm_id appearance_bytes equipment_bytes equipment_items worn version level stats gear_bonus allocated_stats stat_bonuses inventory kamas xp milestones offhand_locked legacy_access');
  shape(char.stats,'max_hp ap mp lp initiative lock dodge solar_pct tide_pct gale_pct root_pct damage_pct resist');
  shape(char.allocated_stats,'vitality power unspent_points lock dodge solar tide gale root');
  assert.equal(char.worn.length,12);
  assert.equal(char.stats.resist.length,4);
  return char;
}
test('real zone, catalog, 12 sockets, stat contract, equipment preview and quest fields',async t=>{
  const fetch=await server(t);
  const get=async path=>(await fetch('/api/'+path)).json();
  const catalog=await get('catalog');
  shape(catalog,'items catalog_rev panoplies');
  assert.equal(catalog.panoplies.length,8);
  shape(catalog.panoplies[0],'id pieces thresholds');
  for(const id of ['helm_thistledown','helm_amber_bough','cloak_wake_silk','weapon_eddy_crook','weapon_canopy_maul','offhand_bark_sun']) {
    const item=catalog.items.find(item=>item.id===id);
    assert.ok(item,id);
    shape(item,'id name item_level kind rarity slot slot_id slot_mask stats piece_index');
  }
  const {quests}=await get('quests');
  assert.equal(quests.length,22);
  for(const q of quests) {
    shape(q,'id npc_name npc_id npc_voice_id cast_node xp_reward sunmarks_reward title summary space chapter optional prereq dialogue evidence milestone_id target_coords reward_items reward_item_count');
    assert.ok(q.npc_voice_id);
    for(const beat of q.dialogue) shape(beat,'speaker line');
    shape(q.target_coords,'space x z district');
    assert.ok(Number.isFinite(q.target_coords.x) && Number.isFinite(q.target_coords.z));
    assert.ok(q.reward_items.every(id=>catalog.items.some(i=>i.id===id)));
    assert.equal(q.reward_item_count,Number(q.reward_items.length>0));
  }
  const guest=await (await fetch('/api/auth/guest',{method:'POST'})).json();
  const char=roster(guest);
  const post=async(path,body)=>fetch('/api/character/'+path,{method:'POST',
    headers:{Authorization:'Bearer '+guest.session_token,'Content-Type':'application/json'},body:JSON.stringify(body)});
  const slot=char.worn.findIndex(Boolean);
  shape(char.gear_bonus,'ap dodge elements lock mastery max_hp mp resist');
  shape(char.stat_bonuses,'damage_pct dodge lock max_hp');
  assert.equal(char.worn[slot],'helm_thistledown');
  const ui=await fixture(char,2,catalog,undefined,timers);
  Object.assign(globalThis,timers,{fetch});
  ui.app.acceptSession(guest);
  ui.hud.render();
  assert.equal(ui.app.visualGear(ui.state.character)[0],4);
  assert.equal(ui.get('gear-slots').children.length,12);
  assert.ok(ui.get('gear-grid').children.some(tile=>tile.dataset.item===char.worn[slot]));
  {
    const preview=await post('equip/preview',{character_id:char.char_id,slot,item_id:null,
      expected_version:String(char.version),catalog_rev:catalog.catalog_rev});
    assert.equal(preview.status,200);
    const result=await preview.json();
    shape(result,'character auto_removed');
    assert.equal(result.character.version,char.version);
    assert.equal(result.character.worn[slot],null);
    const item=ui.app.itemsById.get(char.worn[slot]);
    const actions=ui.app.sheetActions(ui.game,ui.hud);
    const displayed=[];
    ui.game.wearables=value=>displayed.push([...value]);
    for(const remove of [true,false]) {
      await actions.equip(item,remove,slot);
      const current=ui.state.character;
      assert.equal(current.worn[slot],remove?null:item.id,ui.get('equip-note').textContent);
      assert.equal(displayed.at(-1)[0],remove?0:4);
      const session=await ui.app.request('auth/session');
      assert.deepEqual(session.characters[0].worn,current.worn);
    }
  }
  const edited=await ui.hud.save('Atelier',char.appearance_bytes,new Uint8Array(4));
  assert.equal(edited.name,'Atelier');
  assert.deepEqual(edited.worn,char.worn);
  assert.deepEqual(ui.saves.at(-1)[2],char.equipment_bytes);
  assert.equal(ui.app.visualGear(edited)[0],4);
  const stats=await post('stats',{char_id:char.char_id,stat:'vitality',points:1});
  if(char.allocated_stats.unspent_points) {
    assert.equal(stats.status,200);
    assert.equal((await stats.json()).character.allocated_stats.unspent_points,char.allocated_stats.unspent_points-1);
  } else assert.equal(await stats.text(),'insufficient_stat_points');
});
test('real signed launcher exchange, six badges, guest upgrade, private wallet and password epoch',async t=>{
  const fetch=await server(t);
  const {app,state,get,env}=await fixture(undefined,0,undefined,undefined,timers);
  Object.assign(globalThis,timers,{fetch});
  env.location.hostname='127.0.0.1';
  const guest=await app.api('auth/guest','POST',{});
  app.acceptSession(guest);
  const sdk={app:{getConfig:()=>({email_auth:true})},getAccessToken:async()=>signed('guest'),
    getIdentityToken:async()=>signed('guest',profile),auth:{email:{sendCode:async()=>{},loginWithCode:async()=>{}}}};
  const flow=app.socialAuth(action=>action(),app.acceptSession,()=>{},async()=>sdk);
  const config=await flow.discover();
  shape(config,'privy privy_app_id privy_enabled providers wallet dev_mode identities wallet_address');
  assert.deepEqual(config.providers,ids);
  assert.ok(ids.every(id=>config[id]) && config.privy && config.wallet && config.privy_enabled);
  assert.equal(config.privy_app_id,appId);
  assert.equal(config.dev_mode,false);
  assert.ok(get('dev-proof').hidden);
  get('link-menu').click();
  await get('link-privy').click();
  const send=()=>get('privy-form').onsubmit({preventDefault(){}});
  get('privy-email').value='mira@example.org';
  await send();
  get('privy-code').value='123456';
  await send();
  assert.equal(state.account.is_guest,false,get('privy-status').textContent);
  assert.equal(state.account.account_id,guest.account_id);
  assert.equal(state.character.char_id,guest.active_char_id);
  assert.equal(get('menu-wallet').textContent,'0xfefe...fefe');
  const session=await app.request('auth/session');
  roster(session);
  assert.equal(session.wallet_address,address.toLowerCase());
  assert.equal(session.identities.length,7);
  for(const entry of session.identities) shape(entry,'provider provider_subject email wallet_address linked_at_ms');
  assert.deepEqual((await app.request('auth/providers')).identities,session.identities);
  for(const id of ids) assert.ok(get('account-badges').textContent.includes(names[id]),id);
  await assert.rejects(app.api('auth/session','GET',undefined,guest.session_token),{status:401});
  const login=await app.api('auth/privy','POST',{access_token:signed('guest'),
    identity_token:signed('guest',profile),provider:'discord'});
  assert.equal(login.account_id,guest.account_id);
  const registered=await app.api('auth/register','POST',{username:'StudioMira',password:'before1234',email:null});
  const changed=await app.api('auth/reset-password','POST',{current_password:'before1234',new_password:'after12345'},registered.session_token);
  assert.equal(changed.account_id,registered.account_id);
  await assert.rejects(app.api('auth/session','GET',undefined,registered.session_token),{status:401});
  assert.equal((await app.api('auth/session','GET',undefined,changed.session_token)).account_id,registered.account_id);
});

test('Codex destinations resolve against real steps, stands and side-quest evidence',async t=>{
  const fetch=await server(t);
  const quests=await (await fetch('/api/quests')).json();
  const island=await (await fetch('/api/zone-meta/dawnbreak')).json();
  const catalog=await (await fetch('/api/catalog')).json();
  const {app,state,get,hud}=await fixture(undefined,2,catalog,undefined,{...timers,
    fetch:async endpoint=>Response.json(({'/api/quests':quests,'/api/zone-meta/dawnbreak':island,'/api/catalog':catalog})[endpoint]??{})});
  const all=await app.loadQuests();
  assert.equal(all.length,quests.quests.length);
  assert.ok(all.length>=22);
  assert.ok(quests.story_steps.length);
  for(const s of quests.story_steps) shape(s,'code key requires space_id x_mm z_mm radius_mm');
  const {herbs,...links}=quests.stands;
  assert.deepEqual(Object.keys(links).sort(),['bridge','cove','shrine_door']);
  assert.ok(herbs.length);
  for(const at of [quests.belfry,...herbs,...Object.values(links)]) shape(at,'x_mm z_mm');
  for(const n of [...island.npcs,...island.workshops,...island.fixtures,...island.monster_patrol_anchors]) {
    shape(n,'key stand');
    shape(n.stand,'x z');
  }
  const hero=state.character, missing=[];
  for(const q of all) {
    hero.milestones=q.prereq?{['quest_done:'+q.prereq]:1}:{};
    const game={space:()=>q.chapter?0:2,patrol_position:id=>[id,0],patrol_info:id=>'Patrol '+id};
    for(let i=0;i<=q.evidence.length;i++) {
      const [,site]=app.objective(q,hero);
      const next=app.nextSite(q,hero,site);
      const dest=await app.destination(game,q,next,hero);
      if(!dest?.name || !Number.isFinite(dest.x) || !Number.isFinite(dest.z)) missing.push([q.id,i,next]);
      if(q.evidence[i]) {
        const [key,min]=q.evidence[i];
        hero.milestones[key]=min;
      }
    }
  }
  assert.deepEqual(missing,[]);
  hero.milestones={};
  hud.render();
  assert.equal(get('quest-count').textContent,'1/3');
  assert.match(get('chapter').textContent,/Two Knocks/);
  hero.milestones['quest_done:Q0.1']=1;
  hud.render();
  assert.match(get('chapter').textContent,/Threads of the Morning/);
  assert.match(get('objectives').textContent,/Threads of the Morning/);
});

test('live sky reports all four regions and acknowledges every F3 preset in development',async t=>{
  const fetch=await server(t,'dev');
  const check=async change=>{
    const response=change?await fetch('/api/dev/environment',{method:'POST',
      headers:{'Content-Type':'application/json'},body:JSON.stringify(change)}):await fetch('/api/environment');
    assert.equal(response.status,200);
    const sky=await response.json();
    shape(sky,'tick day_phase_permille phase sun_elevation_deg sun_azimuth_deg lanterns_on weather_by_zone override_active');
    assert.ok(Number.isSafeInteger(sky.tick) && sky.tick>=0);
    assert.equal(typeof sky.lanterns_on,'boolean');
    assert.ok(Number.isInteger(sky.day_phase_permille) && sky.day_phase_permille<1000);
    assert.ok(Number.isFinite(sky.sun_elevation_deg));
    for(const key of ['dawnbreak','valdoria','solmere','aethelwood']) {
      const row=sky.weather_by_zone[key];
      shape(row,'kind intensity_permille');
      assert.ok(row.intensity_permille>=0 && row.intensity_permille<=1000);
    }
    return sky;
  };
  assert.equal((await check()).override_active,false);
  for(const [time,phase,day,lamps] of [['dawn','Dawn',90,true],['noon','Noon',470,false],
    ['sunset','Sunset',680,false],['night','LanternNight',930,true]]) {
    const sky=await check({time});
    assert.deepEqual([sky.phase,sky.day_phase_permille,sky.lanterns_on],[phase,day,lamps]);
  }
  for(const [weather,kind] of Object.entries({clear:'SunlitBreeze',petals:'PetalGusts',mist:'MorningMist',rain:'AlpineRain'})) {
    await check({weather});
    const sky=await check();
    assert.ok(Object.values(sky.weather_by_zone).every(row=>row.kind===kind && row.intensity_permille===1000));
  }
  assert.equal((await check({reset:true})).override_active,false);
});

test('live guest claims two paid achievements, equips a title and clears it after a roster re-read',async t=>{
  const fetch=await server(t);
  const guest=await (await fetch('/api/auth/guest',{method:'POST'})).json();
  const hero=roster(guest),character_id=hero.char_id;
  assert.equal(character_id,1);
  const log=[],headers={Authorization:'Bearer '+guest.session_token,'Content-Type':'application/json'};
  const title=name=>fetch('/api/character/title',{method:'POST',headers,body:JSON.stringify({character_id,title:name})});
  assert.equal((await title('Skyfarer')).status,409);
  fetch.seedAchievements();
  const f=await fixture(hero,2,{},undefined,{...timers,fetch:async(url,options)=>{
    const response=await fetch(url,options);
    if(url.startsWith('/api/achievements') || url==='/api/character/title') log.push([url,await response.clone().json()]);
    return response;
  }});
  f.state.token=guest.session_token;
  f.get('char-modal').close();
  f.get('achievements-modal').showModal();
  await f.hud.achievements();
  const ledger=log.at(-1)[1];
  shape(ledger,'character_id points titles active_title achievements');
  assert.equal(ledger.achievements.length,23);
  assert.equal(ledger.achievements.reduce((n,a)=>n+a.points,0),470);
  for(const a of ledger.achievements) shape(a,'id category name description xp sunmarks title points unlocked_at claimed');
  await f.get('claim-all').click();
  assert.equal(f.get('score-current').textContent,'25');
  const claims=log.filter(([path])=>path==='/api/achievements/claim').map(([,row])=>row);
  assert.deepEqual(claims.map(c=>c.achievement_id),['skiff','backstab']);
  for(const receipt of claims) {
    shape(receipt,'character_id achievement_id claimed newly_claimed character');
    assert.equal(receipt.character_id,character_id);
    assert.ok(receipt.claimed && receipt.newly_claimed);
    shape(receipt.character,'char_id xp level kamas seals appearance_bytes equipment_bytes milestones stats');
  }
  const coins=f.state.character.kamas;
  const duplicate=await (await fetch('/api/achievements/claim',{method:'POST',headers,
    body:JSON.stringify({character_id,achievement_id:'skiff'})})).json();
  assert.equal(duplicate.newly_claimed,false);
  assert.equal(duplicate.character.kamas,coins);
  for(const name of ['Skyfarer',null]) {
    const select=f.get('title-choice');
    select.value=name ?? '';
    await select.onchange();
    assert.deepEqual(log.at(-1),['/api/character/title',{character_id,active_title:name}]);
    const session=await f.app.request('auth/session');
    assert.equal(roster(session).active_title,name);
    assert.equal(f.get('hero-title').textContent,name ?? '');
  }
});

test('all atlas layers resolve against the published habitats, workshops, actors and quest spaces',async t=>{
  const fetch=await server(t);
  const get=async path=>(await fetch('/api/'+path)).json();
  const [book,island,journal,catalog]=await Promise.all(['encyclopedia','zone-meta/dawnbreak','quests','catalog'].map(get));
  shape(book,'families monsters packs dungeons zones professions workshop_recipes');
  for(const rows of [island,book]) {
    shape(rows,'waystones family_territories workshops');
    assert.equal(rows.waystones.length,3);
    for(const s of rows.waystones) shape(s,'region_id attunement_bit');
    for(const w of rows.workshops) shape(w,'station_id key');
    for(const r of rows.family_territories) shape(r,'family_id pack_id');
    for(const p of [...rows.family_territories,...rows.workshops,...rows.waystones]) {
      shape(p,'space zone_id x z');
      assert.ok(Number.isFinite(p.x) && Number.isFinite(p.z));
    }
  }
  for(const n of island.npcs) shape(n,'key district stand');
  for(const n of journal.npcs) shape(n,'key name');
  for(const m of book.monsters) shape(m,'id kind name family_id is_archmonster');
  for(const f of book.families) shape(f,'id name');
  for(const d of book.dungeons) shape(d,'id name level_range');
  for(const z of book.zones) shape(z,'id name level_range charted_only unlock_quest requires');
  for(const r of book.workshop_recipes) shape(r,'station_id output minimum_level profession_id');
  for(const p of book.packs) {
    shape(p,'id recommended_seats members');
    p.members.forEach(m=>shape(m,'kind level'));
  }
  const {app,state,hud,get:el}=await fixture(undefined,2,catalog,undefined,{...timers,fetch:async endpoint=>
    Response.json(({'/api/quests':journal,'/api/zone-meta/dawnbreak':island,'/api/catalog':catalog,'/api/encyclopedia':book})[endpoint]??{})});
  const all=app.buildPoints(island,book,state.character);
  const layer=name=>all.filter(p=>p.layer===name);
  assert.equal(layer('npc').length,15);
  assert.equal(layer('monster').length,new Set(book.family_territories.map(p=>p.pack_id)).size);
  assert.equal(layer('work').length,10);
  assert.equal(layer('way').length,3);
  assert.equal(layer('dungeon').length,2);
  assert.ok(layer('quest').some(p=>p.quest==='Q0.1'));
  assert.ok([...layer('dungeon'),...layer('monster')].every(p=>p.portraits.length));
  assert.ok(all.every(p=>app.project(p.chart,p).every(Number.isFinite)));
  el('char-modal').close();
  el('player').setAttribute('transform','translate(197.5 1127.5) rotate(45)');
  Object.assign(el('chart-stage'),{clientWidth:750,clientHeight:545});
  hud.atlas.open();
  hud.atlas.frame(0);
  await app.loadGuide();
  await new Promise(resolve=>setImmediate(resolve));
  hud.atlas.frame(200);
  assert.match(el('radar-bearing').textContent,/Arrived/);
  assert.match(el('chart-objective').textContent,/Two Knocks/);
});

test('live spell grammar and ten-slot deck receipts agree with the Order register and saved roster',async t=>{
  const fetch=await server(t), {spells}=await import('./kit.mjs');
  const book=await (await fetch('/api/spells')).json();
  shape(book,'spells passives empty');
  assert.equal(book.empty,255);
  assert.deepEqual(book.spells,spells);
  assert.equal(book.passives.length,12);
  for(const p of book.passives) shape(p,'id name summary unlock_level order');
  const guest=await (await fetch('/api/auth/guest',{method:'POST'})).json();
  const hero=roster(guest);
  shape(hero,'deck');
  shape(hero.deck,'slots passive_id');
  const f=await fixture(hero,2,undefined,undefined,{...timers,fetch});
  f.state.token=guest.session_token;
  f.get('char-modal').close();
  await f.hud.deck();
  for(const s of book.spells) {
    assert.ok(f.app.readProgram(s));
    assert.ok(f.app.gridCells(s,false,false).target);
  }
  assert.equal(f.get('role-radar').querySelectorAll('text').length,5,f.get('deck-note').textContent);
  assert.equal(f.get('range-grid').children.length,49);
  assert.deepEqual(f.get('spells').children.map(b=>+b.dataset.spell),hero.deck.slots);
  await f.get('deck-guardian').click();
  await f.get('deck-guardian').click();
  const confirmed=await f.app.request('auth/session');
  const saved=confirmed.characters[0];
  assert.equal(f.get('deck-note').textContent,'Deck saved');
  assert.deepEqual(f.state.character.deck,saved.deck);
  assert.deepEqual(f.get('spells').children.map(b=>+b.dataset.spell),saved.deck.slots);
  assert.notDeepEqual(saved.deck.slots,hero.deck.slots);
  await f.get('deck-undo').click();
  const restored=await f.app.request('auth/session');
  assert.deepEqual(restored.characters[0].deck,hero.deck);
});
