import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { fixture, read } from './test/fixture.mjs';

// [hp,max,shield,ap,mp,lp,max lp,ally,burn,poison,root,tile,lock,dodge,level,
//  four resistances,room hp,room shield,facing,flags,bonus ap,bonus mp,
//  four masteries,species,unowned,order,initiative,rank]
function unit({hp=80,max=100,shield=0,ap=6,mp=3,ally=1,tile=0,flags=0,burn=0,kind=255,unowned=0,order=1,rank=0,res=[100,100,100,100]}) {
  return [hp,max,shield,ap,mp,6,6,ally,burn,0,0,tile,34,25,4,...res,hp,shield,1,flags,0,0,4,0,0,0,kind,unowned,order,55,rank];
}

async function fight(overrides={}) {
  const f=await fixture();
  f.get('char-modal').close();
  const log=[];
  const s={turn:1,mine:1,slot:255,phase:1,local:0,acting:0,playback:0,pending:0,ready:0,ticks:0,revision:1,
    order:[0,2,1,3],anchors:[],hover:255,forecast:[0],tracking:true,legal:true,
    units:[unit({tile:78}),unit({tile:70,order:0,unowned:1}),
      unit({ally:0,tile:90,hp:20,shield:10,kind:0,rank:8,flags:1|2,burn:2,res:[115,60,100,100]}),unit({ally:0,tile:91,kind:9})],
    pads:[78,65,91,64,66,52,87,86,88,100,74,101],...overrides};
  Object.assign(f.game,{
    combat_stats:()=>[4,s.pending,s.turn,s.mine,s.slot,0,s.phase,s.local,s.acting,s.playback,0,0],
    combat_unit:id=>s.units[id]??[],combat_name:i=>i>=4?'Fighter '+(i-4):'Spell',
    combat_spell:slot=>slot<4?[2,0,1,4,0,25,0,0,0,0,1,0,0]:[],
    combat_revision:()=>s.revision,combat_hover:()=>s.hover,combat_forecast:()=>s.forecast,combat_floaters:()=>s.anchors,
    formation:()=>[240,s.ready,0,0,0,0,8,0,...s.order],turn_clock:()=>s.ticks,deployment:()=>s.pads,
    encounter_id:()=>2,face_direction(){},
    combat_card:(id,act)=>{log.push(['card',id,act]);return act && s.legal;},
    combat_camera:(op,x,y)=>{log.push(['camera',op,x,y]);if(op===2) s.tracking=x>0;return s.tracking;},
    deploy:tile=>log.push(['deploy',tile]),combat_action:a=>log.push(['action',a]),
    combat_click:(x,y)=>{log.push(['click',x,y]);return s.legal;},cancel_selection:()=>{log.push(['cancel']);return s.slot!==255;}
  });
  const frame=f.app.combatHud(f.game,()=>{},f.hud,{combat(){}});
  const draw=()=>{s.revision++;frame();};
  frame();
  f.app.worldKeys(f.game,{},()=>{},()=>{},()=>{},f.hud);
  const press=(code,extra={})=>f.env.window.onkeydown({code,key:code==='Space'?' ':code,target:f.env.document.body,
    preventDefault(){},stopImmediatePropagation(){},...extra});
  return {...f,s,log,frame,draw,press,cards:()=>f.get('initiative').children};
}

test('the turn order shows portrait, team, life, shield, order, Next, companion and leader on one card',async()=>{
  const {cards,get}=await fight();
  assert.deepEqual(cards().map(c=>c.dataset.unit),[0,2,1,3]);
  const [hero,leader,companion]=cards();
  assert.ok(hero.classList.contains('acting') && hero.classList.contains('friend'));
  assert.equal(hero.firstElementChild.getAttribute('aria-current'),'step');
  assert.ok(leader.classList.contains('foe') && leader.classList.contains('leader'));
  assert.ok(companion.classList.contains('summon'));
  const [face,life,guard,order,tag]=leader.firstElementChild.children;
  assert.match(face.firstElementChild.className,/beast-art/);
  assert.equal(hero.querySelector('.face').firstElementChild.firstElementChild.getAttribute('href'),'#sigil-1');
  assert.deepEqual([life.style['--life'],guard.style['--life'],guard.hidden],['20%','10%',false]);
  assert.equal(hero.firstElementChild.children[2].hidden,true);
  assert.deepEqual([order.textContent,tag.textContent],['2','Next']);
  assert.match(leader.firstElementChild.getAttribute('aria-label'),/^2 · Fighter 2 · 20\/100 \+10 · Burned · 2 · Wet/);
  assert.equal(get('timeline-title').textContent,'Turn order');
});

test('the defeated move to the end, and Next skips them',async()=>{
  const {cards,draw,s}=await fight();
  s.units[2][0]=0;
  draw();
  assert.deepEqual(cards().map(c=>c.dataset.unit),[0,1,3,2]);
  assert.equal(cards()[1].querySelector('.tag').textContent,'Next');
  assert.ok(cards()[3].classList.contains('fallen'));
  assert.equal(cards()[3].querySelector('.order').textContent,'×');
});

test('hover points at the fighter, click pins or casts, and a double click only moves the lens',async()=>{
  const f=await fight(), {cards,log,s,draw,get,app}=f;
  const button=cards()[1].firstElementChild;
  log.length=0;
  button.onpointerenter();
  button.onpointerleave();
  assert.deepEqual(log.splice(0),[['card',2,false],['card',255,false]]);
  button.onclick({detail:1});
  assert.equal(get('fighter-card').hidden,false);
  assert.match(get('fighter-card').textContent,/Fighter 2.*20 \/ 100.*\+10.*Initiative55.*Lock34.*Dodge25/);
  assert.match(get('fighter-elements').textContent,/Tide0%-40%|Tide\+?0%-40%/);
  button.onclick({detail:2});
  assert.equal(get('fighter-card').hidden,false);
  button.ondblclick();
  assert.deepEqual(log.splice(0),[['camera',3,2,0]]);
  s.slot=0;
  draw();
  button.onclick({detail:1});
  assert.deepEqual(log.splice(0),[['card',2,true]]);
  // An illegal target denies with a sound. The spell and the pin remain.
  const cues=[];
  app.bus.on('AudioCue',cue=>cues.push(cue));
  s.legal=false;
  button.onclick({detail:1});
  assert.deepEqual(cues,['ui_wood_deny']);
  assert.equal(s.slot,0);
});

test('fighters stay inspectable during the enemy turn and Escape closes the card before the menu',async()=>{
  const {cards,s,draw,get,press,log}=await fight({mine:0,playback:1,acting:2});
  s.hover=90;
  draw();
  assert.equal(get('target-inspector').hidden,false);
  assert.match(get('target-name').textContent,/Fighter 2/);
  s.hover=70;
  draw();
  assert.match(get('target-name').textContent,/Fighter 1/);
  cards()[0].firstElementChild.onclick({detail:1});
  assert.equal(get('fighter-card').hidden,false);
  s.units[0][0]=33;
  draw();
  assert.match(get('fighter-life').textContent,/33 \/ 100/);
  // A joining ally renumbers the slots, so the card must not change fighter.
  s.units[1][31]=3;
  draw();
  assert.equal(get('fighter-card').hidden,true);
  cards()[0].firstElementChild.onclick({detail:1});
  log.length=0;
  press('Escape');
  assert.equal(get('fighter-card').hidden,true);
  assert.deepEqual(log,[]);
  assert.ok(!get('system-modal').open);
});

test('Space acts on the own turn and recenters in every other live state, Home always recenters',async()=>{
  const {s,press,log,app}=await fight();
  const space=(state,extra)=>{
    Object.assign(s,{phase:1,mine:1,playback:0,pending:0},state);
    log.length=0;
    press('Space',extra);
    return log.splice(0);
  };
  const act=[['action',10]], center=[['camera',1,0,0]];
  assert.deepEqual(space({}),act);
  assert.deepEqual(space({phase:0}),act);
  assert.deepEqual(space({phase:0,mine:0}),act);
  assert.deepEqual(space({mine:0}),center);
  assert.deepEqual(space({playback:1}),center);
  assert.deepEqual(space({pending:1}),[]);
  assert.deepEqual(space({phase:2}),[]);
  // A key held across the handover repeats. It can neither end nor recenter.
  assert.deepEqual(space({},{repeat:true}),[]);
  assert.deepEqual(space({mine:0},{repeat:true}),[]);
  for(const state of [{phase:0},{},{mine:0}]) {
    Object.assign(s,{phase:1,mine:1},state);
    press('Home');
    assert.deepEqual(log.splice(0),center);
  }
  assert.equal(app.spaceAction([4,0]),'');
  // A control with keyboard focus keeps its own Space.
  const focused={matches:selector=>selector.startsWith('button:focus-visible')};
  assert.deepEqual(space({},{target:focused}),[]);
});

test('V toggles Follow Active, movement keys pan in view units, and blur releases them',async()=>{
  const {press,log,app,game,env,get,s}=await fight();
  log.length=0;
  press('KeyV');
  assert.deepEqual(log.at(-1),['camera',2,0,0]);
  assert.equal(get('follow-active').getAttribute('aria-pressed'),'false');
  assert.match(get('follow-active').title,/off \[V\]/);
  get('follow-active').click();
  assert.equal(s.tracking,true);
  press('KeyD');
  press('KeyW');
  app.panFrame(game,1000);
  log.length=0;
  app.panFrame(game,1050);
  const [[,op,x,y]]=log;
  assert.equal(op,0);
  assert.ok(Math.abs(Math.hypot(x,y)-.025)<1e-9 && x>0 && y>0);
  env.window.onkeyup({code:'MetaLeft',key:'Meta'});
  log.length=0;
  app.panFrame(game,1075);
  assert.deepEqual(log,[],'Cmd hides the release of a letter');
  press('KeyD');
  env.window.onkeyup({code:'KeyD'});
  env.window.onblur();
  log.length=0;
  app.panFrame(game,1100);
  assert.deepEqual(log,[]);
});

test('a right drag pans after six pixels, a right click still disarms, two fingers pan and zoom without a cast',async()=>{
  const {env,get,log,s}=await fight();
  globalThis.innerHeight=1000;
  const canvas=get('world-canvas'), base={preventDefault(){},stopImmediatePropagation(){}};
  const down=e=>canvas.onpointerdown({...base,button:0,...e}), move=e=>env.window.onpointermove(e);
  s.slot=0;
  log.length=0;
  down({button:2,clientX:10,clientY:10});
  move({buttons:2,clientX:90,clientY:10});
  assert.deepEqual(log.splice(0),[['cancel']]);
  s.slot=255;
  down({button:2,clientX:10,clientY:10});
  log.length=0;
  move({buttons:2,clientX:13,clientY:10});
  assert.deepEqual(log,[]);
  move({buttons:2,clientX:63,clientY:110});
  assert.deepEqual(log.splice(0),[['camera',0,-.05,.1]]);
  env.window.onpointerup({type:'pointerup',button:2});
  move({buttons:2,clientX:93,clientY:110});
  assert.deepEqual(log,[]);

  down({pointerType:'touch',pointerId:1,clientX:100,clientY:100});
  assert.deepEqual(log,[]);
  env.window.onpointerup({type:'pointerup',button:0,pointerId:1,clientX:100,clientY:100});
  assert.deepEqual(log.splice(0),[['click',100,100]]);
  down({pointerType:'touch',pointerId:1,clientX:100,clientY:100});
  down({pointerType:'touch',pointerId:2,clientX:200,clientY:100});
  move({pointerId:2,clientX:240,clientY:100});
  assert.deepEqual(log.splice(0),[['camera',0,-.02,0],['camera',4,-2,0]]);
  for(const pointerId of [1,2]) env.window.onpointerup({type:'pointerup',button:0,pointerId,clientX:1,clientY:1});
  assert.deepEqual(log,[]);
  delete globalThis.innerHeight;
});

test('the shared clock drains on the active card, warns twice and never refills on a repaint',async t=>{
  let now=0;
  t.mock.method(performance,'now',()=>now);
  const {cards,s,frame,draw,app}=await fight({ticks:450});
  const cues=[];
  app.bus.on('AudioCue',cue=>cues.push(cue));
  const card=cards()[0];
  frame();
  assert.ok(card.classList.contains('timed'));
  assert.deepEqual([card.querySelector('.clock').textContent,card.style['--clock']],['45','100.0%']);
  now=30000;
  s.ticks=150;
  draw();
  assert.equal(card.querySelector('.clock').textContent,'15');
  assert.equal(card.style['--clock'],'33.3%');
  // An enemy round hides the ring without pausing the room's clock.
  now=32000;
  s.playback=1;
  draw();
  assert.ok(!card.classList.contains('timed'));
  s.playback=0;
  s.ticks=120;
  now=33000;
  draw();
  assert.equal(card.querySelector('.clock').textContent,'12');
  now=36000;
  frame();
  assert.ok(card.classList.contains('late') && !card.classList.contains('urgent'));
  now=40000;
  frame();
  frame();
  assert.ok(card.classList.contains('urgent'));
  assert.deepEqual(cues,['ui_bell_confirm']);
  s.ticks=0;
  draw();
  assert.ok(!card.classList.contains('timed'),'a solo fight has no deadline');
  assert.ok(!card.classList.contains('urgent') && !card.classList.contains('late'));
});

test('nameplates carry life, guard, states, facing and affinity, and separate in fixed steps',async()=>{
  const {s,frame,draw,get}=await fight();
  s.slot=0;
  s.anchors=[300,200,16,0,0, 320,195,16,2,90, 310,190,16,1,0, 900,100,16,3,181];
  draw();
  const plates=new Map(get('nameplates').children.map(p=>[p.dataset.unit,p]));
  assert.equal(plates.size,4);
  const [states,life,guard,low]=plates.get(2).children;
  assert.deepEqual(states.children.map(i=>i.lastElementChild.textContent),['2','1']);
  assert.deepEqual([life.style['--life'],guard.style['--life'],guard.hidden],['20%','10%',false]);
  assert.ok(plates.get(2).classList.contains('wounded') && !plates.get(0).classList.contains('wounded'));
  assert.equal(low.lastElementChild.textContent,'Weak +40%');
  assert.equal(plates.get(3).children[3].lastElementChild.hidden,true);
  assert.equal(plates.get(3).style['--turn'],'180deg');
  // The nearest plate, lowest on screen, keeps its anchor.
  assert.equal(plates.get(0).style.transform,'translate(300px,200px)');
  assert.equal(plates.get(2).style.transform,'translate(320px,173px)');
  assert.equal(plates.get(1).style.transform,'translate(310px,146px)');
  assert.equal(plates.get(3).style.transform,'translate(900px,100px)');
  assert.equal(get('combat-floaters').children.length,0,'an anchor is never a caption');
  s.anchors=[300,200,16,0,0];
  frame();
  assert.equal(plates.get(2).hidden,true);
});

test('the forecast previews the exact remaining life on each recipient',async()=>{
  const {s,draw,get}=await fight();
  s.slot=0;
  s.hover=90;
  s.forecast=[6,0, 2,30,25,0,0,100,0,0, 3,20,0,0,0,100,60,0];
  s.anchors=[300,200,16,2,0, 500,200,16,3,0, 300,200,14,2,0];
  draw();
  const plate=id=>get('nameplates').children.find(p=>p.dataset.unit===id);
  assert.ok(plate(2).classList.contains('lethal') && plate(2).classList.contains('threatened'));
  assert.equal(plate(2).children[1].style['--left'],'0%');
  assert.ok(plate(3).classList.contains('threatened') && !plate(3).classList.contains('lethal'));
  assert.equal(plate(3).children[1].style['--left'],'60%');
  assert.equal(get('previews').children[0].style.transform,'translate(300px,166px)');
  s.hover=255;
  draw();
  assert.ok(!plate(2).classList.contains('threatened'));
});

test('AP and MP costs show once, a refill or another actor shows nothing',async()=>{
  const {s,draw,get}=await fight();
  const spent=()=>get('nameplates').children[0].children.filter(c=>c.className==='spent').map(c=>c.textContent);
  assert.deepEqual(spent(),[]);
  s.units[0][3]=4;
  draw();
  assert.deepEqual(spent(),['−2 AP']);
  s.units[0][3]=1;
  s.units[0][4]=2;
  draw();
  assert.deepEqual(spent(),['−3 AP −1 MP']);
  s.acting=2;
  draw();
  s.units[0][3]=6;
  s.units[0][4]=3;
  s.acting=0;
  draw();
  s.units[0][3]=6;
  draw();
  assert.deepEqual(spent(),['−3 AP −1 MP']);
});

test('damage numbers scale with the share of life and a backstab lands with a punch',async()=>{
  const {s,draw,get}=await fight();
  s.anchors=[100,100,0|(3<<8),5,0, 200,100,0|(3<<8),15,0, 300,100,2|(3<<8),40,0, 400,100,4,9,0];
  draw();
  const captions=get('combat-floaters').children;
  assert.deepEqual(captions.map(c=>c.className),['hit light','hit solid','hit heavy punch','support']);
  const scale=el=>+el.style.transform.match(/scale\(([\d.]+)\)/)[1];
  assert.ok(scale(captions[2])>1.5 && scale(captions[0])<1.25);
});

test('the placement banner counts pads and consent, and auto-place follows the order role',async()=>{
  const {s,draw,get,log,app}=await fight({phase:0,ready:2,mine:1});
  assert.match(get('prepare-count').textContent,/Pad 1\/6 · Ready 0\/1/);
  assert.equal(get('auto-place').textContent,'Auto-place');
  log.length=0;
  get('auto-place').click();
  // A Riftweaver stands far from the hostile pads, an Aegiswarden near them.
  const {pads}=s, taken=[70];
  assert.deepEqual(log,app.bestPad(pads,taken,1)===78?[]:[['deploy',app.bestPad(pads,taken,1)]]);
  assert.notEqual(app.bestPad(pads,taken,0),app.bestPad(pads,taken,1));
  assert.ok(!pads.slice(6).includes(app.bestPad(pads,taken,0)));
  assert.ok(!get('end-turn').classList.contains('urge'));
  s.units[0][11]=65;
  draw();
  assert.match(get('prepare-count').textContent,/Pad 2\/6/);
  assert.ok(get('end-turn').classList.contains('urge'),'Ready pulses after a move');
  s.ready=3;
  draw();
  assert.match(get('prepare-count').textContent,/Ready 1\/1/);
  s.phase=1;
  draw();
  assert.equal(get('auto-place').hidden,true);
  assert.ok(!get('end-turn').classList.contains('urge'));
});

test('all eight states have an icon, a stylesheet rule and duration text in five languages',async()=>{
  const {app,env}=await fight();
  const row=env.document.createElement('span');
  app.stateIcons(row,unit({flags:255,burn:3}),8);
  assert.equal(row.children.length,8);
  const symbols=read('static/js/templates/symbols.js'), css=read('static/css/timeline.css');
  row.children.forEach((icon,i)=>{
    assert.equal(icon.firstElementChild.firstElementChild.getAttribute('href'),'#state-'+i);
    assert.ok(symbols.includes('id="state-'+i+'"'));
    assert.ok(i===0 || css.includes('.'+icon.className.split(' ')[1]));
  });
  assert.equal(row.children[0].lastElementChild.textContent,'3');
  assert.equal(row.children[4].lastElementChild.textContent,'','Guarded has no turn limit');
  app.stateIcons(row,unit({flags:255}),4);
  assert.deepEqual([row.children.length,row.dataset.more],[4,'+4']);
  const keys=['ends_next_turn','next_refill','timeline','next','pad','auto_place','swap_hint','follow_on','follow_off','recenter','weak','resist','unpin'];
  const seen=new Map();
  for(const lang of ['en','fr','es','pt','ja']) {
    const text=readFileSync(new URL('../i18n/locales/'+lang+'.ftl',import.meta.url),'utf8');
    for(const key of keys) {
      const value=text.match(new RegExp('^fight_'+key+' = (.+)$','m'))?.[1];
      assert.ok(value,lang+' '+key);
      seen.set(key,(seen.get(key)??new Set()).add(value));
    }
  }
  assert.ok([...seen.values()].every(values=>values.size>=3));
});

test('twenty fights leave no plates, pins, captions or duplicate cards behind',async()=>{
  const {s,draw,get,cards}=await fight();
  for(let i=0;i<20;i++) {
    s.turn=1;
    s.anchors=[300,200,16,0,0];
    draw();
    cards()[1].firstElementChild.onclick({detail:1});
    assert.equal(cards().length,4);
    assert.equal(get('nameplates').children.length,4);
    s.turn=undefined;
    s.anchors=[];
    draw();
    assert.equal(get('nameplates').children.length+get('combat-floaters').children.length,0);
    assert.equal(get('fighter-card').hidden,true);
  }
});
