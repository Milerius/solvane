// The docked chest, its quiet toast and the Quick-Claim Drawer (ADR-0040).
import { attr, bus, get, inWorld, node, set, text, toggle, visible } from '../state.js?v=32';
import { chestArt } from './ornaments.js?v=32';
import { quietScene } from './prestige.js?v=32';

/** Settle one receipt, or all of them, and say exactly what was paid. */
export async function settle(store,id,say) {
  say(store.t('claiming'));
  try {
    const paid=await store.claim(id);
    if(!paid) return say('');
    const names=paid.newly_claimed.map(key=>store.name('success',key));
    if(!names.length) return say(store.t('claimed'));
    bus.emit('AudioCue','quest_complete');
    say(store.t('paid',{names:names.length>3?store.t('count',{n:names.length}):names.join(', '),
      xp:paid.granted.xp,sunmarks:paid.granted.sunmarks}));
  } catch(error) {
    bus.emit('AudioCue','ui_wood_deny');
    say(store.t(error.key ?? 'claim_failed'));
  }
}

export function successChest(store,openLedger) {
  const button=get('quick-claim-chest'), count=get('chest-count'), drawer=get('quick-claim-drawer');
  const toast=get('world-success-toast'), news=get('success-news'), quick=get('success-news-claim');
  const all=get('drawer-claim'), queue=[];
  let drawn, timer;
  const waiting=()=>store.book?.unclaimed ?? [];
  const say=message=>set('drawer-note',message);
  function settleToast() {
    clearTimeout(timer);
    visible(toast,false);
  }
  function list() {
    const {t}=store, rows=waiting();
    set('drawer-title',t('chest'));
    attr(get('drawer-close'),'aria-label',t('close'));
    const cards=rows.map(id=>{
      const row=node('div','','drawer-row'), detail=node('div',''), claim=node('button',t('claim'));
      row.dataset.success=id;
      detail.append(node('strong',store.name('success',id)),node('small',store.rewards(id).join(' · ')));
      claim.disabled=store.busy;
      claim.setAttribute('aria-label',t('claim_one',{name:store.name('success',id)}));
      claim.onclick=()=>pay(id);
      row.append(detail,claim);
      return row;
    });
    if(!store.book) {
      const retry=node('button',t('retry'));
      retry.onclick=()=>store.refresh();
      cards.push(node('p',t('unavailable')),retry);
    } else if(!rows.length) cards.push(node('p',t('chest_empty')));
    get('drawer-list').replaceChildren(...cards);
    text(all,t('claim_all')+(rows.length?' ('+rows.length+')':''));
    all.disabled=store.busy || !rows.length;
    set('drawer-ledger',t('open_ledger'));
  }
  function paint() {
    const {book,t}=store, n=waiting().length;
    visible(button,!!book || store.failed);
    const look={open:n>0,companion:!!book?.reachable_lore_ids.includes('dossier_trivet'),hat:book?.active_trivet_hat_id};
    const key=JSON.stringify(look);
    if(key!==drawn) {
      drawn=key;
      get('chest-art').replaceChildren(chestArt(look));
    }
    text(count,n);
    visible(count,n>0);
    const label=n?t('chest_waiting',{n}):t('chest_empty');
    attr(button,'aria-label',label);
    button.title=label;
    if(!drawer.hidden) list();
  }
  function open(on) {
    visible(drawer,on);
    attr(button,'aria-expanded',on);
    if(!on) return;
    settleToast();
    say('');
    if(!store.book) void store.refresh();
    list();
    (all.disabled?get('drawer-close'):all).focus({preventScroll:true});
  }
  async function pay(id) {
    const typed=drawer.contains(document.activeElement);
    await settle(store,id,say);
    if(!inWorld() || drawer.hidden || !typed) return;
    // The claimed row is gone. Keep the keyboard inside the drawer.
    (all.disabled?get('drawer-close'):all).focus({preventScroll:true});
  }
  function announce() {
    const {t}=store, held=waiting(), ids=queue.splice(0).filter(id=>held.includes(id));
    if(!ids.length) return;
    const [first]=ids, many=ids.length>1;
    news.replaceChildren(node('small',t('new_success')),node('strong',store.name('success',first)),
      node('span',many?t('chest_waiting',{n:held.length}):store.rewards(first).join(' · ')));
    text(quick,t(many?'claim_all':'claim'));
    quick.disabled=false;
    quick.onclick=()=>{
      quick.disabled=true;
      return settle(store,many?undefined:first,message=>{
        if(message) news.replaceChildren(node('strong',message));
      });
    };
    visible(toast,true);
    bus.emit('AudioCue','ui_bell_confirm');
    clearTimeout(timer);
    timer=setTimeout(settleToast,5500);
  }
  button.onclick=()=>open(drawer.hidden);
  get('drawer-close').onclick=()=>{
    open(false);
    button.focus({preventScroll:true});
  };
  all.onclick=()=>pay();
  get('drawer-ledger').onclick=()=>{
    open(false);
    openLedger();
  };
  bus.on('Prestige',({fresh})=>{
    queue.push(...fresh);
    paint();
  });
  return {
    paint,
    enter() {
      queue.length=0;
      settleToast();
      open(false);
      paint();
    },
    escape() {
      if(drawer.hidden) return false;
      open(false);
      button.focus({preventScroll:true});
      return true;
    },
    // Receipts are already safe on the server. Only their celebration waits.
    frame() {
      const quiet=quietScene();
      toggle(button,'glow',waiting().length && !quiet);
      if(quiet) {
        if(!toast.hidden) settleToast();
        if(!drawer.hidden) open(false);
      } else if(queue.length && drawer.hidden && toast.hidden) announce();
      else if(queue.length && !drawer.hidden) queue.length=0;
    }
  };
}
