import { tacticalCopy } from './tactics.js?v=30';
import { fighting, get, node, set, tr } from '../state.js?v=30';
import { elements, words } from './catalog.js?v=30';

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
  Array.from(group.children).forEach((button,i)=>button.setAttribute('aria-pressed',String(i===index)));
}

const levelOf=hero=>tr('chars_level_short')+' '+hero.level;
const marksOf=hero=>hero.kamas.toLocaleString(get('language').value)+' '+tr('combat_kamas');

function gauge(id,value,max) {
  const [fill,,label]=get(id).children;
  fill.style.width=Math.min(100,value*100/max)+'%';
  label.textContent=value+' / '+max;
}

function vitality(hp,max) {
  const value=hp+' / '+max;
  set('hero-hp',value);
  get('hero-hp').setAttribute('font-size',value.length>9?'22':'29');
  get('heart').setAttribute('aria-label',(fighting()?tr('hud_hp'):words()[8])+' '+value);
  get('heart-fill').style.transform='translateY('+Math.round(143*(1-hp/max))+'px)';
}
function resources(ap,mp,lp) {
  set('ap',ap);
  set('mp',mp);
  set('lp',lp);
}

function elementBadge(node,id) {
  node.className='element';
  node.dataset.element=id;
  node.textContent=String(id)==='4'?'Utility':id===''?'':tr(elements[id]);
  return node;
}
function statusChips(id,unit) {
  const row=typeof id==='string'?get(id):id;
  const counters=[unit[8],0,0,unit[10],0,0,0,unit[9]];
  const styles=['burn','wet','shock','root','guard','haste','weak','poison'];
  row.replaceChildren();
  tacticalCopy().flags.forEach((name,i)=>{
    const turns=counters[i];
    if(!turns && !(unit[22] & (1<<i))) return;
    const chip=node('b',name+(turns?' '+turns:''),styles[i]);
    row.append(chip);
  });
}

function spellArt(art,id) {
  if(id>=32 && id<=103) {
    const n=id-32;
    art.style.backgroundImage='url("/css/ways.svg?v=30")';
    art.style.backgroundSize='1200% 600%';
    art.style.backgroundPosition=n%12*100/11+'% '+Math.floor(n/12)*20+'%';
    return;
  }
  art.style.backgroundImage=art.style.backgroundSize='';
  art.style.backgroundPosition=(id%4*100/3)+'% '+(Math.floor(id/4)*100/5)+'%';
}

function swatch(color,onpick) {
  const button=node('button','','swatch');
  button.title=color;
  button.setAttribute('aria-label',color);
  button.style.setProperty('--dye',color);
  button.onclick=onpick;
  return button;
}

export { elementBadge, gauge, levelOf, marksOf, pressed, resources, sigil, spellArt, statusChips, swatch, vitality };
