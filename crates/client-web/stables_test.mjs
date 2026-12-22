import test from 'node:test';
import assert from 'node:assert/strict';
import { setImmediate as flush } from 'node:timers/promises';
import { catalog, css, fixture, hero, read } from './test/fixture.mjs';
import { items, mountItems } from './test/gear.mjs';

const keys=['sun_strider','reef_skimmer','sky_drake'];
const stock=mountItems.map((item,i)=>({...item,id:keys[i],piece_index:i+1}));
const worn=Array(12).fill(null);
const rider={...hero,version:4,level:3,worn,slots:worn,equipment_items:worn,mount_stalls:[true,false,false],
  inventory:{sun_strider:1},stats:{...hero.stats,resist:[0,0,0,0]}};
const saddled=(key,stalls=[true,true,true])=>{
  const slots=worn.with(11,key);
  return {...rider,worn:slots,slots,equipment_items:slots,mount_stalls:stalls};
};
async function open(character=rider,space=0) {
  const f=await fixture(character,space,{...catalog,items:[...items,...stock]});
  const intents={toggles:0};
  let mount=0, time=0;
  Object.assign(f.game,{mounted:()=>mount,toggle_mount:()=>intents.toggles++});
  const card=i=>f.get('stable-list').children[i];
  const action=(i,name)=>[...card(i).descendants()].find(el=>el.dataset.action===name);
  // The world loop redraws the drawer at most every 150 ms.
  const tick=()=>f.hud.stables.frame(time+=200);
  return {...f,intents,card,action,tick,ride:kind=>{mount=kind;tick()}};
}
const press=(f,event={})=>{
  const e={code:'KeyH',key:'h',prevented:false,preventDefault(){this.prevented=true},stopImmediatePropagation(){},...event};
  return [f.hud.stables.key(e),e.prevented];
};

test('slot 11 opens three stalls with bonuses, stats and a clear lock',async()=>{
  const f=await open(), {get,card,action}=f;
  assert.equal(get('stables').hidden,true);
  const socket=get('gear-slots').children.map(row=>row.firstElementChild).find(b=>b.dataset.slot===11);
  assert.equal(socket.disabled,false);
  socket.onclick();
  assert.equal(get('stables').hidden,false);
  assert.equal(get('stables-toggle').getAttribute('aria-expanded'),'true');
  assert.deepEqual(get('stable-list').children.map(el=>el.dataset.mount),keys);
  assert.deepEqual(get('stable-list').children.map(el=>el.dataset.rarity),stock.map(item=>item.rarity));
  for(const [i,copy] of ['+40%','+45%','+55%'].entries()) assert.ok(card(i).textContent.includes(copy));
  assert.match(card(2).textContent,/\+90 Vitality\+25 Speed\+20 Mastery/);
  assert.equal(action(0,'stables_equip').disabled,false);
  assert.equal(action(1,'stables_equip').disabled,true);
  assert.match(card(1).textContent,/A Boatful of Stars/);
  assert.match(card(2).textContent,/Act I finale/);
  assert.equal(action(2,'stables_preview').disabled,false,'locked mounts can still be previewed');
  get('stables-close').onclick();
  assert.equal(get('stables').hidden,true);
});

test('equip commits slot 11 and the first saddling needs only an open stall',async()=>{
  const f=await open({...rider,inventory:{},mount_stalls:[true,true,false]});
  f.hud.stables.show(true);
  f.replies.push({character:saddled('reef_skimmer',[true,true,false])});
  f.action(1,'stables_equip').onclick();
  await flush();
  const {url,body}=f.calls.at(-1);
  assert.match(url,/equip$/);
  assert.deepEqual([body.slot,body.item_id],[11,'reef_skimmer']);
  await flush();
  assert.equal(f.state.character.worn[11],'reef_skimmer','the server reply becomes the live build');
  f.tick();
  assert.ok(f.action(1,'stables_unequip') && f.action(1,'mount_ride'));
  assert.ok(f.action(0,'stables_equip'),'switch to another stall');
});

test('locked stalls send no request',async()=>{
  const f=await open({...rider,inventory:{}});
  f.hud.stables.show(true);
  f.action(2,'stables_equip').onclick();
  await flush();
  assert.ok(!f.calls.some(({url})=>url.includes('equip')));
});

test('[H] and the pill send one intent, and lead to the Stables when slot 11 is empty',async()=>{
  const f=await open(saddled('sun_strider'));
  const {get,intents}=f, pill=get('mount-toggle');
  assert.deepEqual(press(f),[true,true]);
  assert.equal(intents.toggles,1);
  press(f,{repeat:true});
  assert.equal(intents.toggles,1,'a held key is one toggle');
  for(const mod of ['ctrlKey','altKey','metaKey']) assert.deepEqual(press(f,{[mod]:true}),[false,false]);
  assert.deepEqual(press(f,{code:'KeyG',key:'g'}),[false,false]);
  pill.onclick();
  assert.equal(intents.toggles,2);
  // Only the server changes the state the pill shows.
  assert.equal(pill.getAttribute('aria-pressed'),'false');
  f.ride(1);
  assert.equal(pill.getAttribute('aria-pressed'),'true');
  assert.equal(pill.lastElementChild.textContent,'Dismount');
  f.ride(0);
  assert.equal(pill.getAttribute('aria-pressed'),'false');

  const empty=await open();
  press(empty);
  assert.equal(empty.intents.toggles,0);
  assert.equal(empty.get('stables').hidden,false);
});

test('the window key handler routes H outside text fields and never in combat',async()=>{
  const f=await open(saddled('sun_strider'));
  f.app.worldKeys(f.game,{},()=>{},()=>{},()=>{},f.hud);
  const type=target=>f.env.window.onkeydown({code:'KeyH',key:'h',target:{matches:()=>target},preventDefault(){},stopImmediatePropagation(){}});
  f.env.document.activeElement={matches:()=>false};
  type(true);
  assert.equal(f.intents.toggles,0,'typing in chat');
  type(false);
  assert.equal(f.intents.toggles,1);
  f.env.document.body.classList.toggle('combat',true);
  f.game.combat_stats=()=>[];
  type(false);
  assert.equal(f.intents.toggles,1,'combat keeps the key');
});

test('preview is local, exclusive and ends with the drawer',async()=>{
  const f=await open();
  f.hud.stables.show(true);
  const look=i=>f.action(i,'stables_preview');
  look(2).onclick();
  assert.equal(look(2).getAttribute('aria-pressed'),'true');
  look(1).onclick();
  assert.deepEqual([1,2].map(i=>look(i).getAttribute('aria-pressed')),['true','false']);
  f.get('stables-close').onclick();
  f.hud.stables.show(true);
  assert.equal(look(1).getAttribute('aria-pressed'),'false');
  assert.equal(f.intents.toggles,0,'no intent leaves the client');
  f.ride(1);
  assert.equal(look(2).disabled,true,'a rider already shows a live mount');
  const shrine=await open(rider,1);
  shrine.hud.stables.show(true);
  assert.equal(shrine.action(0,'stables_preview').disabled,true);
});

test('all five locales name every mount string without a dash',()=>{
  const wanted=[...read('static/js/ui/stables.js').matchAll(/'((?:stables|mount)_[a-z]+)'/g)].map(m=>m[1]);
  const full=[...new Set([...wanted,...keys.map(k=>'mount_'+k),'stables_locked_reef_skimmer','stables_locked_sky_drake',
    'stables_vitality','stables_initiative','stables_mastery','stables_title','stables_hint','mount_toggle','equip_mount'])];
  for(const locale of ['en','fr','es','pt','ja']) {
    const copy=new Map([...read('../i18n/locales/'+locale+'.ftl').matchAll(/^(\w+) = (.+)$/gm)].map(m=>[m[1],m[2]]));
    for(const key of full.filter(k=>k!=='stables_locked_')) {
      assert.ok(copy.get(key),locale+' '+key);
      assert.doesNotMatch(copy.get(key),/[\u2013\u2014]/);
    }
  }
  assert.match(css,/#mount-toggle\[aria-pressed=true\]/);
});
