import { get, node, set, text, tr, visible } from '../state.js?v=32';
import { elements, ui, words } from './catalog.js?v=32';
import { fighterStates } from './states.js?v=32';
import { tacticalCopy } from './tactics.js?v=32';
import { elementBadge, statusChips } from './widgets.js?v=32';

const signed=n=>(n>0?'+':'')+n+'%';

// The strip works for both teams and during every phase of the enemy round.
export function inspectTarget(game,cell,copy) {
  const strip=get('target-inspector');
  if(cell===255) return visible(strip,false);
  for(let id=0;id<8;id++) {
    const unit=game.combat_unit(id);
    if(unit[11]!==cell || !unit[19]) continue;
    set('target-name',game.combat_name(4+id)+' · '+copy[7]+' '+unit[14]);
    const stats=[unit[19]+'/'+unit[1]+' '+tr('hud_hp'),tr('shield')+' '+unit[20],
      unit[3]+' '+tr('combat_ap'),unit[4]+' '+tr('combat_mp'),words()[10]+' '+unit[12],words()[11]+' '+unit[13]];
    if(unit[21]!==undefined) stats.push(tacticalCopy().facing+' '+tacticalCopy().direction[unit[21]]);
    set('target-stats',stats.join(' · '));
    const legend=get('threat-key');
    legend.hidden=!!unit[7] || game.combat_stats()[4]!==4;
    if(!legend.hidden) legend.replaceChildren(node('span',ui('threat')),node('span',ui('afterMove')));
    get('target-resists').setAttribute('aria-label',tr('combat_resist'));
    get('target-resists').replaceChildren(...elements.map((_,i)=>{
      const badge=elementBadge(node('span',''),i);
      badge.append(' '+signed(unit[15+i]-100));
      return badge;
    }));
    statusChips('target-status',unit);
    visible(strip,true);
    return;
  }
  visible(strip,false);
}

let pinned=255, roster='';
// Slots are renumbered when a seat joins or leaves during placement.
const seats=game=>[0,1,2,3,4,5,6,7].map(id=>{const u=game.combat_unit(id);return u[7]+':'+u[29]+':'+u[31];}).join();
export const pinnedFighter=()=>pinned;
export function closeFighter() {
  if(pinned===255) return false;
  pinned=255;
  visible(get('fighter-card'),false);
  return true;
}
export function pinFighter(game,id) {
  if(id===pinned) return closeFighter();
  pinned=id;
  roster=seats(game);
  paintFighter(game);
}

// Zero values are dimmed, never removed, so the rows keep their places.
export function paintFighter(game) {
  const box=get('fighter-card');
  if(pinned===255) return;
  const unit=game.combat_unit(pinned);
  if(!unit[1] || seats(game)!==roster) return closeFighter();
  const ally=!!unit[7], rank=unit[33]??0;
  box.className='fighter-card '+(ally?'friend':'foe');
  set('fighter-name',(rank&7?'★ ':rank>=8?'♛ ':'')+game.combat_name(4+pinned));
  set('fighter-level',tr('chars_level_short')+' '+unit[14]);
  const life=get('fighter-life');
  life.style.setProperty('--life',100*unit[0]/unit[1]+'%');
  life.style.setProperty('--guard',Math.min(100,100*unit[2]/unit[1])+'%');
  text(life,unit[0]+' / '+unit[1]+(unit[2]?'  +'+unit[2]:''));
  const row=(label,value,zero=!value)=>{
    const item=node('div','',zero?'zero':'');
    item.append(node('dt',label),node('dd',value));
    return item;
  };
  get('fighter-stats').replaceChildren(row(tr('combat_ap'),unit[3]),row(tr('combat_mp'),unit[4]),
    row(tr('fight_initiative'),unit[32]??0),row(words()[10],unit[12]),row(words()[11],unit[13]),row(tr('shield'),unit[20]));
  get('fighter-elements').replaceChildren(...elements.map((key,i)=>{
    const mastery=unit[25+i]??0, resist=unit[15+i]-100, item=node('div','');
    item.dataset.element=i;
    item.append(node('dt',tr(key)),node('dd',signed(mastery),mastery?'':'zero'),node('dd',signed(resist),resist?'':'zero'));
    return item;
  }));
  const states=fighterStates(unit).map(state=>node('li',state.title));
  get('fighter-states').replaceChildren(...states);
  get('fighter-close').title=tr('fight_unpin')+' [Esc]';
  get('fighter-close').setAttribute('aria-label',get('fighter-close').title);
  get('fighter-close').onclick=closeFighter;
  visible(box,true);
}
