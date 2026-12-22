// The hover promises, the path, the turn flash and the popups of a live fight.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { css, read } from './test/fixture.mjs';
import { fight } from './test/fight.mjs';

const GOAL=17, STOP=15, COVER=18, PLATE=16;
// id, damage, angle, tiles | pull << 8, collision, resist + 100, health, guard, states | MP << 8
const hit=(id,{damage=0,angle=0,push=0,pull=0,collision=0,resist=100,hp,shield=0,states=0,mp=0})=>
  [id,damage,angle,push|pull<<8,collision,resist,hp,shield,states|mp<<8];
const plate=(f,id)=>f.get('nameplates').children.find(p=>p.dataset.unit===id);
const chip=(f,id)=>plate(f,id).children[4];
const pins=(f,style)=>f.get('previews').children.filter(el=>el.className.split(' ').includes(style));
async function hovering(forecast,anchors=[],overrides={}) {
  const f=await fight({slot:0,hover:90,forecast,
    anchors:[300,200,PLATE,2,0, 500,200,PLATE,3,0, 100,300,PLATE,0,0, 160,300,PLATE,1,0, ...anchors],...overrides});
  f.draw();
  return f;
}

test('a hovered strike shows damage, push, collision and KO on the plate, with the drained life',async()=>{
  // The leader has 20 of 100 life, 10 guard, and resists Solar by 15 percent.
  const f=await hovering([6,...hit(2,{damage:22,push:2,collision:8,resist:115,hp:0,shield:0,states:3})],
    [300,240,GOAL,0,0, 420,240,STOP,2,0]);
  const box=plate(f,2);
  assert.equal(chip(f,2).textContent,'−20 · Shield −10 · Push 2 · collision +8 · KO!');
  assert.equal(chip(f,2).children[0].textContent,'−20');
  assert.equal(chip(f,2).dataset.element,1);
  assert.ok(chip(f,2).className.includes('ko') && box.classList.contains('lethal') && box.classList.contains('threatened'));
  assert.equal(box.children[1].style['--left'],'0%');
  assert.equal(chip(f,3).hidden,true);
  assert.ok(!plate(f,3).classList.contains('threatened'));
  const [stop]=pins(f,'stop');
  assert.equal(stop.textContent,'+8 collision');
  assert.equal(stop.style.transform,'translate(420px,240px)');
  // Cost, element, resistance and nothing else at the tile.
  assert.equal(pins(f,'goal')[0].textContent,'Tide2 APResist −15%');
  assert.match(f.get('combat-forecast').textContent,/Resist −15% · Fighter 2 · −20 · Shield −10 · Push 2/);
  f.s.hover=255;
  f.frame();
  assert.equal(chip(f,2).hidden,true);
  assert.equal(f.get('previews').children.length,0);
  assert.equal(box.children[1].style['--left'],'100%');
  assert.equal(f.get('combat-forecast').hidden,true);
});

test('an area cast previews every fighter it changes, on both sides, with aid, pulls and new states',async()=>{
  const f=await hovering([6,...hit(2,{damage:5,resist:60,hp:20,shield:5,states:3|4}),
    ...hit(3,{damage:30,push:2,pull:1,hp:50,states:8}),
    ...hit(0,{hp:80,shield:12,states:16,mp:1}),...hit(1,{hp:95})]);
  assert.equal(chip(f,2).textContent,'Shield −5 · +Shocked','a guard that holds costs no life');
  assert.equal(chip(f,3).textContent,'−30 · Pull 2 · +Rooted');
  assert.equal(chip(f,0).textContent,'+12 Shield · +1 MP · +Guarded');
  assert.equal(chip(f,1).textContent,'+15 Heal');
  for(const id of [0,1]) assert.ok(chip(f,id).className.includes('aid') && !plate(f,id).classList.contains('threatened'));
  assert.ok(plate(f,1).classList.contains('mending'));
  assert.equal(plate(f,1).children[1].style['--left'],'95%');
  assert.equal(chip(f,0).dataset.element,'','aid has no element color');
  assert.match(pins(f,'goal')[0].textContent,/2 targets$/);
  // A consumed state is part of the sentence.
  f.s.forecast=[6,...hit(2,{damage:8,hp:20,shield:2,states:2})];
  f.draw();
  assert.match(f.get('combat-forecast').textContent,/Shield −8 · −Burned/);
});

test('an immune foe answers with zero and a cast without effect says so',async()=>{
  const f=await hovering([6,...hit(3,{hp:80})]);
  assert.equal(chip(f,3).textContent,'−0');
  f.s.forecast=[6];
  f.draw();
  assert.match(f.get('combat-forecast').textContent,/No foes in area/);
  f.s.forecast=[4,...hit(0,{push:3,hp:80})];
  f.draw();
  assert.match(f.get('combat-forecast').textContent,/Teleport here/);
  assert.equal(pins(f,'stop').length,1,'a blink marks its landing');
  assert.doesNotMatch(chip(f,0).textContent,/Push/);
});

test('blocked sight marks the exact cover and an illegal tile gives its reason',async()=>{
  const f=await hovering([3,84],[300,240,GOAL,0,0, 210,190,COVER,0,0]);
  const [goal]=pins(f,'goal'), [cover]=pins(f,'cover');
  assert.ok(goal.classList.contains('refused'));
  assert.match(goal.textContent,/2 AP.*Line of sight blocked/);
  assert.deepEqual([cover.hidden,cover.style.transform],[false,'translate(210px,190px)']);
  f.s.anchors=[];
  f.frame();
  assert.equal(cover.hidden,true,'a point behind the lens is not drawn');
  f.s.forecast=[7];
  f.draw();
  assert.match(pins(f,'goal')[0].textContent,/Out of range/);
  assert.ok(pins(f,'goal')[0].classList.contains('refused'));
  assert.equal(pins(f,'cover').length,0);
  f.s.forecast=[2];
  f.draw();
  assert.match(pins(f,'goal')[0].textContent,/In range/);
  assert.ok(!pins(f,'goal')[0].classList.contains('refused'));
  // The board paints the same tile and the pillar in crimson.
  assert.match(read('src/render3d/fx.rs'),/t\.blocker == Some\(patch\.cell\) => 1\./);
  assert.match(read('src/render3d/fx.frag'),/if\(mod\(progress,3\.\)>\.5\)rock=mix\(rock,vec3\(\.98/);
});

test('a walk shows one numbered crumb per step, the MP at the goal and a warning when it is tackled',async()=>{
  const path=[300,200,GOAL,0,0, 260,220,GOAL,1,0, 220,240,GOAL,2,0, 180,260,GOAL,3,0];
  const f=await hovering([1,3,0,0],path,{slot:255});
  const crumbs=()=>f.get('previews').children.map(el=>[el.children[0].textContent,el.style.transform,el.hidden]);
  assert.deepEqual(crumbs(),[['3','translate(300px,200px)',false],['1','translate(220px,240px)',false],['2','translate(260px,220px)',false]]
    .sort((a,b)=>b[0]-a[0]),'the tile of the hero has no crumb');
  assert.equal(f.get('previews').querySelectorAll('.cost')[0].textContent,'3 MP');
  assert.equal(pins(f,'tackled').length,0);
  // Two steps, plus two MP and one AP lost on the way out.
  f.s.forecast=[1,4,1,2];
  f.draw();
  assert.equal(f.get('previews').children.length,2);
  assert.equal(pins(f,'tackled').length,2);
  assert.match(f.get('previews').textContent,/4 MP⚠ Tackled! −1 AP \/ −2 MP/);
  assert.ok(f.get('combat-forecast').classList.contains('warning'));
  for(const box of f.get('nameplates').children) assert.equal(box.children[4].hidden,true);
});

test('the turn flash lasts 850 ms, names the actor, never takes the pointer and dies with the fight',async()=>{
  const f=await fight(), flash=f.get('turn-flash'), original=performance.now;
  let now=1000;
  performance.now=()=>now;
  try {
    f.s.turn=2;
    f.draw();
    assert.deepEqual([flash.hidden,flash.className,flash.textContent],[false,'mine','Your Turn']);
    now+=849;
    f.frame();
    assert.equal(flash.hidden,false);
    now+=1;
    f.frame();
    assert.equal(flash.hidden,true);
    f.draw();
    assert.equal(flash.hidden,true,'a redraw is not a new turn');
    Object.assign(f.s,{acting:2,mine:0,playback:1});
    f.draw();
    assert.deepEqual([flash.hidden,flash.className,flash.textContent],[false,'foe',"Fighter 2's Turn"]);
    Object.assign(f.s,{acting:1});
    f.draw();
    assert.deepEqual([flash.className,flash.textContent],['ally',"Fighter 1's Turn"]);
    f.s.turn=0;
    f.draw();
    assert.equal(flash.hidden,true);
  } finally { performance.now=original; }
  assert.match(css,/#turn-flash\{[^}]*pointer-events:none/);
  assert.match(css,/#turn-flash b\{[^}]*animation:turn \.85s/);
  for(const layer of ['nameplates','previews']) assert.match(css,new RegExp('#'+layer+'\\{[^}]*pointer-events:none'));
});

// kind | unit << 8 | element + 1 << 16, then amount | absorbed << 16
const pop=(x,y,kind,{unit:id=3,tint=0,amount=0,absorbed=0,age=0})=>[x,y,kind|id<<8|tint<<16,amount|absorbed<<16,age];
const captions=f=>f.get('combat-floaters').children;
const place=el=>el.style.transform.match(/translate\((-?\d+)px,(-?\d+)px\)/).slice(1).map(Number);

test('popups carry element, crit, KO and absorbed guard, and each cause has its own arc',async()=>{
  const f=await fight();
  for(const tint of [1,2,3,4]) {
    f.s.anchors=pop(100,100,0,{tint,amount:12});
    f.frame();
    assert.equal(captions(f)[0].dataset.element,tint-1);
    assert.match(css,new RegExp('\\[data-element="'+(tint-1)+'"\\]\\{--glyph:polygon'));
  }
  // One moment: a backstab through a guard, its collision, a defeat and a state.
  f.s.anchors=[...pop(400,300,2,{tint:1,amount:44,absorbed:12}),...pop(400,300,0,{amount:8}),...pop(400,300,7,{}),
    ...pop(400,300,12,{}),...pop(400,300,3,{amount:5})];
  f.frame();
  assert.deepEqual(captions(f).map(el=>[el.className,el.textContent,el.dataset.element]),[
    ['absorbed','−12 Shield',''],['hit heavy punch','−32 BACKSTAB!',0],['hit light','−8',''],['ko','Defeated!',''],
    ['root','Rooted!',''],['support','+5 Shield','']]);
  const spots=captions(f).map(place);
  for(const [i,a] of spots.entries()) for(const b of spots.slice(i+1)) {
    assert.ok(Math.abs(a[1]-b[1])>=30,a+' / '+b);
  }
  // A blow that the guard stops entirely has no life number.
  f.s.anchors=pop(400,300,0,{tint:2,amount:9,absorbed:9});
  f.frame();
  assert.deepEqual(captions(f).map(el=>el.textContent),['−9 Shield']);
});

test('repeated hits stack by lines and follow a slowing arc without a jump back',async()=>{
  const f=await fight();
  f.s.anchors=[...pop(400,300,0,{tint:1,amount:10,age:200}),...pop(400,300,0,{tint:1,amount:11,age:200}),...pop(400,300,0,{unit:2,tint:1,amount:12,age:200})];
  f.frame();
  const [old,fresh,other]=captions(f).map(place);
  assert.equal(fresh[1]-old[1],30);
  assert.deepEqual(other,fresh,'another fighter has a separate stack');
  const track=[0,200,400,600,800,1000].map(age=>{
    f.s.anchors=pop(400,300,0,{tint:1,amount:10,age});
    f.frame();
    return place(captions(f)[0]);
  });
  const steps=track.slice(1).map((p,i)=>track[i][1]-p[1]);
  assert.ok(steps.every((step,i)=>step>=0 && (!i || step<=steps[i-1]+1)),steps.join());
  assert.ok(track.every((p,i)=>!i || p[0]>track[i-1][0]));
});

test('reduced motion keeps every fact and removes the shake and the moving accents',()=>{
  const calm=css.slice(css.lastIndexOf('.nameplate .life:before{transition:none}'));
  assert.match(calm,/#turn-flash b,#combat-floaters :is\(\.punch,\.ko\):after\{animation:none\}/);
  const film=read('src/world_state/animation.rs'), lens=read('src/camera/fight.rs');
  assert.match(film,/\.shake\(tactics\.kick, dt, self\.ui\.reduced_motion\)/);
  assert.match(lens,/track\.jolt = if still \{\s+Vec2::ZERO/);
  assert.match(lens,/metres\.min\(0\.14\)/);
  assert.match(lens,/jolt\.y \/ 0\.18/);
  assert.match(read('src/world_state/tactics/choreography/step.rs'),/HIT_STOP: f32 = 0\.055/);
});

test('all five locales translate the reasons, the flash, KO, pulls and target counts',async()=>{
  const keys=['combat_blocked','combat_in_range','combat_your_turn','combat_tackled','combat_collision','fight_out_of_range',
    'fight_turn_of','fight_ko','fight_pull','fight_targets','fight_weak','fight_resist'];
  const seen=new Map(keys.map(key=>[key,new Set()]));
  for(const lang of ['en','fr','es','pt','ja']) {
    const words=new Map([...read('../i18n/locales/'+lang+'.ftl').matchAll(/^(\w+) = (.*)$/gm)].map(([,key,value])=>[key,value]));
    for(const key of keys) {
      assert.ok(words.get(key),lang+' '+key);
      seen.get(key).add(words.get(key));
    }
    assert.ok(words.get('fight_turn_of').includes('{name}') && words.get('fight_targets').includes('{n}'));
    const f=await fight({slot:0,hover:90,forecast:[7]},{translate:(_,key)=>words.get(key)});
    f.get('language').value=lang;
    f.s.turn=3;
    Object.assign(f.s,{acting:2,mine:0});
    f.draw();
    assert.equal(f.get('turn-flash').textContent,words.get('fight_turn_of').replace('{name}','Fighter 2'));
    assert.ok(f.get('previews').textContent.includes(words.get('fight_out_of_range')));
    f.s.acting=0;
    f.s.forecast=[6,...hit(2,{damage:30,push:1,pull:1,hp:0,states:3}),...hit(3,{damage:1,hp:79})];
    f.draw();
    assert.ok(chip(f,2).textContent.includes(words.get('fight_ko')) && chip(f,2).textContent.includes(words.get('fight_pull')),lang+chip(f,2).textContent);
    assert.ok(f.get('previews').textContent.includes(words.get('fight_targets').replace('{n}','2')));
    assert.doesNotMatch(f.get('previews').textContent+chip(f,2).textContent,/undefined|NaN|\{/);
  }
  for(const key of ['combat_blocked','combat_your_turn','fight_out_of_range','fight_turn_of']) assert.equal(seen.get(key).size,5,key);
});

test('a still board writes nothing and a fighter that leaves takes its chip along',async()=>{
  const f=await hovering([6,...hit(2,{damage:22,hp:0,states:3})],[300,240,GOAL,0,0]);
  const goal=pins(f,'goal')[0], before=goal.style.transform, node=chip(f,2).children[0];
  for(let i=0;i<30;i++) f.frame();
  assert.equal(chip(f,2).children[0],node);
  assert.equal(pins(f,'goal')[0],goal);
  assert.equal(goal.style.transform,before);
  f.s.units[2]=[];
  f.draw();
  assert.equal(plate(f,2),undefined);
});
