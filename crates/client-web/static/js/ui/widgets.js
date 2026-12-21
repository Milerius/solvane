export { spellArt } from './spell_art.js?v=32';
import { tacticalCopy } from './tactics.js?v=32';
import { attr, fighting, get, move, node, prop, set, text, tr } from '../state.js?v=32';
import { elements, words } from './catalog.js?v=32';

function sigil(id) {
  const svg=document.createElementNS('http://www.w3.org/2000/svg','svg');
  const use=document.createElementNS(svg.namespaceURI,'use');
  svg.setAttribute('class','sigil');
  svg.setAttribute('aria-hidden','true');
  use.setAttribute('href','#sigil-'+id);
  svg.append(use);
  return svg;
}
function pressed(group,index) {
  let i=0;
  for(const button of group.children) attr(button,'aria-pressed',i++===index);
}

const levelOf=hero=>tr('chars_level_short')+' '+hero.level;
const marksOf=hero=>hero.kamas.toLocaleString(get('language').value)+' '+tr('combat_kamas');

function gauge(id,value,max) {
  const [fill,,label]=get(id).children;
  prop(fill.style,'width',Math.min(100,value*100/max)+'%');
  text(label,value+' / '+max);
}

function vitality(hp,max) {
  const value=hp+' / '+max;
  set('hero-hp',value);
  attr(get('hero-hp'),'font-size',value.length>9?'22':'29');
  attr(get('heart'),'aria-label',(fighting()?tr('hud_hp'):words()[8])+' '+value);
  move(get('heart-fill'),'translateY('+Math.round(143*(1-hp/max))+'px)');
}
function resources(ap,mp,lp) {
  set('ap',ap);
  set('mp',mp);
  set('lp',lp);
}

function elementBadge(node,id) {
  prop(node,'className','element');
  prop(node.dataset,'element',id);
  text(node,String(id)==='4'?'Utility':id===''?'':tr(elements[id]));
  return node;
}
const chipStyles=['burn','wet','shock','root','guard','haste','weak','poison'];
function statusChips(id,unit) {
  const row=typeof id==='string'?get(id):id;
  const counters=[unit[8],0,0,unit[10],0,0,0,unit[9]];
  let count=0;
  tacticalCopy().flags.forEach((name,i)=>{
    const turns=counters[i];
    if(!turns && !(unit[22] & (1<<i))) return;
    const label=name+(turns?' '+turns:'');
    const chip=row.children[count++];
    if(!chip) row.append(node('b',label,chipStyles[i]));
    else {
      prop(chip,'className',chipStyles[i]);
      text(chip,label);
    }
  });
  while(row.children.length>count) row.lastElementChild.remove();
}

function swatch(color,onpick) {
  const button=node('button','','swatch');
  button.title=color;
  button.setAttribute('aria-label',color);
  button.style.setProperty('--dye',color);
  button.onclick=onpick;
  return button;
}

export { elementBadge, gauge, levelOf, marksOf, pressed, resources, sigil, statusChips, swatch, vitality };
