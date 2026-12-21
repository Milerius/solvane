import { get, node, regionNames, sessionState, set, tr } from '../state.js?v=32';
import { pressed } from './widgets.js?v=32';
import { ui, words } from './catalog.js?v=32';
import { closeMap } from './windows.js?v=32';

function chatRows(log,rows,events,force) {
  const scrollTop=log.scrollTop;
  const follow=force || log.scrollHeight-scrollTop-log.clientHeight<16;
  log.replaceChildren(...rows.map(message=>{
    if(events) return node('p',message,'event');
    const line=node('p','');
    line.append(node('b',message.name+' · '),message.text);
    return line;
  }));
  log.scrollTop=follow?log.scrollHeight:scrollTop;
}
function chatPanel(game,request) {
  const panel=get('chat-panel'), toggle=get('chat-toggle'), input=get('chat-input');
  const log=get('chat-log'), note=get('chat-note'), form=get('chat-form'), tabs=get('chat-tabs');
  const resetInput=chatComposer(game,request,poll);
  let timer, generation=0, tab=0, messages=[], events=[], region, restore=false, scroll=0;
  function followRegion() {
    if(!panel.hidden && tab===1 && region!==game.region()) paint(true);
  }
  new MutationObserver(followRegion).observe(get('location-name'),{childList:true});
  function paint(force=false) {
    region=game.region();
    const rows=tab===2?events:messages.filter(m=>!tab || m.region===regionNames[region] || m.region===region);
    chatRows(log,rows,tab===2,force);
  }
  function record(text) {
    events.push(text);
    if(events.length>100) events.shift();
    if(tab===2 && !panel.hidden) paint();
  }
  async function poll() {
    const current=++generation;
    try {
      const next=await request('chat');
      if(current!==generation) return;
      const changed=next.at(-1)?.id!==messages.at(-1)?.id;
      messages=next;
      if(changed || (tab===1 && region!==game.region())) paint();
      note.textContent='';
    } catch {
      if(current===generation) note.textContent=tr('network_error');
    }
  }
  function select(index,focus=true) {
    clearInterval(timer);
    generation++;
    tab=index;
    pressed(tabs,tab);
    note.textContent='';
    form.hidden=tab===2;
    form.title=tab===1?ui('region'):'';
    if(panel.hidden) return;
    paint(true);
    if(form.hidden) return;
    if(focus) input.focus();
    void poll();
    timer=setInterval(poll,2500);
  }
  Array.from(tabs.children).forEach((button,i)=>{button.onclick=()=>select(i)});
  function close(reset=false) {
    if(panel.hidden && !reset) return;
    if(!panel.hidden) scroll=log.scrollTop;
    panel.hidden=true;
    toggle.setAttribute('aria-expanded','false');
    clearInterval(timer);
    generation++;
    input.blur();
    if(!reset) return;
    restore=false;
    scroll=tab=0;
    messages=[];
    events=[];
    log.replaceChildren();
    resetInput();
  }
  function open(focus=false) {
    closeMap();
    panel.hidden=false;
    toggle.setAttribute('aria-expanded','true');
    select(tab,focus);
    log.scrollTop=scroll;
  }
  function combat(active) {
    if(active) {
      restore=!panel.hidden;
      close();
    } else if(restore) {
      restore=false;
      open();
    }
  }
  toggle.onclick=()=>panel.hidden?open(true):close();
  return {close,record,combat,enter:()=>{if(innerWidth>=985 && innerHeight>520) open()}};

}
function chatComposer(game,request,poll) {
  const panel=get('chat-panel'), input=get('chat-input'), form=get('chat-form'), note=get('chat-note');
  let sending=null;
  function localize() {
    set('chat-label',words()[13]);
    input.placeholder=tr('chat_placeholder');
    if(form.title) form.title=ui('region');
  }
  localize();
  get('language').addEventListener('change',localize);
  get('front-language').addEventListener('change',localize);
  input.onkeydown=e=>e.stopPropagation();
  form.onsubmit=async event=>{
    event.preventDefault();
    const text=input.value.trim();
    if(!text || sending || panel.hidden || form.hidden) return;
    const current=Symbol();
    sending=current;
    input.readOnly=true;
    try {
      await request('chat','POST',{text,char_id:sessionState.character.char_id,region:game.region()});
      if(current!==sending) return;
      input.value='';
      if(!panel.hidden && !form.hidden) {
        const log=get('chat-log');
        log.scrollTop=log.scrollHeight;
        await poll();
      }
    } catch { if(current===sending) note.textContent=tr('network_error'); }
    finally { if(current===sending) {sending=null;input.readOnly=false} }
  };
  return ()=>{
    input.value=note.textContent='';
    sending=null;
    input.readOnly=false;
  };
}

export { chatPanel };
