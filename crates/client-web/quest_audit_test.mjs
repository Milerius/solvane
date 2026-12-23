// Walks every quest through the shipped UI with the catalog the server sends.
// The Rust audit owns reach and paths. This side owns prompts, keys and routes.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { setImmediate as flush } from 'node:timers/promises';
import { fixture, hero, catalog } from './test/fixture.mjs';

const catalogued=JSON.parse(readFileSync(new URL('./test/quest_catalog.json',import.meta.url),'utf8'));
const live=catalogued, steps=live.story_steps, step=key=>steps.find(s=>s.key===key);
const story=live.quests.filter(q=>q.chapter>0);

// A small room with the rules of steps.rs and quests.rs.
async function world(milestones,space=0,live=catalogued) {
  const server=structuredClone({...hero,milestones});
  const room={server,space,at:[0,0],busy:false,ready:[],rejected:[],turned:[],zone:[]};
  const answers={'/api/quests':()=>live,'/api/catalog':()=>catalog,
    '/api/auth/session':()=>({characters:[server]}),
    '/api/zone-meta/dawnbreak':()=>JSON.parse(readFileSync(new URL('../../assets/runtime/dawnbreak_v2_meta.json',import.meta.url),'utf8'))};
  const env={fetch:async(url,options={})=>{
    if(url==='/api/quests/complete') {
      const {quest_id}=JSON.parse(options.body), q=live.quests.find(q=>q.id===quest_id);
      assert.ok(q.evidence.every(([key,n])=>(server.milestones[key]??0)>=n),quest_id+' without evidence');
      server.milestones['quest_done:'+quest_id]=1;
      if(q.milestone_id) server.milestones[q.milestone_id]=1;
      room.turned.push(quest_id);
      return {ok:true,json:()=>structuredClone({character:server,quest_id,newly_completed:true})};
    }
    const data=(answers[url]??(()=>({})))();
    return {ok:true,status:200,json:()=>structuredClone(data)};
  }};
  const f=await fixture({...hero,milestones},space,catalog,undefined,env);
  const m=server.milestones, {game}=f;
  const near=(x,z,reach)=>Math.hypot(room.at[0]-x,room.at[1]-z)<=reach;
  Object.assign(game,{
    space:()=>room.space, walk_to_world:(x,z)=>{ room.at=[x*1000,z*1000]; return true; },
    story_near:(x,z)=>near(x,z,room.space===1?3000:2500), story_pending:()=>room.busy,
    story_step:code=>{
      const s=steps[code-1];
      assert.equal(s.code,code);
      if(!m[s.requires] || s.space_id!==room.space || !near(s.x_mm,s.z_mm,s.radius_mm)) return room.rejected.push(s.key);
      if(s.key.startsWith('span_patch_') && s.key!=='span_patch_accepted') m.span_patch_shape??=s.key.endsWith('round')?1:2;
      const bowl=['span_place_left','span_place_right','span_place_glove'].indexOf(s.key);
      if(bowl>=0) m.span_place_mask|=1<<bowl;
      m[s.key]=1;
      room.busy=true;
    },
    patrol_position:id=>[id,1], patrol_info:id=>'Patrol '+id+'\n', herb_position:()=>room.ready
  });
  const {app,get,hud}=f;
  for(const id of ['char-modal','quest-modal']) get(id).close();
  app.worldKeys(game,{},assert.fail,app.worldOverlays(game,hud,{close(){}}),assert.fail,hud);
  room.settle=async()=>{
    for(let i=0;i<4;i++) {
      hud.story.frame();
      room.busy=false;
      await flush();
    }
  };
  room.press=async code=>{
    let taken=false;
    f.env.window.onkeydown({code,target:f.env.document.body,preventDefault(){taken=true;},stopImmediatePropagation(){}});
    await room.settle();
    return taken;
  };
  room.stand=async key=>{
    const s=step(key);
    room.space=s.space_id;
    // The edge of reach, not the center of the prop.
    room.at=[s.x_mm+s.radius_mm-20,s.z_mm];
    await room.settle();
  };
  await room.settle();
  return Object.assign(f,{room,m,panel:get('story-steps')});
}
const done=(...ids)=>Object.fromEntries(['Q0.1','Q0.2','Q0.3','Q0.4','Q0.5',...ids].map(id=>['quest_done:'+id,1]));

// Evidence that the world itself records at the place navigation leads to.
function witness(m,key) {
  if(key==='span_patch_count') m[key]=(m[key]??0)+1;
  else if(key==='tide_cove_boarded' || key==='tide_quay_arrived') m.tide_cove_boarded=m.tide_quay_arrived=1;
  else if(key.endsWith('_patrol_won')) m[key]=1;
  else if(key.startsWith('belfry_')) Object.assign(m,{belfry_room_clear:3,belfry_cleared:1});
  else return false;
  return true;
}
async function turnIn(f) {
  const {get,room}=f, action=get('quest-action');
  for(let i=0;i<12 && get('quest-modal').open;i++) {
    assert.ok(action.textContent.trim() && !action.disabled,'a dead dialogue button');
    await action.click();
    await room.settle();
  }
  assert.equal(get('quest-modal').open,false,'the dialogue never closed');
}

// Follow the quest marker and answer each prompt, by key or by mouse.
async function walk(f,q,how) {
  const {app,state,room,m,panel,get,game}=f, seen=[];
  for(let turn=0;turn<30 && !m['quest_done:'+q.id];turn++) {
    const now=state.character, [label,site]=app.objective(q,now);
    assert.ok(label?.trim(),q.id+' has no objective text');
    const next=app.nextSite(q,now,site), goal=await app.destination(game,q,next,now);
    assert.ok(goal?.name && Number.isFinite(goal.x+goal.z),q.id+' has no route to '+next);
    room.at=[goal.x*1000,goal.z*1000];
    if(goal.name.startsWith('Enter the shrine') || goal.name.startsWith('Exit the shrine')) {
      room.space=room.space===1?0:1;
      room.at=room.space===1?[0,3000]:[5250,-250];
      await room.settle();
      continue;
    }
    const missing=q.evidence.find(([key,n])=>(m[key]??0)<n)?.[0];
    if(missing && !step(missing) && witness(m,missing)) {
      await f.hud.refresh();
      await room.settle();
      continue;
    }
    await room.settle();
    const prompt=panel.firstElementChild;
    assert.equal(panel.hidden,false,q.id+' is silent at '+next);
    assert.equal(prompt.tag,'button',q.id+' only offers a hint at '+next+': '+panel.textContent);
    assert.match(prompt.textContent,/^E \/ F\S*.{4}/);
    seen.push(prompt.textContent);
    if(how==='click') prompt.click();
    else assert.equal(await room.press(how),true,how+' is ignored at '+next);
    await room.settle();
    if(get('quest-modal').open) await turnIn(f);
  }
  assert.equal(m['quest_done:'+q.id],1,q.id+' never settles: '+seen.join(' > '));
  assert.deepEqual(room.rejected,[],q.id+' offered a step the room rejects');
}

for(const how of ['KeyE','KeyF','click']) test('every mainland quest settles by '+how+' alone, errands included',async()=>{
  const f=await world(done());
  assert.deepEqual(story.map(q=>q.id).sort(),['Q1.1','Q1.2','Q1.3','Q1.S1','Q1.S2','Q2.1','Q2.2','Q2.3','Q2.4','Q3.1']);
  const left=new Set(story);
  while(left.size) {
    const q=[...left].find(q=>f.m['quest_done:'+q.prereq]);
    assert.ok(q,'a prerequisite is missing');
    if(q.optional) f.state.character.pinned=q.id;
    await walk(f,q,how);
    left.delete(q);
  }
  assert.equal(f.room.turned.length,10);
});

test('every island quest names its next stop and reaches a live final action',async()=>{
  const f=await world({},2), {app,state,game,get,hud,m}=f;
  for(const q of live.quests.filter(q=>q.chapter===0)) {
    for(const key of Object.keys(m)) delete m[key];
    if(q.prereq) m['quest_done:'+q.prereq]=1;
    for(let i=0;i<=q.evidence.length;i++) {
      await hud.refresh();
      const [label,site]=app.objective(q,state.character);
      assert.ok(label?.trim(),q.id);
      const goal=await app.destination(game,q,app.nextSite(q,state.character,site),state.character);
      assert.ok(goal?.name && Number.isFinite(goal.x+goal.z),q.id);
      if(q.evidence[i]) m[q.evidence[i][0]]=q.evidence[i][1];
    }
    assert.equal(app.questDialogue(hud,4,q),true);
    const action=get('quest-action');
    for(let i=1;i<q.dialogue.length;i++) action.click();
    assert.ok(action.textContent.trim() && action.textContent!=='Next' && !action.disabled,q.id);
    get('quest-modal').close();
  }
});

test('The Other Half takes its two clues in either order and by dialogue alone',async()=>{
  for(const order of [['span_line_seen','span_map_talk'],['span_map_talk','span_line_seen']]) {
    const f=await world(done());
    for(const key of order) {
      await f.room.stand(key);
      assert.match(f.panel.textContent,/^E \/ F/);
      await f.room.press('KeyE');
      f.get('quest-modal').close();
      assert.equal(f.m[key],1);
    }
    assert.deepEqual(f.room.rejected,[]);
  }
  const f=await world(done());
  await f.room.stand('span_map_talk');
  assert.equal(f.app.questDialogue(f.hud,0),true);
  await f.room.settle();
  assert.equal(f.m.span_map_talk,1,'talking to the Bellkeeper is the evidence');
});

test('a locked prop names the missing step and leaves E and F to the world',async()=>{
  const rows=[['span_line_released',done('Q1.1'),/Release the rescue line · Clear the Bell-Hounds.*first/],
    ['span_line_released',done(),/Finish The Other Half first/],
    ['tide_ferry_met',done('Q1.1','Q1.2','Q1.3'),/Meet the Ferrymaster · Board the Suntide Skiff.*first/],
    ['root_peg_freed',{...done('Q1.1','Q1.2','Q1.3','Q2.1','Q2.2','Q2.3'),root_warden_met:1},/Free the peg · Quiet the Thorn-Wisps.*first/]];
  for(const [key,milestones,text] of rows) {
    const f=await world(milestones);
    await f.room.stand(key);
    assert.equal(f.panel.hidden,false,key+' is silent');
    assert.match(f.panel.textContent,text);
    assert.equal(f.panel.dataset.keys,undefined);
    assert.equal(f.hud.story.key({code:'KeyE'}),false);
    assert.deepEqual(f.room.rejected,[]);
  }
});

test('Walk There goes through the shrine door to the open side of the table',async()=>{
  const f=await world({...done(),span_map_talk:1}), {app,state,game,room}=f;
  const q=story.find(q=>q.id==='Q1.1'), stops=[];
  game.walk_to_world=(x,z)=>{ stops.push([room.space,x,z]); return true; };
  const nav=app.questNavigation(game,()=>{});
  await nav.visit(q,app.nextSite(q,state.character,'bellkeeper'),true);
  room.space=1;
  app.bus.emit('ZoneChanged',{from:0,to:1});
  for(let i=0;i<4;i++) await flush();
  const door=live.stands.shrine_door;
  assert.deepEqual(stops,[[0,door.x_mm/1000,door.z_mm/1000],[1,.25,1.75]]);
});

test('a lost crossing routes back to the south end, and herbs route to a ready patch',async()=>{
  const f=await world({...done('Q1.1','Q1.2','Q1.3','Q2.1','Q2.2'),root_span_south:1,span_patch_accepted:1});
  const {app,state,game,room}=f, q=id=>story.find(q=>q.id===id);
  assert.equal(app.nextSite(q('Q2.3'),state.character,'grove_archivist'),'root_span_south');
  room.ready=[-2.25,-4.75];
  const herb=await app.destination(game,q('Q1.S1'),'span_patch_count',state.character);
  assert.deepEqual([herb.x,herb.z],room.ready);
  room.ready=[];
  const fallback=await app.destination(game,q('Q1.S1'),'span_patch_count',state.character);
  assert.ok(Number.isFinite(fallback.x+fallback.z));
});

test('every route to the mainland follows the stands of the running map',async()=>{
  const moved=structuredClone(catalogued), at=(x,z)=>({x_mm:x,z_mm:z});
  // The same rows as the server sends today, at the places of another export.
  assert.deepEqual(Object.keys(catalogued.stands).sort(),['bridge','cove','herbs','shrine_door']);
  moved.stands={bridge:at(-73750,62250),shrine_door:at(-12750,9250),cove:at(18750,-94750),herbs:[at(-30250,40750)]};
  Object.assign(moved.belfry,at(7250,-20750));
  const {app,game,room,state}=await world({...done(),span_patch_accepted:1},0,moved), q=id=>moved.quests.find(q=>q.id===id);
  const goal=async(id,site)=>{ const p=await app.destination(game,q(id),site,state.character); return [p.x,p.z]; };
  assert.deepEqual(await goal('Q0.1','elder_bellkeeper'),[-73.75,62.25]);
  assert.deepEqual(await goal('Q1.1','span_line_seen'),[-12.75,9.25]);
  assert.deepEqual(await goal('Q2.1','tide_cove_boarded'),[18.75,-94.75]);
  assert.deepEqual(await goal('Q1.S1','span_patch_count'),[-30.25,40.75]);
  state.character.milestones.span_patch_count=2;
  assert.deepEqual(await goal('Q1.S1','span_patch_count'),[-30.25,40.75],'the map may hold fewer patches than the errand asks');
  assert.deepEqual(await goal('Q3.1','belfry_cleared'),[7.25,-20.75]);
});

test('the outbound guild route points to the southern threshold',async()=>{
  const {app,game,room,state}=await world({...done(),span_map_talk:1});
  room.space=1;
  const q=story.find(q=>q.id==='Q1.1');
  const goal=await app.destination(game,q,'span_line_released',state.character);
  assert.deepEqual([goal.x,goal.z],[0,9.75]);
});
