import { acceptSession, api, request } from '../api.js?v=32';
import { bus, get, node, sessionState, set, tr } from '../state.js?v=32';
import { ui } from './catalog.js?v=32';
import { names } from '../templates/social.js?v=32';
import { connectPrivy, embeddedFrame, evmAddress, oauth, passkey, sendCode, verifyEmail, wallet } from '../auth/privy.js?v=32';

const issues={
  invalid_privy_token:'Privy could not verify this sign-in. Please sign in again.',
  identity_already_linked:'This identity or wallet already belongs to another account.',
  unverified_provider:'This provider is missing from the signed Privy profile.',
  provider_disabled:'This provider is unavailable in this Privy app.',
  privy_disabled:'Privy is unavailable on this server.',
  wallet_missing:'No browser wallet detected. Use email or open Solvane in a wallet browser.',
  invalid_wallet:'Choose an Ethereum wallet and try again.',
  wallet_disabled:'Wallet sign-in is unavailable in this Privy app.',
  email_disabled:'Email codes are unavailable in this Privy app.',
  passkey_disabled:'Passkeys are unavailable in this browser or Privy app.',
  canceled:'Sign-in canceled.',
  popup_blocked:'Allow pop-ups to sign in with this provider.',
  invalid_credentials:'The current password is incorrect.',
  invalid_session:'Your session has changed. Sign in again.',
  wrong_account:'The account changed. Please start again.',
  busy:'An account request is already in progress.'
};
function issue(error) {
  if(error?.message==='weak_password') return tr('err_weak_password');
  if(error?.status===429) return 'Too many attempts. Please wait and try again.';
  if(error?.name==='NotAllowedError' || error?.code===4001) return issues.canceled;
  return issues[error?.message] ?? 'Could not verify this request. Check the connection and try again.';
}
function status(scope,text='',success=false) {
  const box=get(scope+'-status');
  box.classList.toggle('success',success);
  box.textContent=text;
}
function identitySummary(account) {
  const badges=new Map();
  if(account?.is_guest) badges.set('guest',tr('auth_guest_badge'));
  if(account?.username) badges.set('password',account.email?'Email':'Password');
  for(const entry of account?.identities ?? []) {
    const name=entry.provider;
    if(name==='privy' || Object.hasOwn(names,name)) badges.set(name,names[name] ?? 'Privy');
    if(entry.email) badges.set('email','Email');
  }
  const address=account?.wallet_address;
  for(const scope of ['menu','account']) {
    const wallet=get(scope+'-copy');
    set(scope+'-copy-status','');
    get(scope+'-badges').replaceChildren(...Array.from(new Set(badges.values()),label=>node('span',label)));
    wallet.hidden=!evmAddress(address);
    set(scope+'-wallet',wallet.hidden?'':address.slice(0,6)+'...'+address.slice(-4));
    wallet.onclick=async()=>{
      if(!evmAddress(address) || sessionState.account?.wallet_address!==address) return;
      let text=ui('copied');
      try { await navigator.clipboard.writeText(address); }
      catch { text=address; }
      if(sessionState.account?.wallet_address===address) set(scope+'-copy-status',text);
    };
  }
  for(const [id,label] of Object.entries(names)) {
    const button=get('link-'+id);
    button.disabled=badges.has(id);
    button.title=button.disabled?label+' linked':label;
  }
  get('password-options').hidden=account?.is_guest || !account?.username;
  set('link-title',ui('link')+(account?.is_guest?' · '+ui('keepGuest'):''));
}
function challenge(email) {
  get('privy-email').readOnly=!!email;
  get('privy-code').disabled=get('code-label').hidden=get('privy-back').hidden=!email;
  get('privy-code').required=!!email;
  get('privy-code').value='';
  set('privy-verify',ui(email?'verifyCode':'sendCode'));
  status('privy',email?ui('sentCode'):'',true);
  get(email?'privy-code':'privy-email').focus();
}
function resetSensitive() {
  for(const id of ['current-password','new-password','privy-email','privy-code','access-proof','identity-proof']) {
    get(id).value='';
  }
  get('password-options').open=get('dev-proof').open=false;
}
export function socialAuth(run,authenticated,refresh,connect=connectPrivy) {
  const drawer=get('identity-modal'), modal=get('privy-modal');
  let config, loading, active, target, sdk, dispose;
  function discover() {
    return loading ??= api('auth/providers').then(data=>{
      if(!Array.isArray(data?.providers)) throw Error('providers');
      config=data;
      for(const context of ['login','link']) {
        for(const [name,label] of Object.entries({...names,privy:'Privy / Wallet'})) {
          const button=get(context+'-'+name);
          button.dataset.available=String(enabled(name));
          button.title=enabled(name)?label:label+' · Check availability';
        }
      }
      get('dev-proof').hidden=!(data.dev_mode===true && enabled('privy') &&
        ['localhost','127.0.0.1','[::1]'].includes(location.hostname));
      get('privy-wallet').hidden=data.wallet!==true;
      return data;
    }).catch(()=>{loading=null;return null});
  }
  function enabled(id) {
    return config?.privy_enabled===true && config.privy===true &&
      typeof config.privy_app_id==='string' && config.privy_app_id.length>0 &&
      (id==='privy' || (config.providers.includes(id) && config[id]===true));
  }
  function cancel() {
    active?.abort();
    active=null;
    sdk=null;
    dispose?.();
    dispose=null;
  }
  function accountChanged(account) {
    cancel();
    resetSensitive();
    identitySummary(account);
    for(const mode of ['link','login','privy']) status(mode);
  }
  function openAccount() {
    if(!sessionState.account) return;
    accountChanged(sessionState.account);
    drawer.showModal();
  }
  get('link-menu').onclick=get('account-menu').onclick=openAccount;
  get('identity-close').onclick=()=>drawer.close();
  get('privy-close').onclick=()=>modal.close();
  for(const view of [drawer,modal]) {
    view.onkeydown=e=>e.stopPropagation();
    view.oncancel=e=>{if(view.inert) e.preventDefault()};
    view.onclose=()=>{ cancel();resetSensitive(); };
  }
  bus.on('account',accountChanged);
  accountChanged(sessionState.account);
  void discover();
  function start() {
    if(sdk) return sdk;
    const signal=active.signal;
    const task=connect(config.privy_app_id).then(async client=>{
      signal.throwIfAborted();
      const close=await embeddedFrame(client);
      if(signal.aborted) { close?.();signal.throwIfAborted(); }
      dispose=close;
      return client;
    }).catch(error=>{if(sdk===task) sdk=null;throw error});
    sdk=task;
    return sdk;
  }
  // Serialize credential mutations with character selection and logout. Slow
  // provider callbacks never inherit a newer account or a different login target.
  async function submit(mode,path,fields,owner,token) {
    const login=mode==='login';
    if(sessionState.token!==token || sessionState.account?.account_id!==owner) return;
    if(login?sessionState.account:!sessionState.account) return;
    let started=false,failure;
    await run(async()=>{
      started=true;
      const result=await (login?api:request)(path,'POST',fields);
      if(sessionState.token!==token || sessionState.account?.account_id!==owner) return;
      if(!result?.session_token || !Array.isArray(result.characters) ||
        !result.account_id || (!login && result.account_id!==owner)) throw Error('wrong_account');
      if(modal.open) modal.close();
      if(login) await authenticated(result);
      else {
        const revoked=path==='auth/reset-password' || sessionState.account.is_guest;
        acceptSession(result);
        const success=refresh(revoked)!==false;
        const text=ui(path==='auth/link'?'linkedNow':'changedPassword');
        status('link',success?text:text+' Re-enter the realm to reconnect.',success);
      }
    },error=>{failure=error});
    if(failure) throw failure;
    if(!started) throw Error('busy');
  }
  async function attempt(scope,work) {
    if(active) return;
    const controller=new AbortController(), {signal}=controller;
    const token=sessionState.token, owner=sessionState.account?.account_id;
    const mode=scope==='privy'?target:scope;
    active=controller;
    const group=scope==='privy'?modal:get(scope+'-actions');
    group.setAttribute('aria-busy','true');
    status(scope,ui('checking'),true);
    try {
      const result=await work(signal);
      if(signal.aborted || !result) return;
      if(result.current_password!==undefined) await submit(mode,'auth/reset-password',result,owner,token);
      else await submit(mode,mode==='login'?'auth/privy':'auth/link',result,owner,token);
    } catch(error) {
      if(!signal.aborted) status(scope,issue(error));
    } finally {
      if(active===controller) active=null;
      group.removeAttribute('aria-busy');
    }
  }
  async function choose(scope,id) {
    if(active) return;
    if(!config && !await discover()) return status(scope,'Provider directory unavailable. Try again.');
    if(scope==='link'?!drawer.open:!!sessionState.account) return;
    if(!enabled(id)) {
      if(id==='google' && scope==='login') {
        return attempt(scope,async signal=>{
          const legacy=await api('auth/google/start');
          if(signal.aborted) return;
          if(legacy.configured) location.assign(legacy.auth_url);
          else status(scope,tr('auth_google_unconfigured'));
        });
      }
      return status(scope,ui('noProvider').replace('{provider}',names[id] ?? ui('walletTitle')));
    }
    if(id!=='privy') return attempt(scope,signal=>oauth(start,id,signal));
    target=scope;
    status(scope);
    resetSensitive();
    modal.showModal();
    challenge();
  }
  for(const mode of ['login','link']) {
    for(const id of [...Object.keys(names),'privy']) get(mode+'-'+id).onclick=()=>choose(mode,id);
  }
  get('privy-form').onsubmit=e=>{
    e.preventDefault();
    const email=get('privy-email').value.trim(),code=get('privy-code');
    return attempt('privy',async signal=>{
      const instance=await start();
      if(!code.disabled) return verifyEmail(instance,email,code.value.trim());
      await sendCode(instance,email);
      if(!signal.aborted && email===get('privy-email').value.trim()) challenge(email);
    });
  };
  get('privy-back').onclick=()=>{if(!active) challenge()};
  get('privy-wallet').onclick=()=>attempt('privy',async()=>wallet(await start()));
  get('privy-passkey').onclick=()=>attempt('privy',async()=>passkey(await start()));
  get('proof-form').onsubmit=e=>{
    e.preventDefault();
    if(get('dev-proof').hidden) return;
    const access_token=get('access-proof').value.trim(), identity_token=get('identity-proof').value.trim();
    get('access-proof').value=get('identity-proof').value='';
    return attempt('privy',()=>({access_token,provider:'privy',...(identity_token?{identity_token}:{})}));
  };
  get('reset-form').onsubmit=e=>{
    e.preventDefault();
    const current_password=get('current-password').value,new_password=get('new-password').value;
    get('current-password').value=get('new-password').value='';
    return attempt('link',()=>({current_password,new_password}));
  };
  return {discover,cancel};
}
