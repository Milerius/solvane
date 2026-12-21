import { ui } from './catalog.js?v=32';
import { fighting, get, inWorld, openDialogs, sessionState } from '../state.js?v=32';

const sheet='char-modal', tracker='quest-tracker';
const spells='spells-modal', books=['book-mastery','spell-anatomy',spells];
const compact=()=>innerWidth<1120;
const homes={
  'book-mastery':[18,78,356,698], [spells]:[390,78,580,698], 'spell-anatomy':[986,78,436,698],
  [tracker]:[18,15,356,90], characteristics:[18,122,356,654],
  'quests-modal':[390,376,580,400], [sheet]:[986,75,436,701]
};
const clamp=(v,lo,hi)=>Math.max(lo,Math.min(v,hi));
const px=n=>Math.round(n)+'px';
const snap=(n,limit,edit)=>n<20?12:n>limit-20?limit-12:edit?Math.round(n/24)*24:Math.round(n);
export const blockingDialog=()=>openDialogs().next().value;

export function atelierWindows({opened,changed,closed}) {
  const panel=get('atelier'), tools=get('layout-tools'), guide=get('layout-guide'), card=get('comparison');
  const controls=get('layout-edit'), windows=new Map();
  let stack=[], edit=false, restoring=false, key, drag, scale=1, bottom=780, toastTimer;
  const visible=w=>w.id===tracker || w.el.open;
  const canMove=w=>!w.pinned || edit;
  const allow=()=>inWorld() && !fighting() && get('combat-result').hidden &&
    !document.body.classList.contains('fitting') && !blockingDialog();
  function message(text) {
    const toast=get('atelier-toast');
    clearTimeout(toastTimer);
    toast.textContent=text;
    toast.hidden=false;
    toastTimer=setTimeout(()=>toast.hidden=true,2600);
  }
  function bounds(w) {
    const width=w.el.offsetWidth || homes[w.id][2], height=w.el.offsetHeight || (w.shaded?57:homes[w.id][3]);
    return [innerWidth-width*scale,bottom-height*scale];
  }
  function placeCard() {
    if(card.hidden) return;
    const w=windows.get(sheet), width=scale*(card.offsetWidth || 252);
    const right=w.x+(w.el.offsetWidth || 436)*scale+16*scale;
    let x=w.x-width-16*scale;
    if(x<6) x=right+width<=innerWidth-6?right:innerWidth-width-6;
    const y=clamp(w.y+scale,6,bottom-(card.offsetHeight || 284)*scale-6);
    card.style.left=px(clamp(x,6,innerWidth-width-6));
    card.style.top=px(y);
    card.style.zIndex=String(Number(w.el.style.zIndex)+1);
  }
  function place(w,x,y) {
    const [maxX,maxY]=bounds(w);
    w.x=clamp(x,6,maxX-6);
    if(w.x+innerWidth-maxX>innerWidth-(tools.offsetWidth || 348)-22 && maxY>=74) y=Math.max(68,y);
    w.y=clamp(y,6,maxY-6);
    w.el.style.left=px(w.x);
    w.el.style.top=px(w.y);
    if(w.id===sheet) placeCard();
  }
  function arrange(w) {
    const [x,y]=homes[w.id], [mx]=bounds(w);
    if(books.includes(w.id)) {
      if(compact()) return place(w,mx/2,36);
      if(!w.anchor) return place(w,(innerWidth-1440*scale)/2+x*scale,y*scale);
    }
    if(w.anchor) return place(w,w.anchor[0]*innerWidth,w.anchor[1]*bottom);
    const top=w.id===sheet?Math.max(68,y*scale):w.id==='quests-modal'?bottom-410*scale:y*scale;
    const left=w.id===sheet?mx-18*scale:w.id==='quests-modal'?(innerWidth-660*scale)/2:x*scale;
    place(w,left,top);
  }
  function resize() {
    const height=globalThis.innerHeight || 900;
    bottom=height-Math.min(height*.32,innerWidth<676?164:114);
    scale=clamp(Math.min(innerWidth/1440,bottom/786),.78,1);
    panel.style.setProperty('--ui-scale',scale);
    panel.style.setProperty('--fit-width',px((innerWidth-12)/scale));
    panel.style.setProperty('--fit-height',px((bottom-12)/scale));
    for(const w of windows.values()) arrange(w);
    bookPage();
  }
  function topmost() {
    return stack.findLast(w=>w.el.open && w.pinned) ?? stack.findLast(w=>w.el.open);
  }
  function bookPage() {
    const active=stack.findLast(w=>w.el.open && books.includes(w.id));
    for(const id of books) {
      const w=windows.get(id);
      w.el.classList.toggle('book-away',compact() && !!active && w!==active);
    }
  }
  function restack(front) {
    if(front) stack=stack.filter(w=>w!==front).concat(front);
    const active=topmost();
    bookPage();
    stack.forEach((w,i)=>{
      w.el.style.zIndex=String((w.pinned?180:20)+2*i);
      w.el.classList.toggle('front',w===active);
      for(const b of w.buttons) b.setAttribute('aria-expanded',String(visible(w) && !w.shaded));
    });
    placeCard();
  }
  function save() {
    const data={};
    for(const w of stack) data[w.id]={anchor:w.anchor,pinned:w.pinned,shaded:w.shaded,open:!!w.el.open};
    try { localStorage.setItem(key,JSON.stringify(data)); } catch { /* Private browsing. */ }
  }
  function paint(w) {
    w.el.classList.toggle('fixed',w.pinned);
    w.el.classList.toggle('shade',w.shaded);
    w.el.dataset.shaded=String(w.shaded);
    if(w.pin) {
      w.pin.setAttribute('aria-pressed',String(w.pinned));
      w.pin.title=ui(w.pinned?'unpinWindow':'pinWindow');
      w.pin.setAttribute('aria-label',w.pin.title);
    }
    w.shade.querySelector('use').setAttribute('href',w.shaded?'#atelier-plus':'#atelier-minus');
    w.shade.setAttribute('aria-expanded',String(!w.shaded));
    const label=ui(w.id===tracker?'miniTracker':'window'), action=ui(w.shaded?'expand':'collapse');
    w.shade.title=get('language').value==='ja'?label+'を'+action:action+' '+label;
    if(w.pin) {
      const close=get(w.id+'-close');
      close.title=ui('closeWindow');
      close.setAttribute('aria-label',close.title);
    }
    w.shade.setAttribute('aria-label',w.shade.title);
    if(w.id===tracker) get('objectives').hidden=w.shaded;
    arrange(w);
  }
  function shade(w,value) {
    w.shaded=value;
    if(w.id===sheet && value) card.hidden=true;
    paint(w);
    restack(w);
    changed(w.id,!value);
    save();
  }
  function toggleBook() {
    if(!allow()) return;
    if(get(spells).open && !windows.get(spells).shaded) return hideBooks();
    for(const id of books) open(id,true);
  }
  function hideBooks() {
    for(const id of books) hide(id);
  }
  function open(id,force=false) {
    const w=windows.get(id);
    if(!w || !allow()) return;
    if(visible(w) && !force && !w.shaded) return hide(id);
    if(!visible(w)) w.el.show();
    w.shaded=false;
    paint(w);
    restack(w);
    save();
    opened(id);
    w.title.focus({preventScroll:true});
  }
  function hide(id) {
    const w=windows.get(id);
    if(!w?.el.open) return;
    w.el.close();
    if(drag?.w===w) drag=null;
    closed(id);
    restack();
    save();
  }
  function editing(on) {
    edit=on;
    guide.hidden=!edit;
    controls.setAttribute('aria-pressed',String(edit));
    controls.lastElementChild.textContent=controls.title=ui(edit?'done':'editLayout');
    controls.setAttribute('aria-label',controls.lastElementChild.textContent);
    panel.classList.toggle('editing',edit);
  }
  function escape() {
    if(!allow()) return false;
    if(edit) { editing(false); return true; }
    const w=topmost();
    if(!w) return false;
    if(books.includes(w.id)) hideBooks();
    else hide(w.id);
    return true;
  }
  function move(w,x,y) {
    const [mx,my]=bounds(w);
    place(w,snap(x,mx,edit),snap(y,my,edit));
    w.anchor=[w.x/innerWidth,w.y/bottom];
  }
  function begin(w,e) {
    if(!allow() || e.button!==0 || e.isPrimary===false || e.target.closest('button') || drag) return;
    if(!canMove(w)) return message(ui('unpinToMove'));
    e.preventDefault();
    w.title.setPointerCapture(e.pointerId);
    drag={w,id:e.pointerId,x:e.clientX,y:e.clientY,left:w.x,top:w.y};
  }
  function travel(e) {
    if(!drag || drag.id!==e.pointerId) return;
    const dx=e.clientX-drag.x, dy=e.clientY-drag.y;
    if(!drag.moved && Math.hypot(dx,dy)<4) return;
    drag.moved=true;
    move(drag.w,drag.left+dx,drag.top+dy);
  }
  function end(e) {
    if(!drag || drag.id!==e.pointerId) return;
    if(drag.moved) save();
    drag=null;
  }
  function nudge(w,e) {
    const delta={ArrowLeft:[-1,0],ArrowRight:[1,0],ArrowUp:[0,-1],ArrowDown:[0,1]}[e.key];
    if(e.target!==w.title || !delta || !canMove(w)) return;
    e.preventDefault();
    e.stopPropagation();
    const step=edit?24:e.shiftKey?1:12;
    move(w,w.x+step*delta[0],w.y+step*delta[1]);
    save();
  }
  function register(id) {
    const el=get(id), title=get(id+'-handle'), pin=get(id+'-pin');
    const toggle=get(id===tracker?'quest-toggle':id+'-shade');
    const buttons=Array.from(document.querySelectorAll('button[aria-controls="'+id+'"]'));
    const w={id,el,title,pin,buttons,shade:toggle};
    windows.set(id,w);
    stack.push(w);
    const raise=()=>{
      if(restoring || stack.at(-1)===w) return;
      restack(w);
      save();
    };
    el.addEventListener('pointerdown',raise,true);
    el.addEventListener('focusin',raise);
    title.onpointerdown=e=>begin(w,e);
    title.onpointermove=travel;
    title.onpointerup=title.onpointercancel=title.onlostpointercapture=end;
    title.onkeydown=e=>nudge(w,e);
    toggle.onclick=()=>shade(w,!w.shaded);
    if(!pin) return;
    pin.onclick=()=>{w.pinned=!w.pinned;paint(w);restack(w);save()};
    get(id+'-close').onclick=id===spells?hideBooks:()=>hide(id);
  }
  function restore(reset=false) {
    let saved;
    if(!reset) try { saved=JSON.parse(localStorage.getItem(key)); } catch { /* Use homes. */ }
    const ids=Object.keys(saved ?? {}).filter(id=>windows.has(id));
    stack=[...windows.values()].filter(w=>!ids.includes(w.id)).concat(ids.map(id=>windows.get(id)));
    drag=null;
    editing(false);
    restoring=true;
    for(const w of windows.values()) {
      const row=saved?.[w.id], a=row?.anchor;
      w.anchor=Array.isArray(a) && a.length===2 && a.every(Number.isFinite)?a:null;
      w.pinned=row?.pinned===true;
      w.shaded=row?.shaded===true;
      if(!reset && w.id!==tracker) {
        if(w.el.open) w.el.close();
        if(row?.open===true) w.el.show();
      }
      paint(w);
    }
    restoring=false;
    resize();
    restack();
    if(reset) save();
    for(const w of stack) if(w.el.open) changed(w.id,!w.shaded);
  }
  function suspend(active) {
    panel.hidden=active;
    drag=null;
    editing(false);
    if(!active) resize();
    for(const w of stack) if(w.el.open) {
      try { changed(w.id,!active && !w.shaded); }
      catch(error) { console.error('Atelier window',w.id,error); }
    }
  }
  for(const id of Object.keys(homes)) register(id);
  card.onpointerdown=()=>restack(windows.get(sheet));
  controls.onclick=()=>editing(!edit);
  get('layout-reset').onclick=()=>{restore(true);message(ui('layoutReset'))};
  window.addEventListener('resize',resize);
  get('language').addEventListener('change',()=>{
    editing(edit);
    for(const w of windows.values()) paint(w);
  });
  function enter() {
    const hero=sessionState.character;
    key='solvane.atelier.1.'+hero.realm_id+'.'+hero.char_id;
    panel.hidden=false;
    restore();
  }
  return {enter,open,hide,toggleBook,escape,suspend,resize,placeCard,message,has:id=>windows.has(id),
    expandTracker:()=>shade(windows.get(tracker),false)};
}
