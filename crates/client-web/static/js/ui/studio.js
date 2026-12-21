import { get, node, notice, realmRoster, sessionState, set, tr } from '../state.js?v=30';
import { errorKey, rememberHero, request } from '../api.js?v=30';
import { loadBook, detail } from './deck.js?v=30';
import { signaturePieces, tryPiece } from './wearables.js?v=30';
import { starter_equipment } from '../../client_web.js?v=30';
import { elementBadge, pressed, sigil, spellArt, swatch } from './widgets.js?v=30';
import { catalog, dyeColors, studioWords } from './catalog.js?v=30';

function poses(id,select) {
  const group=get(id);
  ['studio_pose_idle','studio_pose_stride','studio_pose_wave'].forEach((key,i)=>{
    const button=node('button',tr(key));
    button.dataset.key=key;
    button.onclick=()=>{pressed(group,i);select(i)};
    group.append(button);
  });
  return ()=>pressed(group,0);
}
function leaveStage(game) {
  game.set_studio(false,new Uint8Array(),new Uint8Array(),0,0);
}
function stagePreview(game,loadRig) {
  let revision=0;
  return async(look,gear,pose)=>{
    const screen=document.body.dataset.screen, current=++revision;
    const offset=screen==='chars'?-0.25:0;
    const note=screen+'-note';
    if(get(note).dataset.key==='stream_error') notice(note);
    if(!look) return game.set_studio(true,new Uint8Array(),new Uint8Array(),offset,0);
    const loaded=await loadRig(look[0]);
    if(current!==revision || document.body.dataset.screen!==screen) return;
    try {
      if(!loaded) throw 'stream_error';
      game.set_studio(true,look,gear,offset,pose);
    } catch(error) {
      game.set_studio(true,new Uint8Array(),new Uint8Array(),offset,0);
      notice(note,errorKey(error));
    }
  };
}
async function signatureSpells(id) {
  const list=get('studio-spells');
  list.dataset.order=String(id);
  list.replaceChildren();
  let book;
  try { book=await loadBook(); }
  catch {
    if(+list.dataset.order===id) list.textContent=tr('network_error');
    return;
  }
  if(+list.dataset.order!==id) return;
  const starters=book.spells.filter(s=>s.order===id && s.unlock_level===1);
  list.replaceChildren(...starters.map(s=>{
    const card=node('div','','signature'), art=node('span','','medallion');
    spellArt(art,s.id);
    art.setAttribute('aria-hidden','true');
    const heading=node('div','','row'), stats=node('div','','cost');
    heading.append(node('strong',s.name),elementBadge(node('span',''),s.branch));
    stats.append(node('b',s.ap+' '+tr('combat_ap')));
    if(s.mp) stats.append(node('b',s.mp+' '+tr('combat_mp')));
    if(s.lp) stats.append(node('b',s.lp+' '+tr('combat_lp'),'ley'));
    const range=node('small',s.max_range?s.min_range+'-'+s.max_range:tr('combat_self'));
    range.title=tr('range');
    stats.append(range,node('span',s.effects[0],'power'));
    card.title=Object.values(detail(s)).join(' · ');
    card.append(art,heading,stats);
    return card;
  }));
}
function studioOrders(select) {
  const group=get('studio-orders');
  for(const [id,order] of catalog) {
    const button=node('button','');
    button.dataset.class=id;
    button.append(sigil(id),node('span',order.name()));
    button.onclick=()=>select(id);
    group.append(button);
  }
  return id=>{
    const order=catalog.get(id);
    for(const entry of catalog.values()) group.children[entry.row].lastElementChild.textContent=entry.name();
    pressed(group,order.row);
    set('order-name',order.name());
    set('order-role',tr(order.role));
    set('order-lore',tr(order.lore));
    elementBadge(get('order-element'),order.element);
    set('order-stars','★'.repeat(order.difficulty)+'☆'.repeat(3-order.difficulty));
    get('order-stars').setAttribute('aria-label',order.difficulty+' / 3');
    void signatureSpells(id);
  };
}
function studioDyes(select) {
  const colors=dyeColors(), zones=get('dye-zones'), palette=get('studio-palette');
  let active=2;
  const chips=colors.map((table,zone)=>table.map((color,i)=>swatch(color,()=>select(5+zone,i))));
  const tabs=colors.map((_,zone)=>{
    const tab=node('button','');
    tab.setAttribute('aria-controls','studio-palette');
    tab.onclick=()=>open(zone);
    zones.append(tab);
    return tab;
  });
  function open(zone) {
    active=zone;
    pressed(zones,zone);
    palette.dataset.zone=zone;
    palette.setAttribute('aria-label',tabs[zone].textContent);
    palette.replaceChildren(...chips[zone]);
  }
  function render(look) {
    const [cloth,trim]=studioWords();
    const labels=[tr('dye_skin'),tr('dye_hair'),cloth,trim];
    tabs.forEach((tab,zone)=>{
      const index=look[zone+5];
      tab.textContent=labels[zone];
      tab.style.setProperty('--dye',colors[zone][index]);
      chips[zone].forEach((chip,i)=>chip.setAttribute('aria-pressed',String(i===index)));
    });
    palette.setAttribute('aria-label',labels[active]);
  }
  return {render,reset:()=>open(2)};
}
function stepper(id,cycle) {
  const left=node('button','‹'), right=node('button','›'), value=node('span','');
  left.onclick=()=>cycle(-1);
  right.onclick=()=>cycle(1);
  value.setAttribute('aria-live','polite');
  get(id).append(left,value,right);
  return (index,count)=>{value.textContent=(index+1)+' / '+count};
}
const heroNames=['Kaelen','Lyra','Orin','Vespera','Theron','Sable','Isolde','Caelum','Aurelia','Dorian',
  'Fiora','Galen','Maren','Rowan','Sylva','Tarin','Elara','Corvus','Nyra','Lucan'];
const randomIndex=count=>Math.floor(Math.random()*count);
function creationStudio(run,preview,enter,roster) {
  const name=get('studio-name'), body=get('studio-body');
  let studioLook, studioEquipment, studioPose, attempt;
  const resetPose=poses('studio-poses',pose=>{studioPose=pose;project()});
  const dyes=studioDyes(change);
  const face=stepper('studio-face',delta=>change(2,(studioLook[2]+delta+6)%6));
  const hair=stepper('studio-hair',delta=>change(3,(studioLook[3]+delta+8)%8));
  const order=studioOrders(id=>{
    studioEquipment=starter_equipment(id);
    order(id);
    change(0,id);
  });
  const samples=get('studio-samples'), pieces=signaturePieces();
  for(const piece of pieces) {
    const option=node('option',piece.name);
    option.value=piece.id;
    samples.append(option);
  }
  samples.onchange=project;
  function project() {
    const sample=pieces.find(p=>p.id===samples.value);
    const view=sample?tryPiece(studioEquipment,sample.slot,sample.code):studioEquipment;
    void preview(studioLook,view,studioPose);
  }
  function appearance() {
    pressed(body,studioLook[1]);
    face(studioLook[2],6);
    hair(studioLook[3],8);
    dyes.render(studioLook);
  }
  function change(byte,index) {
    studioLook[byte]=index;
    appearance();
    project();
  }
  function render() {
    name.placeholder=tr('studio_name_placeholder');
    order(studioLook[0]);
    appearance();
  }
  function show() {
    document.body.dataset.screen='studio';
    studioLook=new Uint8Array([0,0,0,0,0,13,1,26,21,0,0,0]);
    studioEquipment=starter_equipment(0);
    samples.value='';
    studioPose=0;
    attempt=null;
    name.value='';
    notice('studio-note');
    resetPose();
    render();
    dyes.reset();
    for(const panel of document.querySelectorAll('#studio-panels,#studio-panels .parchment')) panel.scrollTop=0;
    project();
  }
  Array.from(body.children).forEach((button,i)=>{button.onclick=()=>change(1,i)});
  get('studio-shuffle').onclick=()=>{
    for(const [byte,count] of [[1,2],[2,6],[3,8],[5,32],[6,64],[7,64],[8,64]]) studioLook[byte]=randomIndex(count);
    appearance();
    project();
  };
  name.oninput=()=>notice('studio-note');
  get('studio-random-name').onclick=()=>{
    const used=realmRoster().map(hero=>hero.name.trim().toLowerCase());
    const choices=heroNames.filter(n=>n!==name.value && !used.includes(n.toLowerCase()));
    name.value=choices[randomIndex(choices.length)];
    notice('studio-note');
  };
  get('studio-form').onsubmit=e=>{
    e.preventDefault();
    const value=name.value.trim();
    if(!value) {notice('studio-note','invalid_name');name.focus();return}
    const fields={realm_id:sessionState.realmId,name:value,appearance_bytes:Array.from(studioLook),
      equipment_bytes:Array.from(studioEquipment)};
    // An interrupted POST can have committed. Retry unchanged input with the very same key.
    const signature=JSON.stringify(fields);
    if(attempt?.signature!==signature) attempt={signature,request_id:Date.now()*100+randomIndex(100)};
    void run(()=>createHero({...fields,request_id:attempt.request_id},enter,roster));
  };
  return {show,render};
}
async function createHero(fields,enter,roster) {
  const confirm=get('studio-confirm');
  confirm.disabled=true;
  confirm.textContent=tr('studio_creating');
  try {
    const hero=await request('character','POST',fields);
    // POST returns a single summary and makes it active on this realm.
    rememberHero(hero);
    try { await enter(); }
    catch(error) {
      // A saved hero belongs on the roster even if its rig or connection failed.
      roster.show(hero.char_id);
      throw error;
    }
  } finally {
    confirm.disabled=false;
    confirm.textContent=tr('studio_confirm');
  }
}

export { creationStudio, leaveStage, poses, stagePreview };
