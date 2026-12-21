import test from 'node:test';
import assert from 'node:assert/strict';
import { setImmediate as flush } from 'node:timers/promises';
import { fixture, hero, catalog, read } from './test/fixture.mjs';
import { spells, kitBook, ids } from './test/kit.mjs';

const all=order=>spells.filter(s=>s.order===order);
function character(order) {
  const slots=all(order).slice(0,10).map(s=>s.id);
  return {...hero,level:18,appearance_bytes:[order,...hero.appearance_bytes.slice(1)],
    deck:{slots,passive_id:0},stats:{...hero.stats,damage_pct:0,gale_pct:58}};
}
async function workshop(order=0,overrides={}) {
  const f=await fixture(character(order),0,catalog,kitBook,overrides);
  const {app,env,game,get,hud}=f;
  get('char-modal').close();
  app.worldWindows(game,app.worldOverlays(game,hud,{close(){}}),assert.fail,hud);
  const press=code=>env.window.onkeydown({code,key:code,target:env.document.body,preventDefault(){},stopImmediatePropagation(){}});
  press('KeyK');
  await flush();
  const pick=id=>get('spell-cards').children.find(b=>+b.dataset.spell===id);
  return {...f,press,pick};
}
const byId=id=>spells.find(s=>s.id===id);

test('opening K before the spell catalog arrives cannot inspect or save an absent kit',async()=>{
  let release;
  const pending=new Promise(done=>{release=done;});
  const {get,hud,calls}=await fixture(character(0),0,catalog,pending);
  const rendering=hud.deck();
  assert.equal(get('spell-cards').inert,true);
  assert.equal(get('spells-modal').getAttribute('aria-busy'),'true');
  assert.deepEqual(calls.filter(c=>c.url==='/api/spells').map(c=>c.auth),[undefined]);
  for(const id of ['deck-burst','deck-undo','show-kit','test-pillar','mastery-reset']) get(id).click();
  assert.equal(calls.some(c=>c.method==='POST'),false);
  release(kitBook);
  await rendering;
  assert.equal(get('spell-cards').inert,false);
  assert.equal(get('spells-modal').getAttribute('aria-busy'),'false');
  assert.equal(get('range-grid').children.length,49);
});

test('six Order identities, role pentagons and passive partners cover all 72 catalog actives',async()=>{
  const {get,app,press,calls,hud}=await workshop();
  for(const order of ids) {
    const menu=get('book-compare');
    menu.value=String(order);
    menu.onchange();
    const profile=app.profiles[order];
    hud.render();
    assert.equal(get('book-crest').querySelector('use').getAttribute('href'),'#sigil-'+order);
    assert.equal(get('hero-crest').querySelector('use').getAttribute('href'),'#sigil-0');
    assert.equal(get('book-order').textContent,profile.name);
    assert.equal(get('role-radar').querySelectorAll('polygon').length,6);
    assert.equal(get('role-radar').querySelectorAll('text').length,5);
    assert.deepEqual(get('role-radar').querySelectorAll('text').map(t=>+t.textContent.slice(-1)),profile.ratings);
    assert.equal(get('combo-matrix').children.length,5);
    assert.equal(get('order-routes').querySelectorAll('button').length,4);
    assert.equal(get('spell-cards').querySelectorAll('.way-entry').length,12);
    assert.equal(get('spell-cards').querySelectorAll('.passive-badge').length,2);
    assert.ok(profile.partners.every(id=>byId(id).order===order));
    assert.deepEqual(get('spells').children.map(b=>+b.dataset.spell),character(0).deck.slots);
  }
  assert.equal(calls.some(c=>c.method==='POST'),false);
  press('KeyK');
  for(const id of ['book-mastery','spells-modal','spell-anatomy']) assert.equal(get(id).open,false);
});

test('each of 324 Order, level and preset combinations keeps an earned, distinct, valid kit',async()=>{
  const {app}=await workshop();
  const omissions=[
    [[42,43],[35,43],[36,38]],[[54,55],[47,55],[46,50]],[[66,67],[59,63],[60,61]],
    [[78,79],[73,79],[72,76]],[[90,91],[87,91],[86,90]],[[102,103],[95,103],[97,98]]
  ];
  for(const [i,order] of ids.entries()) {
    const kit=all(order);
    for(let level=1;level<=18;level++) for(let p=0;p<3;p++) {
      const deck=app.presetDeck(kit,level,p);
      const learned=kit.filter(s=>s.unlock_level<=level);
      const picked=new Set(deck.slots.filter(id=>id!==255));
      assert.equal(picked.size,Math.min(10,learned.length));
      assert.equal(app.deckValid(kit,level,deck),true,[i,level,p].join(' · '));
      if(level===18) assert.deepEqual(kit.map(s=>s.id).filter(id=>!picked.has(id)),omissions[i][p]);
    }
  }
  const kit=all(0),invalid=[33,34,35,36,37,38,39,40,41,42];
  for(const slot of [42,44,255,41]) assert.equal(app.deckValid(kit,18,{slots:[slot,...invalid.slice(1)]}),false);
  assert.equal(app.deckValid(kit,18,{...app.presetDeck(kit,18,0),passive_id:130}),false);
});

test('every 7x7 grid respects range, shape, corner steps, clipping, pillar and far edge',async()=>{
  const {app}=await workshop();
  const sizes={Single:1,Cross1:5,Circle2:13,Ring1:8,Line3:3,Cone3:9};
  const counts={};
  let candidates=0;
  for(const s of spells) {
    counts[s.area]=(counts[s.area] ?? 0)+1;
    const grid=app.gridCells(s,false,false);
    assert.equal(grid.area.length,sizes[s.area],s.name);
    if(s.area==='Ring1') assert.ok(!grid.area.some(([x,y])=>x===grid.target[0] && y===grid.target[1]));
    for(const far of s.max_range>3?[false,true]:[false]) for(const wall of [false,true]) {
      const {cells,options,area,visible}=app.gridCells(s,far,wall);
      assert.equal(cells.length,49);
      assert.ok(options.length);
      assert.ok(visible<=area.length);
      candidates+=options.length;
      for(const [x,y] of options) {
        const d=Math.abs(x)+Math.abs(y);
        assert.ok(d>=s.min_range && d<=s.max_range);
        if(s.aim==='Linear') assert.ok(!x || !y);
        if(s.aim==='Diagonal') assert.ok(x && Math.abs(x)===Math.abs(y));
        if(wall) assert.ok(x!==1 || y!==0);
      }
    }
  }
  assert.deepEqual(counts,{Single:43,Cross1:10,Circle2:6,Ring1:5,Line3:5,Cone3:3});
  assert.equal(candidates,4908);
  assert.equal(app.clearRay([0,0],[2,2],true),true);
  assert.equal(app.clearRay([0,0],[2,0],true),false);
  assert.equal(app.canAim(byId(32),[2,0],true),false);
});

test('mastery, explicit spend and facing floor independently and never invent a reaction',async()=>{
  const {app:{previewPower,readProgram},get,pick}=await workshop(1);
  assert.ok(spells.every(s=>readProgram(s).length===s.effects.length));
  const spell=byId(53),d=(marks,facing=0)=>previewPower(spell,{mastery:58,marks,facing}).hit;
  assert.equal(d([]),48);
  assert.equal(d(['Rooted']),48);
  assert.equal(d(['Wet']),60);
  assert.equal(d(['Wet','Burned']),72);
  assert.equal(d(['Wet','Burned'],25),90);
  assert.equal(d(['Wet'],10),66);
  assert.equal(previewPower({...spell,effects:['Damage(24)']},{mastery:58,facing:25}).hit,46);
  assert.equal(previewPower({...spell,effects:['Damage(24)','Unrecognized()']},{mastery:58}),undefined);
  assert.equal(previewPower(byId(33),{mastery:59}).aid[0].value,25);
  assert.equal(previewPower(byId(35),{mastery:150,marks:['Weakened']}).aid[0].value,12);
  pick(53).click();
  assert.equal(get('range-grid').children.length,49);
  assert.match(get('power-value').textContent,/31 → 48 damage/);
  get('mark-options').children.forEach(b=>b.click());
  const facing=get('aim-facing');
  facing.value='25';
  facing.onchange();
  assert.match(get('power-value').textContent,/31 → 48 → 72 → 90/);
  get('mastery-range').value='0';
  get('mastery-range').oninput();
  assert.equal(get('mastery-value').textContent,'0%');
  get('mastery-reset').click();
  assert.equal(get('mastery-value').textContent,'58%');
  get('anatomy-ops').querySelector('button').click();
  assert.equal(get('state-popup').hidden,false);
  assert.ok(get('state-links').children.length>=2);
  get('state-close').click();
  assert.equal(get('state-popup').hidden,true);
  get('test-pillar').click();
  assert.equal(get('range-grid').querySelectorAll('.barrier').length,1);
  get('far-edge').click();
  assert.ok(get('range-grid').children[21].classList.contains('caster'));
});

test('a preset takes one confirmed write, preserves the passive, and supports undo and local drafts',async()=>{
  const {app,state,get,calls,replies}=await workshop();
  const before=state.character.deck;
  const firstSlot=get('deck-slots').firstElementChild;
  before.passive_id=128;
  const burst=app.presetDeck(all(0),18,1,128);
  const writes=()=>calls.filter(c=>c.method==='POST');
  get('deck-burst').click();
  assert.equal(writes().length,0);
  assert.equal(get('deck-slots').firstElementChild,firstSlot);
  assert.deepEqual(get('deck-slots').children.map(b=>+b.dataset.spell),burst.slots);
  assert.deepEqual(get('spells').children.map(b=>+b.dataset.spell),before.slots);
  replies.push({character:{...state.character,deck:burst}});
  await get('deck-burst').click();
  assert.deepEqual(writes()[0].body,{character_id:7,...burst});
  assert.deepEqual(state.character.deck,burst);
  replies.push({character:{...state.character,deck:before}});
  await get('deck-undo').click();
  assert.deepEqual(state.character.deck,before);
  get('book-level').value='1';
  get('book-level').onchange();
  get('deck-guardian').click();
  await get('deck-guardian').click();
  assert.equal(writes().length,2);
  assert.equal(get('deck-slots').children.filter(b=>+b.dataset.spell===255).length,7);
  assert.deepEqual(state.character.deck,before);
});

test('drag and keyboard swap only valid kit spells and discard input from outside the deck',async()=>{
  const {app,hud,get,pick,state,press,replies,calls}=await workshop();
  let slots=get('deck-slots').children;
  const event={preventDefault(){},dataTransfer:{setData(){}}};
  await slots[2].ondrop(event);
  pick(42).ondragstart(event);
  await slots[0].ondrop(event);
  assert.match(get('deck-note').textContent,/starter/);
  assert.equal(calls.some(c=>c.method==='POST'),false);
  pick(42).ondragstart(event);
  const deck=app.replaceSlot(state.character.deck,42,1);
  replies.push({character:{...state.character,deck}});
  await slots[1].ondrop(event);
  assert.deepEqual(state.character.deck,deck);
  const swap=app.replaceSlot(deck,42,8);
  replies.push({character:{...state.character,deck:swap}});
  pick(42).click();
  press('Digit9');
  await flush();
  assert.deepEqual(state.character.deck,swap);
  assert.equal(calls.filter(c=>c.method==='POST').length,2);
  assert.equal(typeof hud.deck.frame,'function');
});

function sheet(rows=6) {
  return Object.fromEntries(spells.map(({id,name},n)=>[id,{atlas:'spells_72_atlas.png',name,
    cols:12,rows,col:n%12,row:Math.floor(n/12)}]));
}
test('decoded 72-cell art atomically promotes the library, detail and bar after a cold fallback',async()=>{
  let resolve,decodes=0;
  const decoded=new Promise(r=>{resolve=r;});
  const texture=sheet();
  const Image=class {
    naturalWidth=1536; naturalHeight=768;
    async decode() {
      decodes++;
      assert.equal(this.src,'/assets/textures/spells_72_atlas.png?v=32');
      return decoded;
    }
  };
  const assets={'/assets/optional.json?v=32':{spells:true,voices:[]},'/assets/spells_72_meta.json?v=32':texture,
    '/api/spells':kitBook,'/api/catalog':catalog,'/api/quests':{quests:[]}};
  const {app,get,pick}=await workshop(0,{Image,fetch:async url=>Response.json(assets[url] ?? {})});
  assert.equal(app.verifyAtlas(texture,spells),true);
  assert.equal(app.verifyAtlas(sheet(8),spells),true);
  for(const delta of [{atlas:'corrupt.png'},{col:42},{row:9},{name:'wrong'},{col:1}]) {
    assert.equal(app.verifyAtlas({...texture,32:{...texture[32],...delta}},spells),false);
  }
  const icons=()=>[get('spells').children[0].firstElementChild,get('anatomy-icon'),
    pick(32).firstElementChild,get('deck-slots').children[0].firstElementChild];
  for(const icon of icons()) assert.match(icon.style.backgroundImage,/ways\.svg/);
  resolve();
  assert.ok(await app.loadSpellArt(spells));
  for(const icon of icons()) assert.match(icon.style.backgroundImage,/spells_72_atlas\.png/);
  assert.equal(decodes,1);
  const old=read('static/css/ways.svg');
  assert.match(old,/radialGradient/);
  assert.equal((old.match(/<path id="s\d+"/g)??[]).length,72);
  for(const s of spells) {
    const art=get('anatomy-icon');
    app.spellArt(art,s.id);
    assert.equal(art.dataset.paint,'painted');
    assert.equal(art.style.backgroundPosition,(s.id-32)%12*100/11+'% '+Math.floor((s.id-32)/12)*20+'%');
  }
});
test('open source build with no painted sheet never requests it or loses an enamel medallion',async()=>{
  const urls=[];
  const {app,get}=await workshop(0,{Image:class {constructor(){assert.fail('No decoder needed');}},
    fetch:async url=>{
      urls.push(url);
      return Response.json(({'/api/spells':kitBook,'/api/catalog':catalog,'/api/quests':{quests:[]},
        '/assets/optional.json?v=32':{spells:false,voices:[]}})[url]??{});
    }});
  await app.loadSpellArt(spells);
  assert.ok(!urls.some(url=>url.includes('spells_72')));
  assert.equal(get('anatomy-icon').dataset.paint,'enamel');
});

function canvas() {
  const values=[],lines=[];
  const gradient={addColorStop(){}};
  const ctx={createLinearGradient:()=>gradient,createRadialGradient:()=>gradient,
    fillText:text=>lines.push(text),fillRect(){values.push('paint');}};
  for(const name of ['beginPath','closePath','setTransform','moveTo','lineTo','fill','stroke',
    'save','restore','rotate','translate','scale','strokeText','ellipse']) ctx[name]=(...args)=>{
    if(args.some(n=>typeof n==='number' && !Number.isFinite(n))) assert.fail('Invalid '+name);
  };
  return {values,lines,ctx};
}

test('288 charge, flight, contact and recovery poses share the six targeting masks',async()=>{
  const {app}=await workshop();
  const {ctx,values,lines}=canvas();
  for(const s of spells) {
    const grid=app.gridCells(s,false,false);
    const power=app.previewPower(s,{mastery:58,marks:Object.keys(app.states)});
    const scene=app.castScene(s,grid,power);
    assert.equal(scene.shape,grid.area);
    lines.length=0;
    for(const time of [10,500,1080,2250]) app.castFrame(ctx,time,scene);
    if(power.damage) assert.ok(lines.includes('−'+power.hit));
    if(scene.ownAid) assert.ok(lines.includes('+'+scene.ownAid.value));
  }
  assert.equal(values.length,72*4*3);
});

test('one isolated stage clock pauses, replays, respects reduced motion and survives Canvas failure',async()=>{
  const {get,hud,press,pick,env}=await workshop(0,{matchMedia:()=>({matches:true})});
  const {ctx,values}=canvas();
  get('cast-stage').getContext=()=>ctx;
  const frame=hud.deck.frame;
  frame(30);
  const first=values.length;
  assert.ok(first>0);
  frame(130);
  assert.equal(values.length,first);
  get('cast-replay').click();
  frame(135);frame(140);frame(200);
  assert.equal(values.length,3*first);
  get('cast-pause').click();
  frame(300);frame(500);
  assert.equal(values.length,4*first);
  env.document.hidden=true;
  get('cast-replay').click();
  frame(600);
  env.document.hidden=false;
  get('spell-anatomy-shade').click();
  frame(700);
  assert.equal(values.length,4*first);
  get('spell-anatomy-shade').click();
  ctx.fillRect=()=>{throw Error('GPU unavailable');};
  frame(800);
  assert.equal(get('cast-stage').hidden,true);
  pick(33).click();
  assert.equal(get('anatomy-name').textContent,'Stone Vow');
  press('KeyK');
  assert.equal(get('spells-modal').open,false);
  frame(900);
  assert.equal(values.length,4*first);
});
