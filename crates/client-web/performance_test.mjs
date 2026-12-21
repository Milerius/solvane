import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readdirSync } from 'node:fs';
import { setImmediate as flush } from 'node:timers/promises';
import { fixture, hero, read } from './test/fixture.mjs';
import { spells } from './test/kit.mjs';

test('all versioned module and asset URLs match the entry point',()=>{
  const entry=read('index.html');
  const version=entry.match(/js\/main\.js\?v=(\d+)/)?.[1];
  assert.ok(version);
  const files=readdirSync(new URL('./static/',import.meta.url),{recursive:true})
    .filter(name=>/\.(js|css|html)$/.test(name)).map(name=>'static/'+name);
  for(const name of ['index.html',...files]) {
    for(const [,value] of read(name).matchAll(/\?v=(\d+)/g)) assert.equal(value,version,name);
  }
});

// Count DOM operations, not wall time. Every frame runs the same production
// callbacks and receives the same data until the explicit change at the end.
function observe(document) {
  const calls={lookups:0,selectors:0,text:0,attributes:0,styles:0,properties:0};
  function count(obj,key,group) {
    const original=obj[key];
    obj[key]=function(...args) { calls[group]++; return original.apply(this,args); };
  }
  count(document,'getElementById','lookups');
  count(document,'querySelector','selectors');
  count(document,'querySelectorAll','selectors');
  for(const el of document.body.descendants()) {
    count(el,'querySelectorAll','selectors');
    count(el,'setAttribute','attributes');
    count(el,'replaceChildren','text');
    for(const key of ['hidden','inert','className']) {
      let value=el[key];
      Object.defineProperty(el,key,{get:()=>value,set(next){calls.properties++;value=next;}});
    }
    for(const key of ['style','dataset']) {
      el[key]=new Proxy(el[key],{set(target,k,value){
        calls[key==='style'?'styles':'attributes']++;
        target[k]=value;
        return true;
      }});
    }
  }
  return calls;
}

test('stationary world frames leave the mounted HUD and glyphs untouched',async t=>{
  const {app,hud,game,get,env}=await fixture(hero,2);
  get('char-modal').close();
  const player=get('player'),glyphs=get('island-glyphs');
  player.setAttribute('transform','translate(840 740) rotate(45)');
  let x=100;
  Object.assign(game,{story_near:()=>false,combat_revision:()=>1,combat_stats:()=>[1,0],
    island_glyphs:()=>[0,x,80],region:()=>0});
  const combat=app.combatHud(game,()=>{},hud,{combat(){}});
  function frame(time) {
    hud.story.frame();
    hud.atlas.frame(time);
    hud.deck.frame(time);
    hud.glyphs();
    combat();
  }
  frame(10);
  await flush();
  frame(200);
  const old=glyphs.firstElementChild.style.transform;
  const calls=observe(env.document);
  for(let i=1;i<=60;i++) frame(200+i*16);
  t.diagnostic(JSON.stringify(calls));
  assert.equal(Object.values(calls).reduce((a,b)=>a+b),0);
  x++;
  player.setAttribute('transform','translate(850 740) rotate(90)');
  frame(1200);
  assert.notEqual(glyphs.firstElementChild.style.transform,old);
  assert.match(get('radar-hero').getAttribute('transform'),/rotate\(90\)/);
});

test('unchanged combat floaters and cards skip DOM writes and still react to changes',async t=>{
  const {app,env,get,game}=await fixture();
  const layer=get('combat-floaters'), card=get('spells').children[0];
  layer.append(env.document.createElement('b'));
  let x=120,cooldown=1;
  game.combat_floaters=()=>[x,150,0,10,40];
  const draw=()=>{
    app.paintSpell(card,0,spells[0],{casts:0,cooldown});
    app.floaters(game,layer,['']);
  };
  draw();
  const old=layer.firstElementChild.style.transform;
  const calls=observe(env.document);
  for(let i=0;i<60;i++) draw();
  t.diagnostic(JSON.stringify(calls));
  assert.equal(Object.values(calls).reduce((a,b)=>a+b),0);
  x++;
  cooldown=2;
  draw();
  assert.notEqual(layer.firstElementChild.style.transform,old);
  assert.equal(card.lastElementChild.textContent,'2');
});

test('cached IDs handle misses and elements replaced in a mounted panel',async()=>{
  const {app,env}=await fixture();
  const doc=env.document, find=doc.getElementById;
  let current=null, lookups=0;
  doc.getElementById=id=>{
    if(id!=='dynamic') return find(id);
    lookups++;
    return current;
  };
  assert.equal(app.get('dynamic'),null);
  current=doc.createElement('span');
  assert.equal(app.get('dynamic'),current);
  assert.equal(app.get('dynamic'),current);
  current.isConnected=false;
  current=doc.createElement('span');
  assert.equal(app.get('dynamic'),current);
  assert.equal(lookups,3);
});

test('combat refreshes retain unchanged initiative, actions, gauges and status nodes',async t=>{
  const {app,env,game,hud,get}=await fixture();
  let rev=1;
  const unit=[130,172,0,6,3,6,6,1,...Array(13).fill(0),2,16,1,0,7];
  Object.assign(game,{
    formation:()=>[300,0,0,0,0,0,1,0,0],
    combat_stats:()=>[2,0,1,1,255,0,1,0,0,0,0,0],
    combat_unit:()=>unit,combat_spell:()=>[2,0,1,3,0,25,0,0,0,0,0],
    combat_name:()=>hero.name,combat_revision:()=>rev,
    combat_hover:()=>255,combat_floaters:()=>[]
  });
  const frame=app.combatHud(game,()=>get('char-modal').close(),hud,{combat(){}});
  frame();
  await flush();
  const line=get('initiative'), actor=line.firstElementChild, status=get('unit-status0');
  const dial=get('facing-compass'), before=status.textContent;
  const calls=observe(env.document);
  for(let i=0;i<60;i++) {
    rev++;
    frame();
  }
  t.diagnostic(JSON.stringify(calls));
  assert.equal(Object.values(calls).reduce((a,b)=>a+b),0);
  assert.equal(line.firstElementChild,actor);
  unit[0]=100;
  unit[21]=1;
  unit[22]=2;
  rev++;
  frame();
  assert.match(actor.title,/100\/172/);
  assert.notEqual(status.textContent,before);
  assert.equal(dial.children[1].getAttribute('aria-pressed'),'true');
});
