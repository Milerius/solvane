import test from 'node:test';
import assert from 'node:assert/strict';
import { setImmediate as flush } from 'node:timers/promises';
import { fixture, hero, catalog, css, html } from './test/fixture.mjs';

const c='characteristics', i='char-modal', j='quests-modal';
const storage=()=>{const data=new Map();return {
  getItem:key=>data.get(key) ?? null,setItem:(key,v)=>data.set(key,v),data
}};
const point=el=>[el.style.left,el.style.top].map(v=>parseInt(v,10));
const down=(target,id=3)=>({pointerId:id,clientX:211,clientY:182,target,button:0,preventDefault(){}});
function drag(get,id,x,y,finish='onpointerup') {
  const title=get(id+'-handle'), event=down(title);
  get(id).onpointerdown(event);
  title.onpointerdown(event);
  title.onpointermove({...event,clientX:211+x,clientY:182+y});
  title[finish](event);
}
async function windows(overrides={},initial=hero) {
  const store=storage();
  const env={innerWidth:1440,innerHeight:900,localStorage:store,...overrides};
  const page=await fixture(initial,2,catalog,undefined,env);
  page.get(i).close();
  return {...page,wm:page.hud.atelier,store:env.localStorage};
}
test('C, I and J can share the field and the front panel follows pointer and keyboard focus', async()=>{
  const {get,app,wm}=await windows();
  for(const id of [c,i,j]) {
    const panel=get(id);
    panel.showModal=()=>assert.fail('Opened a blocking dialog');
    wm.open(id);
    assert.ok(panel.open);
    assert.equal(panel.getAttribute('aria-modal'),'false');
    assert.ok(panel.classList.contains('front'));
  }
  assert.equal(app.blockingDialog(),undefined);
  assert.deepEqual([c,i,j].map(id=>point(get(id))),[[18,122],[986,75],[390,376]]);
  assert.ok(+get(j).style.zIndex>+get(i).style.zIndex);
  get(c).onpointerdown();
  assert.ok(+get(c).style.zIndex>+get(j).style.zIndex);
  get(i).onfocusin();
  assert.ok(+get(i).style.zIndex>+get(c).style.zIndex);
  wm.escape();
  assert.deepEqual([c,i,j].map(id=>get(id).open),[true,false,true]);
  wm.open(c);
  assert.deepEqual([c,i,j].map(id=>get(id).open),[false,false,true]);
  get(j+'-close').click();
  assert.equal(wm.escape(),false);
  await flush();
});
test('pointer capture, threshold, clamping, shade, pin and a 24 px grid survive reload and reset',async()=>{
  const {wm,get,store}=await windows();
  wm.open(c);
  drag(get,c,1,1);
  assert.equal(get(c+'-handle').captured,3);
  assert.deepEqual(point(get(c)),[18,122]);
  drag(get,c,250,-50,'onlostpointercapture');
  assert.deepEqual(point(get(c)),[268,72]);
  get(c+'-pin').click();
  drag(get,c,111,21);
  assert.deepEqual(point(get(c)),[268,72]);
  wm.open(j);
  assert.ok(+get(c).style.zIndex>+get(j).style.zIndex);
  get('layout-edit').click();
  assert.equal(get('layout-guide').hidden,false);
  drag(get,c,91,20);
  assert.deepEqual(point(get(c)),[360,96]);
  assert.ok(wm.escape());
  assert.equal(get('layout-guide').hidden,true);
  assert.ok(get(c).open);
  get(c+'-shade').click();
  assert.equal(get(c).dataset.shaded,'true');
  assert.deepEqual(point(get(c)),[360,96]);
  const persisted=JSON.parse(store.getItem('solvane.atelier.1.orelia.7'));
  assert.ok(persisted[c].pinned && persisted[c].shaded && persisted[c].open);
  wm.enter();
  assert.equal(get(c+'-pin').getAttribute('aria-pressed'),'true');
  assert.equal(get(c+'-shade').getAttribute('aria-expanded'),'false');
  assert.deepEqual(point(get(c)),[360,96]);
  get('layout-reset').click();
  assert.equal(get(c).dataset.shaded,'false');
  assert.equal(get(c+'-pin').getAttribute('aria-pressed'),'false');
  assert.deepEqual(point(get(c)),[18,122]);
  drag(get,c,5000,3000,'onpointercancel');
  assert.deepEqual(point(get(c)),[1072,120]);
  drag(get,c,-4000,-4000);
  assert.deepEqual(point(get(c)),[12,12]);
});
test('handles ignore button drags and secondary pointers, support arrows, and keep the bottom console clear',async()=>{
  const {get,wm}=await windows({innerWidth:1280,innerHeight:800});
  for(const [id,width,height] of [[c,356,654],[i,436,701],[j,580,400]]) {
    wm.open(id);
    const target=get(id+'-handle'), position=point(get(id));
    const scale=+get('atelier').style['--ui-scale'];
    assert.ok(position[0]+width*scale<=1280 && position[1]+height*scale<=686);
    target.onpointerdown(down(get(id+'-close')));
    target.onpointerdown({...down(target),isPrimary:false});
    assert.equal(target.captured,undefined);
    assert.ok(position[0]>=6 && position[1]>=6);
  }
  get('layout-edit').click();
  const target=get(j+'-handle'), [x]=point(get(j));
  target.onkeydown({target,key:'ArrowRight',preventDefault(){},stopPropagation(){}});
  assert.equal(point(get(j))[0],Math.round(x/24)*24+24);
  assert.match(css,/background-size:24px 24px/);
  assert.match(css,/#chat-tabs\{gap:7px;display:grid;grid-template-columns:repeat\(3,minmax\(max-content,1fr\)\)/);
  assert.match(css,/minmax\(245px,1fr\)/);
  assert.ok(html.includes('id="chat-tabs"'));
  await flush();
});
test('bad storage, private browsing and hero changes preserve accessible defaults',async()=>{
  const store=storage(), key='solvane.atelier.1.orelia.7';
  store.setItem(key,'oops');
  const {get,wm,state}=await windows({localStorage:store});
  wm.open(c);
  store.setItem(key,JSON.stringify({[c]:{open:true,anchor:[999,-999]},[j]:{anchor:[null,4]}}));
  wm.enter();
  assert.deepEqual(point(get(c)),[1078,68]);
  assert.deepEqual(point(get(j)),[390,376]);
  state.character={...hero,char_id:8};
  wm.enter();
  assert.ok(!get(c).open);
  store.setItem=store.getItem=()=>{throw Error('disabled')};
  wm.enter();
  wm.open(c);
  drag(get,c,120,-44);
  assert.deepEqual(point(get(c)),[138,78]);
  assert.ok(wm.escape());
});
test('combat suspension preserves open, shaded and pinned states, never consumes a terminal result',async()=>{
  const {wm,get,env}=await windows();
  wm.open(c);wm.open(j);
  get(j+'-pin').click();
  get(c+'-shade').click();
  get('layout-edit').click();
  env.document.body.classList.toggle('combat',true);
  wm.suspend(true);
  assert.equal(get('atelier').hidden,true);
  assert.equal(get('layout-guide').hidden,true);
  wm.open(i);
  assert.equal(get(i).open,false);
  assert.equal(wm.escape(),false);
  env.document.body.classList.toggle('combat',false);
  get('combat-result').hidden=false;
  assert.equal(wm.escape(),false);
  get('combat-result').hidden=true;
  wm.suspend(false);
  assert.ok(!get('atelier').hidden && get(j).open && get(c).open);
  assert.equal(get(j+'-pin').getAttribute('aria-pressed'),'true');
  assert.equal(get(c).dataset.shaded,'true');
  wm.escape();
  assert.equal(get(j).open,false);
});
test('all four allocation buttons issue a single bounded writer call, never a loop',async()=>{
  for(const [n,balance,points] of [[0,18,1],[1,18,5],[2,18,10],[3,18,18],[1,2,2],[2,4,4]]) {
    const initial=structuredClone(hero);
    initial.allocated_stats.unspent_points=balance;
    const {wm,get,state,replies,calls}=await windows({},initial);
    wm.open(c);
    assert.deepEqual(get('character-stats').children.map(button=>button.textContent),['+1','+5','+10','Max']);
    const after=structuredClone(initial);
    after.allocated_stats.unspent_points-=points;
    after.allocated_stats.vitality+=points;
    after.stats.max_hp+=5*points;
    replies.push({character:after});
    const buttons=get('character-stats').children;
    const pending=buttons[n].click();
    buttons[0].click();
    await pending;
    const requests=calls.filter(call=>call.url==='/api/character/stats');
    assert.deepEqual(requests,[{url:'/api/character/stats',method:'POST',auth:'Bearer test',
      body:{char_id:hero.char_id,stat:'vitality',points}}]);
    assert.equal(state.character.stats.max_hp,after.stats.max_hp);
    assert.equal(+get('remaining').textContent,balance-points);
    assert.equal(get('stat-vitals').children.length,4);
    assert.equal(get('masteries').querySelectorAll('.dual-meter').length,8);
  }
});
test('stat limits and class restrictions clamp Max, sources reconcile and presets never write',async()=>{
  const h=structuredClone(hero);
  h.stats.initiative=42+19*3;
  h.allocated_stats={...h.allocated_stats,lock:20,solar:48,unspent_points:15};
  h.stat_bonuses={max_hp:8};
  const {wm,get,app,calls}=await windows({},h);
  wm.open(c);
  assert.equal(app.allowance(h,1),1);
  assert.equal(app.allowance(h,2),0);
  assert.equal(app.allowance(h,4),2);
  assert.equal(app.allowance(h,5),0);
  assert.deepEqual(app.breakdown(h,'max_hp'),[149,15,0,8,172]);
  assert.match(get('stat-parts').textContent,/Base149\+Gear15\+Set0\+Charm8=Total172/);
  const tabs=get('stat-tabs').children;
  tabs[1].click();
  assert.equal(get('sources').hidden,false);
  assert.match(get('sources').textContent,/StatBaseGearSetCharmTotal/);
  tabs[2].click();
  get('presets').children[2].click();
  assert.match(get('stat-vitals').textContent,/222/);
  tabs[0].click();
  assert.match(get('stat-vitals').textContent,/172/);
  assert.equal(calls.filter(call=>call.url.includes('/stats')).length,0);
});
test('Adventure Codex chapter counters, active dossier and pin limits stay in sync with the HUD',async()=>{
  const initial=structuredClone(hero);
  initial.milestones['quest_done:Q0.1']=1;
  const {wm,get,hud,state}=await windows({},initial);
  wm.open(j);
  const tree=get('quest-list'), tracker=get('objectives'),page=get('chapter');
  assert.equal(tree.children.length,5);
  assert.deepEqual(tree.children.map(row=>row.firstElementChild.textContent.replace(/\d+\/\d+$/,'')),
    ['Main Story','Dawnbreak Isle','Valdoria Mainland','Side Quests','Completed']);
  assert.ok(tree.children[0].firstElementChild.textContent.startsWith('Main Story1/'));
  assert.ok(page.textContent.includes('Threads of the Morning'));
  assert.ok(page.querySelector('.npc') && page.querySelectorAll('.wax').length>=2);
  const pin=id=>{
    tree.querySelectorAll('button').find(b=>b.dataset.quest===id).click();
    page.querySelector('.byline').lastElementChild.click();
  };
  get('quest-toggle').click();
  assert.equal(tracker.hidden,true);
  pin('Q0.S1');pin('Q0.S2');
  assert.equal(tracker.hidden,false);
  assert.equal(get('quest-count').textContent,'3/3');
  pin('Q0.S3');
  assert.equal(tracker.children.length,3);
  assert.match(get('atelier-toast').textContent,/Unpin/);
  tracker.children[1].children[1].click();
  assert.ok(page.textContent.includes('Wind in the Wheat'));
  tracker.children[1].firstElementChild.click();
  assert.equal(page.querySelector('.byline').lastElementChild.getAttribute('aria-pressed'),'false');
  assert.equal(get('quest-count').textContent,'2/3');
  hud.enter();
  assert.equal(get('quest-count').textContent,'2/3');
  state.character.milestones['quest_done:Q0.S2']=1;
  hud.render();
  assert.equal(get('quest-count').textContent,'1/3');
  tracker.firstElementChild.firstElementChild.click();
  hud.render();
  assert.equal(get('quest-count').textContent,'0/3');
  assert.ok(tracker.textContent.includes('Adventure Codex'));
});
test('Locate uses the mapped stand, walking is explicit and stale intents cannot cross zones',async()=>{
  const {get,hud,game,wm,calls}=await windows();
  const walks=[],locations=[];
  hud.atlas.locateQuest=goal=>locations.push(goal);
  game.walk_to_world=(x,z)=>{walks.push([x,z]);return true};
  wm.open(j);
  const [locate,walk]=get('chapter').querySelector('.route').children;
  await locate.click();
  assert.equal(locations.length,1);
  assert.equal(walks.length,0);
  await walk.click();
  await get('objectives').firstElementChild.lastElementChild.click();
  const [{x,z}]=locations;
  assert.deepEqual(walks,[[x,z],[x,z]]);
  const next=walk.click();
  game.space=()=>0;
  await next;
  await flush();
  assert.equal(walks.length,2);
  assert.ok(!calls.some(call=>call.method==='POST'));
});
test('Locate label on slate exceeds the required 7 to 1 contrast ratio',()=>{
  const [,ink,fill]=css.match(/#atelier #chapter \.route button\.locate\{color:#([\da-f]{6});background:#([\da-f]{6})/);
  const luminance=hex=>hex.match(/../g).reduce((sum,value,i)=>{
    const channel=parseInt(value,16)/255;
    const linear=channel<=.04045?channel/12.92:((channel+.055)/1.055)**2.4;
    return sum+linear*[.2126,.7152,.0722][i];
  },0);
  assert.ok((luminance(ink)+.05)/(luminance(fill)+.05)>=7);
});

test('all five locales have complete shared captions and switching language preserves the windows',async()=>{
  const {app,hud,get,wm,env}=await windows();
  for(const [key,row] of Object.entries(app.atelierCopy)) {
    assert.equal(row.length,5,key);
    assert.ok(row.every(c=>c.trim()),key);
    const placeholders=text=>text.match(/\{[a-z]+\}/g)?.sort() ?? [];
    for(const text of row) assert.deepEqual(placeholders(text),placeholders(row[0]),key);
  }
  for(const id of [c,i,j]) wm.open(id);
  for(const [index,lang] of ['en','fr','es','pt','ja'].entries()) {
    get('language').value=lang;
    app.localizeAtelier();
    hud.render();
    for(const field of env.document.querySelectorAll('[data-caption]')) {
      assert.equal(field.textContent,app.ui(field.dataset.caption));
      assert.ok(field.textContent);
    }
    assert.ok([c,i,j].every(id=>get(id).open));
    assert.equal(get(c+'-title').textContent,app.atelierCopy.sheet[index]);
    assert.equal(get('character-stats').lastElementChild.textContent,app.atelierCopy.max[index]);
    assert.equal(get('bag-search').placeholder,app.atelierCopy.searchBag[index]);
    assert.ok(get('quest-list').textContent.includes(app.atelierCopy.mainStory[index]));
    assert.equal(get('identity-title').textContent,app.atelierCopy.linked[index]);
    assert.equal(get('privy-passkey').textContent,app.atelierCopy.passkey[index]);
    assert.ok(get('current-password').parentElement.children.includes(get('current-password')));
  }
  await flush();
});
