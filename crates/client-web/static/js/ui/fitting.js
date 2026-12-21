import { get, node, orders, sessionState, tr } from '../state.js?v=30';
import { swatch } from './widgets.js?v=30';
import { dyeColors } from './catalog.js?v=30';
import { gearOf, itemIcon, socketNames } from './inventory.js?v=30';
import { displayCode, tryPiece, visualGear } from './wearables.js?v=30';
import { model } from './paperdoll.js?v=30';
import { setBadge } from './sets.js?v=30';
import { errorKey, itemsById } from '../api.js?v=30';

function palettes(select) {
  const colors=dyeColors();
  return Array.from(document.querySelectorAll('#dyes .dye'),(row,zone)=>{
    const count=colors[zone].length;
    const palette=document.createElement('div');
    palette.className='palette';
    const expand=document.createElement('button');
    expand.className='expand';
    expand.textContent='…';
    row.append(palette,expand);
    const chips=colors[zone].map((color,index)=>{
      const button=swatch(color,()=>select(zone+5,index));
      palette.append(button);
      return button;
    });
    let active=0, open=false;
    function paint(index) {
      active=index;
      const label=row.firstElementChild.textContent;
      expand.setAttribute('aria-label',label);
      expand.setAttribute('aria-expanded',String(open));
      const featured=Array.from({length:8},(_,i)=>i*(count/8)+Math.floor(count/16));
      if(!featured.includes(index)) featured[Math.floor(index*8/count)]=index;
      chips.forEach((button,i)=>{
        button.hidden=!open && !featured.includes(i);
        button.setAttribute('aria-pressed',String(i===index));
      });
    }
    expand.onclick=()=>{open=!open;paint(active)};
    return paint;
  });
}
function orderPicker(loadRig,save,select) {
  let pending;
  function waiting(button) {
    pending?.removeAttribute('aria-busy');
    pending=button;
    save.disabled=!!button;
    button?.setAttribute('aria-busy','true');
  }
  for(const button of orders) button.onclick=async()=>{
    const order=+button.dataset.class;
    waiting(button);
    const ready=await loadRig(order);
    // A newer selection or a dismissed drawer supersedes this request.
    if(pending!==button) return;
    waiting();
    if(ready) select(order);
  };
  return ()=>waiting();
}
function fittingPickers(select) {
  return socketNames.map((name,i)=>{
    const picker=get('equip-'+name);
    picker.replaceChildren(picker.firstElementChild);
    const owned=Array.from(itemsById.values()).filter(item=>
      item.kind==='gear' && model(item)===i && item.piece_index && sessionState.character.inventory[item.id]>0);
    for(const item of [null,...owned]) {
      const chip=node('button',''), value=displayCode(item);
      if(item) chip.append(itemIcon(item));
      else chip.textContent='×';
      chip.title=item?.name ?? tr('equip_none');
      if(item) {
        chip.dataset.rarity=item.rarity;
        setBadge(chip,item,sessionState.character,true);
      }
      chip.setAttribute('aria-label',chip.title);
      chip.dataset.piece=value;
      chip.onclick=()=>select(i,value,item);
      if(item) chip.dataset.item=item.id;
      picker.append(chip);
    }
    return Array.from(picker.querySelectorAll('button'));
  });
}
function fitting(game,loadRig,closeOverlays,hud) {
  const drawer=get('fitting'), name=get('display-name'), save=get('save');
  const dyes=palettes((byte,value)=>{look[byte]=value;update()});
  let look,equipment,slots;
  const cancelOrder=orderPicker(loadRig,save,order=>{
    if(look[0]===order) return;
    look[0]=order;
    update();
  });
  function selectPiece(i,value,item) {
    equipment=tryPiece(equipment,i,value,item?.two_handed);
    if(i===2 && value && sessionState.character.offhand_locked && equipment[1]===visualGear(sessionState.character)[1]) {
      equipment[1]=0;
    }
    update();
  }
  function update() {
    const portrait=matchMedia('(max-width:630px) and (orientation:portrait)').matches;
    const rect=drawer.getBoundingClientRect();
    game.preview(look,equipment,portrait?0:rect.left/innerWidth-1,portrait?rect.height/innerHeight:0);
    orders.forEach(button=>button.setAttribute('aria-pressed',String(+button.dataset.class===look[0])));
    dyes.forEach((paint,i)=>paint(look[i+5]));
    slots.forEach((buttons,i)=>buttons.forEach(button=>{
      button.setAttribute('aria-pressed',String(equipment[i]===+button.dataset.piece));
    }));
  }
  function show(open) {
    if(drawer.inert) return;
    if(open) {
      const [,pending,turn]=game.combat_stats();
      if(pending || turn || hud.busy()) return;
      closeOverlays();
    }
    cancelOrder();
    drawer.hidden=get('turn-hint').hidden=!open;
    document.body.classList.toggle('fitting',open);
    hud.atelier.suspend(open);
    get('hero').setAttribute('aria-expanded',String(open));
    if(open) {
      const character=sessionState.character;
      look=new Uint8Array(character.appearance_bytes);
      equipment=visualGear(character);
      get('fitting-note').hidden=!character.version;
      slots=fittingPickers(selectPiece);
      name.value=character.name;
      drawer.scrollTop=0;
      update();
      get('dismiss').focus();
    } else {
      game.cancel();
      get('hero').focus();
    }
  }
  get('hero').onclick=()=>show(true);
  get('dismiss').onclick=()=>show(false);
  window.addEventListener('resize',()=>{if(!drawer.hidden) update()});
  get('shuffle').onclick=()=>{
    for(let i=5;i<=8;i++) look[i]=Math.floor(Math.random()*(i===5?32:64));
    update();
  };
  save.onclick=async()=>{
    if(drawer.inert) return;
    if(!game.online()) { game.notify('network_error'); return; }
    const value=name.value.trim();
    if(!value || Array.from(value).length>20 || /[\u0000-\u001f\u007f-\u009f]/u.test(value)) {
      game.notify('invalid_name');
      name.focus();
      return;
    }
    save.disabled=true;
    drawer.inert=true;
    try {
      const gear=equipment.some(code=>code>3)?gearOf(sessionState.character):equipment;
      if(!await hud.save(value,look,gear)) return;
    } catch(error) {
      game.notify(errorKey(error));
      return;
    } finally {
      save.disabled=false;
      drawer.inert=false;
    }
    show(false);
  };
  return ()=>{if(!drawer.hidden) show(false)};
}

export { fitting, fittingPickers };
