import { translate } from '../client_web.js?v=30';

const get=id=>document.getElementById(id);
const loading=get('loading');
const orders=Array.from(get('orders').children);
const heroFiles=new Map(orders.map(b=>[+b.dataset.class,b.dataset.glb]));
const sessionKey='session_token';
const sessionState={token:null,account:null,realmId:null,characters:[],character:null};
const realmRoster=()=>sessionState.characters.filter(hero=>hero.realm_id===sessionState.realmId);
const inWorld=()=>document.body.dataset.screen==='world';
const tr=key=>translate(get('language').value,key);
const fighting=()=>document.body.classList.contains('combat');
function set(id,value) { get(id).textContent=value; }
function node(tag,text,style) {
  const element=document.createElement(tag);
  element.textContent=text;
  if(style) element.className=style;
  return element;
}
const regionNames=['Valdoria','Solmere','Aethelwood'];
const regionLabel=name=>tr('region_'+name.toLowerCase());
function renderAccount() {
  const account=sessionState.account;
  bus.emit('account',account);
  for(const name of document.querySelectorAll('.account-name')) {
    name.textContent=account?.is_guest?tr('auth_guest_badge'):account?.username ?? (account?'Privy':'');
  }
  for(const button of document.querySelectorAll('.upgrade,#guest')) button.hidden=!account?.is_guest;
}
function notice(id,key,success=false) {
  const banner=get(id);
  banner.classList.toggle('success',success);
  if(key) banner.dataset.key=key;
  else delete banner.dataset.key;
  banner.textContent=key?tr(key):'';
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
