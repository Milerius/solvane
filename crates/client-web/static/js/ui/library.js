// Reading at the shelf: field pages, the West Wing cases and the kitchen hatch.
import { bus, fighting, get, inWorld, node, openDialogs, sessionState, set, text, visible } from '../state.js?v=32';
import { reading } from './grimoire.js?v=32';
import { chip } from './links.js?v=32';
import { quietScene } from './prestige.js?v=32';
import { svg } from './gilded.js?v=32';

const spaces=['Exterior','ShrineInterior','Dawnbreak'];
const pegKey=()=>'solvane.pegs.'+sessionState.character?.char_id;
function readPegs() {
  try { return JSON.parse(localStorage.getItem(pegKey())) ?? {}; }
  catch { return {}; }
}
function savePegs(pegs) {
  try { localStorage.setItem(pegKey(),JSON.stringify(pegs)); }
  catch { /* Without storage the peg hangs until the window closes. */ }
}
function fryingPan() {
  const pan=svg('svg',{viewBox:'0 0 64 30',class:'frying-pan','aria-hidden':'true'});
  pan.append(svg('path',{d:'M36 15H60',stroke:'#7a5a35','stroke-width':5}),
    svg('path',{d:'M4 15A17 13 0 1 1 38 15A17 13 0 1 1 4 15',fill:'#38444c',stroke:'#c9d6da','stroke-width':3}),
    svg('path',{d:'M12 11Q18 5 27 8',fill:'none',stroke:'#ffffff','stroke-width':2.5}));
  return pan;
}

export function library(game,store,openTarget) {
  const prompt=get('lore-read'), dialog=get('lore-modal'), pages=get('lore-pages');
  let site, next=0, pegs={}, open;
  const {t}=store, say=message=>set('lore-note',message);
  const place=s=>store.pack.places[s.id];
  function nearby() {
    const space=spaces[game.space()];
    return store.pack?.sites?.find(s=>s.space===space && game.story_near(Math.round(s.x*1000),Math.round(s.z*1000)));
  }
  function board(id) {
    const row=store.pack.boards[id], box=node('section','','rivalry');
    box.dataset.board=id;
    const sides=node('div','','rivalry-sides');
    for(const side of ['left','right']) {
      const peg=node('button',row[side]);
      peg.setAttribute('aria-pressed',String(pegs[id]===side));
      if(pegs[id]===side) peg.append(node('small',t('your_peg')));
      peg.onclick=()=>{
        if(pegs[id]===side) delete pegs[id];
        else pegs[id]=side;
        savePegs(pegs);
        bus.emit('AudioCue','ui_parchment');
        paint();
        [...pages.querySelectorAll('.rivalry')].find(el=>el.dataset.board===id)
          ?.querySelectorAll('button')[side==='left'?0:1].focus();
      };
      sides.append(peg);
      if(side==='left' && id==='eggs') sides.append(fryingPan());
    }
    box.append(node('h3',row.name),node('small',row.orders),node('p',row.question),sides);
    if(id==='eggs') box.append(node('small',t('pan')));
    return box;
  }
  function entry(id) {
    const doc=store.pack.docs[id], known=store.found(id), box=node('article','','shelf-page');
    box.dataset.lore=id;
    if(known) {
      box.append(node('small',t('filed')),node('h3',doc.title),reading(store,id),
        chip(t('go_to',{name:t('grimoire')}),()=>{
          dialog.close();
          void openTarget('lore',id);
        },'lore',id));
      return box;
    }
    box.append(node('small',t('unread')),node('p',doc.hint));
    if(!store.book?.reachable_lore_ids.includes(id)) {
      box.append(node('small',t('lore_locked')));
      return box;
    }
    const file=node('button',t('file'),'file-page');
    file.disabled=store.busy;
    file.onclick=async()=>{
      say('');
      try {
        const kept=await store.discover(id);
        if(!kept || !dialog.open) return;
        say(t('filed'));
        bus.emit('AudioCue','ui_parchment');
        pages.focus({preventScroll:true});
      } catch(error) {
        if(!dialog.open) return;
        bus.emit('AudioCue','ui_wood_deny');
        say(t(error.key ?? {lore_too_far:'lore_too_far',lore_locked:'lore_locked'}[error.message] ?? 'lore_failed'));
      }
    };
    box.append(file);
    return box;
  }
  function paint() {
    if(!open || !store.pack) return;
    const hatch=open.id==='kitchen_hatch', top=pages.scrollTop;
    set('lore-place',hatch?t('scoreboard'):place(open));
    pages.replaceChildren(...hatch?[node('p',t('scoreboard_note')),...Object.keys(store.pack.boards).map(board)]:open.docs.map(entry));
    pages.scrollTop=top;
  }
  function read() {
    if(!site || !inWorld() || fighting() || dialog.open) return;
    open=site;
    pegs=readPegs();
    say('');
    dialog.showModal();
    pages.scrollTop=0;
    bus.emit('AudioCue','ui_parchment');
    paint();
  }
  prompt.onclick=read;
  bus.on('Prestige',()=>{if(dialog.open) paint()});
  return {
    enter() {
      site=open=undefined;
      visible(prompt,false);
    },
    key(e) {
      const code=e.code || 'Key'+(e.key || '').toUpperCase();
      if(code!=='KeyR' || prompt.hidden || e.altKey || e.ctrlKey || e.metaKey) return false;
      e.preventDefault();
      e.stopImmediatePropagation();
      if(!e.repeat) read();
      return true;
    },
    frame(time) {
      if(time<next || !game.story_near) return;
      next=time+200;
      const free=inWorld() && !quietScene() && openDialogs().next().done && !get('map').classList.contains('visible');
      site=free?nearby():undefined;
      visible(prompt,!!site);
      if(site) text(get('lore-read-label'),t('read_at',{name:site.id==='kitchen_hatch'?t('scoreboard'):place(site)}));
    }
  };
}
