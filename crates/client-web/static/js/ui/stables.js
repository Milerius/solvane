import { icon, tip } from './atelier_icons.js?v=32';
import { full, worn } from './paperdoll.js?v=32';
import { blockingDialog } from './atelier_wm.js?v=32';
import { mounts, previewMount } from '../mounts.js?v=32';
import { fighting, get, inWorld, node, sessionState, tr } from '../state.js?v=32';

const SLOT=11;
const rarities=['rare','mythic','legendary'];
const equipped=hero=>hero && full(hero)?mounts.findIndex(m=>m.key===worn(hero)[SLOT])+1:0;

/** Three stalls inside the paperdoll, the HUD pill and the H key. */
export function mountStables(game,equip,atelier) {
  const drawer=get('stables'), list=get('stable-list'), pill=get('mount-toggle'), sheet=get('char-modal');
  const label=pill.lastElementChild;
  let trial=0, shown, next=0;
  const riding=()=>game.mounted();

  function preview(kind) {
    trial=kind;
    previewMount(kind);
  }
  function show(open) {
    drawer.hidden=!open;
    get('stables-toggle').setAttribute('aria-expanded',String(open));
    preview(0);
    render();
  }
  function open() {
    if(!sheet.open || sheet.dataset.shaded==='true') atelier.open('char-modal',true);
    if(sheet.open) show(true);
  }
  // The server owns every rule. An empty saddle leads to the Stables instead.
  function toggle() {
    if(!inWorld() || fighting() || !game.online() || document.body.classList.contains('fitting') || blockingDialog()) return;
    if(!riding() && !equipped(sessionState.character)) return open();
    preview(0);
    game.toggle_mount();
  }
  // Riders already show their own mount, and a shrine has no room for one.
  const canPreview=()=>!riding() && !fighting() && game.space()!==1;

  function card(mount,i,hero) {
    const kind=i+1, active=riding()===kind, on=equipped(hero)===kind;
    const free=!!(hero.mount_stalls?.[i] ?? i===0);
    const row=node('article','',free?'stall':'stall shut'), info=node('div','','fill');
    const name=tr('mount_'+mount.key), buttons=node('div','','row');
    row.dataset.mount=mount.key;
    row.dataset.rarity=rarities[i];
    const heading=node('div','','line');
    heading.append(node('h4',name),node('b','+'+mount.bonus+'% '+tr('stables_speed'),'pace'));
    const stats=node('div','','deltas');
    for(const [key,value] of [['vitality',mount.vitality],['initiative',mount.speed],['mastery',mount.mastery]]) {
      stats.append(node('span','+'+value+' '+tr('stables_'+key)));
    }
    const state=active?'stables_riding':on?'stables_equipped':free?'stables_ready':'stables_locked_'+mount.key;
    info.append(heading,stats,node('small',tr(state),'state'));
    const act=(key,run,style='')=>{
      const button=tip(node('button',tr(key),style),tr(key)+' · '+name);
      button.dataset.action=key;
      button.onclick=run;
      buttons.append(button);
      return button;
    };
    const look=act('stables_preview',()=>{preview(trial===kind?0:kind);render()});
    look.setAttribute('aria-pressed',String(trial===kind));
    look.disabled=!canPreview();
    const item={id:mount.key,slot:'mount'};
    if(on) act('stables_unequip',()=>equip(item,true,SLOT));
    else act('stables_equip',()=>{preview(0);return equip(item,false,SLOT)},'primary').disabled=!free;
    if(on) act(active?'mount_dismount':'mount_ride',toggle,'primary').disabled=fighting();
    info.append(buttons);
    const art=node('span','','loot');
    art.append(icon(mount.key,'crest'));
    row.append(art,info);
    return row;
  }
  function render() {
    const hero=sessionState.character;
    if(!hero) return;
    const kind=riding(), key=[kind,equipped(hero),trial,hero.mount_stalls,canPreview(),get('language').value,drawer.hidden].join();
    pill.setAttribute('aria-pressed',String(!!kind));
    label.textContent=tr(kind?'mount_dismount':'mount_ride');
    if(key===shown) return;
    shown=key;
    if(drawer.hidden) return;
    const focus=list.contains(document.activeElement) && document.activeElement;
    const [stall,action]=focus?[focus.closest('article')?.dataset.mount,focus.dataset.action]:[];
    list.replaceChildren(...mounts.map((mount,i)=>card(mount,i,hero)));
    if(stall) list.querySelector('[data-mount="'+stall+'"] [data-action="'+action+'"]')?.focus();
  }
  // Snapshots, combat and doors can all end a ride or a preview.
  function frame(time) {
    if(time<next) return;
    next=time+150;
    if(trial && (!sheet.open || drawer.hidden || !canPreview())) preview(0);
    render();
  }
  function key(e) {
    if((e.code || 'Key'+(e.key || '').toUpperCase())!=='KeyH' || e.altKey || e.ctrlKey || e.metaKey) return false;
    e.preventDefault();
    e.stopImmediatePropagation();
    if(!e.repeat) toggle();
    return true;
  }
  pill.onclick=()=>{toggle();get('world-canvas').focus()};
  get('stables-toggle').onclick=()=>show(drawer.hidden);
  get('stables-close').onclick=()=>show(false);
  return {open,show,toggle,render,frame,key};
}
