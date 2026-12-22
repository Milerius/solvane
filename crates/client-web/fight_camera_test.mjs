import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { css, fixture, html, read } from './test/fixture.mjs';
import { fight, unit } from './test/fight.mjs';

const languages=['en','fr','es','pt','ja'];
const locale=lang=>readFileSync(new URL('../i18n/locales/'+lang+'.ftl',import.meta.url),'utf8');
const rule=selector=>css.split('\n').find(line=>line.startsWith(selector+'{'));

// A hero outside any fight, with a scripted pack under the pointer.
async function world(overrides={}) {
  const f=await fixture(), log=[];
  f.get('char-modal').close();
  const s={hover:255,reach:false,room:[],battle:[],status:[],...overrides};
  Object.assign(f.game,{combat_stats:()=>[4,0],combat_revision:()=>1,patrol_hover:()=>s.hover,
    engage:id=>{log.push(['engage',id]);return s.reach;},room_stats:()=>s.room,dungeon_stats:()=>s.battle,
    pack_status:()=>s.status,
    patrol_info:id=>id===254?'Bell-Archon\nBell-Archon 1 12 630\n0 1':
      'Thorn Wisp\n★Thorn Wisp 4 2\nBriarback 3 6\nEcho Wisp 3 4\nBell Pup 2 7\n60 12'});
  f.hud.inspect=monster=>log.push(['inspect',monster]);
  const frame=f.app.combatHud(f.game,()=>{},f.hud,{combat(){}});
  f.app.worldKeys(f.game,{KeyC:'characteristics'},id=>log.push(['open',id]),()=>{},()=>{},f.hud);
  globalThis.innerWidth=1200;
  globalThis.innerHeight=800;
  const canvas=f.get('world-canvas');
  const press=(extra={})=>f.env.window.onpointerdown({target:canvas,button:0,clientX:600,clientY:400,...extra});
  const key=(code,name=code)=>{
    let passed=true;
    f.env.window.onkeydown({code,key:name,target:f.env.document.body,preventDefault(){},stopImmediatePropagation(){passed=false;}});
    return passed;
  };
  return {...f,s,log,frame,press,key,wheel:f.get('pack-wheel')};
}

test('T and O step through three boards and three walls, from the keys and from the corner icons',async()=>{
  const {press,get,s,log}=await fight();
  const board=get('tactical'), walls=get('occluders');
  assert.deepEqual([+board.dataset.state,+walls.dataset.state],[0,0]);
  assert.match(walls.title,/see-through \[O\]/);
  log.length=0;
  const seen=[];
  for(let i=0;i<3;i++) {
    press('KeyT');
    seen.push(board.getAttribute('aria-label'));
  }
  assert.deepEqual(seen,['Board: outlined tiles [T]','Board: plain tactical [T]','Board: scenic [T]']);
  for(const state of [1,2,0]) {
    walls.click();
    assert.equal(+walls.dataset.state,state);
    assert.equal(+board.dataset.state,0,'one choice never moves the other');
  }
  press('KeyO');
  board.click();
  assert.equal(s.view,1+3);
  assert.deepEqual(log,[],'a view is local and sends nothing');
  press('KeyT',{repeat:true});
  assert.equal(s.view,1+3);
});

test('the recenter pill exists only in a manual drag, and C, Home or a click end it',async()=>{
  const {press,get,s,log,frame,app,game}=await fight();
  const pill=get('recenter');
  assert.equal(pill.hidden,true);
  for(const release of [()=>press('KeyC'),()=>press('Home'),()=>pill.click()]) {
    s.mode=3;
    frame();
    assert.equal(pill.hidden,false);
    assert.equal(pill.textContent,'Recenter Camera (C)');
    // A new turn and a repaint leave the lens with the player.
    s.acting=2;
    s.revision++;
    frame();
    assert.equal(pill.hidden,false);
    log.length=0;
    release();
    frame();
    assert.deepEqual(log,[['camera',1,0,0]]);
    assert.equal(pill.hidden,true);
  }
  // The keyboard pan is a manual drag as well.
  press('KeyD');
  app.panFrame(game,1000);
  app.panFrame(game,1050);
  frame();
  assert.equal(pill.hidden,false);
});

test('the follow profile survives a reload, and a broken value falls back to the close one',async()=>{
  const stored=new Map(), localStorage={getItem:k=>stored.get(k)??null,setItem:(k,v)=>stored.set(k,String(v))};
  const own=Object.getOwnPropertyDescriptor(globalThis,'localStorage');
  Object.defineProperty(globalThis,'localStorage',{value:localStorage,configurable:true,writable:true});
  try {
    const first=await fight();
    assert.equal(first.s.profile,0);
    first.press('KeyV');
    first.press('KeyV');
    assert.equal(stored.get('solvane.lens'),'2');
    assert.equal((await fight()).s.profile,2);
    stored.set('solvane.lens','9');
    assert.equal((await fight()).s.profile,0);
  } finally {
    if(own) Object.defineProperty(globalThis,'localStorage',own);
    else delete globalThis.localStorage;
  }
});

test('Rust receives the lens buttons, a tile press stays with the page, and a dialog blocks both',async()=>{
  const {get,log}=await fight();
  const canvas=get('world-canvas');
  const down=button=>{
    let passed=true;
    canvas.onpointerdown({button,clientX:40,clientY:20,preventDefault(){},stopImmediatePropagation(){passed=false;}});
    return passed;
  };
  log.length=0;
  assert.deepEqual([down(1),down(2)],[true,true]);
  assert.deepEqual(log,[]);
  assert.equal(down(0),false);
  assert.deepEqual(log.splice(0),[['click',40,20]]);
  // Behind the banner the lens is free, and no tile takes a press.
  get('combat-result').hidden=false;
  assert.deepEqual([down(0),down(1),down(2)],[false,true,true]);
  get('combat-result').hidden=true;
  get('retreat-modal').showModal();
  assert.deepEqual([down(0),down(1),down(2)],[false,false,false]);
  assert.deepEqual(log,[]);
});

test('every species row matches the role and resistances of the simulation',async()=>{
  const {app}=await fixture();
  const source=readFileSync(new URL('../sim-core/src/world/combat/species.rs',import.meta.url),'utf8');
  const names=source.match(/pub enum MobKind \{([^}]+)\}/)[1].replace(/\/\/\/.*/g,'').match(/[A-Z]\w+/g);
  assert.equal(app.traits.length,names.length);
  const arms=(fn,value)=>{
    const body=source.slice(source.indexOf('fn '+fn),source.indexOf('\n    }\n',source.indexOf('fn '+fn)));
    const found=new Map();
    for(const [,left,right] of body.matchAll(/((?:Self::\w+\s*\|?\s*)+)=>\s*(\{\s*\w+|\[[^\]]+\]|\w+)/g))
      for(const [,name] of left.matchAll(/Self::(\w+)/g)) found.set(name,value(right));
    return found;
  };
  const roles=arms('archetype',text=>['Pursuer','Skirmisher','Protector','Controller'].indexOf(text.match(/\w+/)[0]));
  const resist=arms('resistances',text=>text.includes(';')?[0,0,0,0]:JSON.parse(text));
  names.forEach((name,id)=>{
    const [role,strong,weak]=app.traits[id], row=resist.get(name);
    assert.equal(role,roles.get(name),name);
    if(row.every(n=>!n)) return assert.deepEqual([strong,weak],[undefined,undefined],name);
    assert.equal(row[strong],Math.max(...row),name);
    assert.equal(row[weak],Math.min(...row),name);
  });
});

test('the pack card lists level, species, crown, role and elements, and never counts onlookers as fighters',async()=>{
  const {s,frame,get}=await world();
  const tip=get('patrol-tip');
  s.hover=4;
  frame();
  assert.equal(tip.hidden,false);
  assert.match(tip.textContent,/Thorn Wisp.*Total level 12 · Expected XP \+60/);
  const rows=tip.querySelectorAll('li');
  assert.deepEqual(rows.map(row=>row.querySelector('small').textContent),[' · Lv. 4',' · Lv. 3',' · Lv. 3',' · Lv. 2']);
  assert.deepEqual(rows.map(row=>!!row.querySelector('.crown')),[true,false,false,false]);
  assert.equal(rows[0].querySelector('.crown').title,'Leader');
  assert.match(rows[0].textContent,/★ Thorn Wisp/);
  assert.match(rows[0].querySelector('.pips').textContent,/Controller▲ Root▼ Solar/);
  assert.equal(rows[0].querySelectorAll('.element')[1].getAttribute('aria-label'),'Weak · Solar');
  // The last chamber: one crowned boss who fights and five bodies who do not.
  s.hover=254;
  s.room=[3,0,0,1,80,80,1,0];
  frame();
  assert.equal(tip.querySelectorAll('li').length,1);
  assert.equal(tip.querySelector('.crown').title,'Boss');
  assert.match(tip.textContent,/Bell-Archon.*Lv\. 1 · 630 HP.*\+5 onlookers, not fighting.*Total level 1$/);
  s.hover=255;
  frame();
  assert.equal(tip.hidden,true);
});

test('a press on a pack opens two choices, and Engage walks until the pack is in reach',async t=>{
  let now=5000;
  t.mock.method(performance,'now',()=>now);
  const {s,log,frame,press,wheel,get}=await world();
  press();
  assert.equal(wheel.hidden,true,'open ground has no wheel');
  s.hover=4;
  press({clientX:1190,clientY:10});
  assert.equal(wheel.hidden,false);
  assert.deepEqual([wheel.style.left,wheel.style.top],['1100px','100px'],'the wheel stays on screen');
  assert.deepEqual(wheel.children.map(b=>b.textContent),['Engage','Inspect Bestiary']);
  assert.equal(wheel.getAttribute('role'),'menu');
  assert.deepEqual(log,[]);
  get('pack-engage').click();
  assert.equal(wheel.hidden,true);
  frame();
  frame();
  assert.deepEqual(log.splice(0),[['engage',4]]);
  now+=400;
  s.reach=true;
  frame();
  now+=400;
  frame();
  assert.deepEqual(log,[['engage',4]],'the request is sent once in reach');
});

test('right click, Escape, another place and steering all let go of a pack, while E and F pass through',async t=>{
  let now=5000;
  t.mock.method(performance,'now',()=>now);
  const {s,log,frame,press,key,wheel,get}=await world({hover:4});
  const canvas=get('world-canvas');
  for(const dismiss of [()=>press({button:2}),()=>assert.equal(key('Escape'),false),()=>press({target:get('tools')}),
    ()=>{s.hover=255;press();s.hover=4;},()=>wheel.oncontextmenu({preventDefault(){}})]) {
    press();
    assert.equal(wheel.hidden,false);
    dismiss();
    assert.equal(wheel.hidden,true);
  }
  assert.deepEqual(log,[],'Escape closed the wheel and not the world');
  for(const code of ['KeyE','KeyF']) {
    press();
    assert.equal(key(code),true,code+' still reaches the quick engage');
    assert.equal(wheel.hidden,true);
  }
  // The menu keys stay inside the wheel, and a press inside keeps it open.
  press();
  const focused=[];
  for(const button of wheel.children) button.focus=()=>focused.push(button.id);
  assert.deepEqual([key('ArrowRight'),key('Tab'),key('Enter'),key('Space',' ')],[false,false,false,false]);
  assert.equal(focused.length,2);
  press({target:get('pack-engage')});
  assert.equal(wheel.hidden,false);
  for(const cancel of [()=>key('KeyW','w'),()=>press({target:canvas,button:2})]) {
    press();
    get('pack-engage').click();
    cancel();
    frame();
    assert.deepEqual(log,[]);
  }
  // A pack that can never be reached is given up.
  press();
  get('pack-engage').click();
  now+=20001;
  frame();
  assert.deepEqual(log,[]);
});

test('Inspect opens the species, or the named champion that leads the pack',async()=>{
  const {s,log,press,get}=await world({hover:4});
  press();
  get('pack-codex').click();
  s.status=[4,2,0,0,0,0,0,3];
  press();
  get('pack-codex').click();
  s.hover=254;
  s.status=[];
  press();
  get('pack-codex').click();
  assert.deepEqual(log,[['inspect',{id:2}],['inspect',{id:19}],['inspect',{id:12}]]);
});

test('the tower badge shows I to IV and the chamber, and trusts the fight over the gate',async()=>{
  const {app,game,hud,get,s}=await world();
  const badge=get('resonance-badge'), draw=app.dungeonRoom(game,hud), rings=[];
  app.bus.on('Resonance',ring=>rings.push(ring));
  draw(0,0);
  assert.equal(badge.hidden,true);
  s.room=[1,0,0,1,80,80,2,0];
  draw(0,0);
  assert.equal(badge.hidden,false);
  assert.match(badge.textContent,/\?1\/3$/);
  assert.match(badge.title,/first fight/);
  // The fight carries the tier. The next chambers keep it.
  s.room=[];
  s.battle=[1,0,2];
  draw(1,0);
  assert.match(badge.textContent,/III1\/3$/);
  s.battle=[];
  s.room=[2,0,0,1,80,80,2,0];
  draw(0,0);
  assert.match(badge.textContent,/III2\/3$/);
  s.room=[3,0,0,1,80,80,1,0];
  draw(0,0);
  assert.equal(badge.getAttribute('aria-label'),'Resonance III · Boss');
  assert.deepEqual(rings.at(-1),{tier:2,room:3});
  s.room=[];
  draw(0,0);
  assert.equal(badge.hidden,true);
  // The practice hall is no run.
  game.encounter_id=()=>15;
  s.battle=[3,0,0];
  draw(1,0);
  assert.equal(badge.hidden,true);
  assert.deepEqual([0,1,2,3].map(app.resonance),['I','II','III','IV']);
});

async function victory(extra={}) {
  const f=await fight({units:[unit({}),unit({order:0,unowned:1}),unit({ally:0,hp:0,kind:12,rank:8}),unit({ally:0,hp:0,kind:7})]});
  const {s,game,frame}=f, live=game.combat_stats, sent=[];
  f.state.last_chest=null;
  Object.assign(game,{encounter_id:()=>16,dungeon_stats:()=>[3,3,2,0,0,0,0],...extra,
    combat_stats:()=>s.turn?[...live().slice(0,2),7,0,255,0,2,0,0,0,1,1,300,70,0,0,40,120,35,2,8,6]:live(),
    combat_action:action=>{sent.push(action);if(action===12 && game.online()) {s.turn=0;s.revision++;}}});
  f.hud.victory=()=>{};
  f.replies.push(new Error('no receipt'));
  s.revision++;
  frame();
  return {...f,sent};
}

test('the victory banner floats over the live room with every fact of the fight',async()=>{
  const {get}=await victory();
  assert.equal(get('combat-result').hidden,false);
  assert.match(get('result-time').textContent,/Turn 7 · 0:00/);
  assert.equal(get('result-resonance').textContent,'Resonance III');
  assert.match(get('result-challenge').textContent,/Backstabber.*Completed/);
  assert.match(get('result-xp').textContent,/40 \/ 400/);
  assert.deepEqual(get('result-pack').children.map(row=>row.children.at(-2).textContent+' '+row.children.at(-1).textContent),
    ['Fighter 2 Lv. 4','Fighter 3 Lv. 4']);
  assert.equal(get('result-pack').getAttribute('aria-label'),'Defeated pack');
  assert.match(get('battle-summary').textContent,/Damage dealt120/);
  // Nothing covers the chamber, and the empty part of the layer takes no press.
  const layer=rule('#combat-result'), card=rule('#result-card');
  assert.match(layer,/pointer-events:none/);
  assert.doesNotMatch(layer,/background|backdrop|inset:0/);
  assert.match(card,/pointer-events:auto/);
  assert.ok(!html.includes('id="combat-result" role="dialog" aria-modal="true"'));
});

test('Continue, Space, Escape and Enter each drop back onto the floor, also while offline',async()=>{
  for(const online of [true,false]) {
    for(const leave of [f=>f.get('continue').click(),f=>f.press('Space'),f=>f.press('Escape'),f=>f.press('Enter')]) {
      const f=await victory({online:()=>online});
      leave(f);
      f.frame();
      assert.deepEqual(f.sent,[12]);
      assert.equal(f.get('combat-result').hidden,true);
      assert.ok(!f.env.document.body.classList.contains('combat'));
      assert.ok(!f.get('system-modal').open);
    }
  }
  // Space on another focused control of the banner presses that control.
  const f=await victory();
  f.press('Space',{target:{matches:selector=>selector.startsWith('button:focus-visible')}});
  assert.deepEqual(f.sent,[]);
  assert.equal(f.get('combat-result').hidden,false);
});

test('every new label exists in five languages and the sleeping cue has a shader on both ends',()=>{
  const keys=['fight_follow_tight','fight_follow_soft','fight_follow_lock','fight_recenter','pack_total_level','pack_boss',
    'pack_leader','pack_onlookers','pack_actions','pack_engage','pack_inspect','role_pursuer','role_skirmisher','role_protector',
    'role_controller','resonance_title','resonance_unknown','result_defeated',
    ...['scenic','semi','full'].map(k=>'fight_view_'+k),...['ghost','hidden','solid'].map(k=>'fight_walls_'+k)];
  for(const lang of languages) {
    const text=locale(lang);
    for(const key of keys) assert.match(text,new RegExp('^'+key+' = \\S','m'),lang+' '+key);
    assert.doesNotMatch(text,/[\u2013\u2014]/);
  }
  for(const part of ['vert','frag']) assert.match(read('src/render3d/fx.'+part),/mode==58/);
});
