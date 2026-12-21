import { translate } from '../client_web.js?v=32';

// Templates mount before the session starts. Dynamic panels can replace
// their children, so look up a detached ID again and never cache misses.
const nodes=new Map();
function get(id) {
  let el=nodes.get(id);
  if(!el || el.isConnected===false) {
    el=document.getElementById(id);
    if(el) nodes.set(id,el);
    else nodes.delete(id);
  }
  return el;
}
export function text(el,value) {
  const next=String(value ?? '');
  if(el.textContent!==next) el.textContent=next;
}
export function attr(el,key,value) {
  const next=String(value);
  if(el.getAttribute(key)!==next) el.setAttribute(key,next);
}
export function prop(el,key,value) {
  const current=el[key];
  if(current!==value && !(typeof value==='number' && current===String(value))) el[key]=value;
}
export function visible(el,on) {
  if(el.hidden!==!on) el.hidden=!on;
}
export function toggle(el,key,on) {
  if(el.classList.contains(key)!==!!on) el.classList.toggle(key,!!on);
}
// CSSOM serializes transforms with different whitespace and units.
const placements=new WeakMap();
export function move(el,transform) {
  if(placements.get(el)!==transform) {
    el.style.transform=transform;
    placements.set(el,transform);
  }
}
// Keep a live collection, including dialogs mounted later by account flows.
let dialogs,ledgers;
export function* openDialogs({includeAtelier=false}={}) {
  dialogs ??= document.getElementsByTagName?.('dialog') ?? document.querySelectorAll('dialog');
  for(const dialog of dialogs) {
    if(dialog.open && (includeAtelier || !dialog.classList.contains('atelier-panel'))) yield dialog;
  }
}
export const ledgerDialogs=()=>ledgers ??= Array.from(document.querySelectorAll('dialog.ledger'));
const loading=get('loading');
const orders=Array.from(get('orders').children);
const heroFiles=new Map(orders.map(b=>[+b.dataset.class,b.dataset.glb]));
const sessionKey='session_token';
const sessionState={token:null,account:null,realmId:null,characters:[],character:null};
const realmRoster=()=>sessionState.characters.filter(hero=>hero.realm_id===sessionState.realmId);
const inWorld=()=>document.body.dataset.screen==='world';
const tr=key=>translate(get('language').value,key);
const fighting=()=>document.body.classList.contains('combat');
function set(id,value) { text(get(id),value); }
function node(tag,text,style) {
  const element=document.createElement(tag);
  element.textContent=text;
  if(style) element.className=style;
  return element;
}
const regionNames=['Valdoria','Solmere','Aethelwood'];
const regionLabel=name=>tr('region_'+name.toLowerCase());
let names,upgrades;
function renderAccount() {
  const account=sessionState.account;
  bus.emit('account',account);
  names ??= document.querySelectorAll('.account-name');
  upgrades ??= document.querySelectorAll('.upgrade,#guest');
  const label=account?.is_guest?tr('auth_guest_badge'):account?.username ?? (account?'Privy':'');
  for(const name of names) text(name,label);
  for(const button of upgrades) visible(button,account?.is_guest);
}
function notice(id,key,success=false) {
  const banner=get(id);
  toggle(banner,'success',success);
  if(key) prop(banner.dataset,'key',key);
  else if(banner.dataset.key) delete banner.dataset.key;
  text(banner,key?tr(key):'');
}

const listeners = new Map();
const bus = {
  on(type, listener) {
    if (!listeners.has(type)) listeners.set(type, new Set());
    const handlers = listeners.get(type);
    handlers.add(listener);
    return () => handlers.delete(listener);
  },
  emit(type, payload) {
    for (const listener of listeners.get(type) ?? []) listener(payload);
  }
};

export { bus, fighting, get, heroFiles, inWorld, loading, node, notice, orders, realmRoster, regionLabel, regionNames, renderAccount, sessionKey, sessionState, set, tr };
