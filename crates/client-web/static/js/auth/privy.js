// The Solvane session outlives the Privy proof. Keep SDK credentials in memory only.
const options={embedded:{ethereum:{createOnLogin:'users-without-wallets'}}};
export const evmAddress=value=>typeof value==='string' && /^0x[0-9a-f]{40}$/i.test(value);
// Legacy embedded wallets use the SDK's isolated secure context. A current
// user-controlled server wallet app needs no frame or postMessage listener.
export async function embeddedFrame(sdk) {
  if(sdk.app.getConfig()?.embedded_wallet_config?.mode!=='legacy-embedded-wallets-only') return;
  const url=new URL(await sdk.embeddedWallet.getURLAsync());
  if(url.protocol!=='https:') throw Error('wallet_disabled');
  const frame=document.createElement('iframe');
  frame.title='Privy';
  frame.hidden=true;
  const receive=event=>{
    if(event.source!==frame.contentWindow || event.origin!==url.origin) return;
    let message=event.data;
    if(typeof message==='string') {
      try { message=JSON.parse(message); } catch { return; }
    }
    if(message && typeof message.event==='string') sdk.embeddedWallet.onMessage(message);
  };
  sdk.setMessagePoster({
    postMessage:message=>frame.contentWindow?.postMessage(message,url.origin),
    reload:()=>{frame.src=url.href}
  });
  window.addEventListener('message',receive);
  frame.src=url.href;
  document.body.append(frame);
  return ()=>{
    window.removeEventListener('message',receive);
    frame.remove();
  };
}
export async function connectPrivy(appId) {
  const {Privy,InMemoryCache}=await import('./privy-sdk.js?v=30');
  const sdk=new Privy({appId,storage:new InMemoryCache(),sessions:{cookieWriteBehavior:'never'}});
  await sdk.initialize();
  return sdk;
}
export function providerID(sdk,name) {
  const config=sdk.app.getConfig();
  if(config?.[name+'_oauth']===true) return name;
  return config?.custom_oauth_providers?.find(entry=>entry.enabled && (
    entry.provider==='custom:'+name || entry.provider_display_name?.toLowerCase()===name
  ))?.provider;
}
// OAuth validation (PKCE, state and code exchange) belongs to the Privy SDK. The
// callback may hand a short-lived code only to this origin and this popup's opener.
function waitForCode(popup,url,signal) {
  return new Promise((resolve,reject)=>{
    const deadline=Date.now()+180000;
    function finish(value) {
      window.removeEventListener('message',onMessage);
      signal.removeEventListener('abort',cancel);
      clearInterval(timer);
      if(value) resolve(value);
      else reject(Error('canceled'));
    }
    function cancel() { finish(); }
    function onMessage({origin,source,data}) {
      if(origin!==location.origin || source!==popup || data?.type!=='privy-return') return;
      if(data.code && data.state && typeof data.code==='string' && typeof data.state==='string') finish(data);
      else cancel();
    }
    const timer=setInterval(()=>{if(popup.closed || Date.now()>deadline) cancel()},500);
    window.addEventListener('message',onMessage);
    signal.addEventListener('abort',cancel,{once:true});
    try { popup.location.replace(url); }
    catch { cancel(); }
  });
}
export async function oauth(start,name,signal) {
  const popup=window.open('about:blank','_blank','popup,width=520,height=720');
  if(!popup) throw Error('popup_blocked');
  try {
    const sdk=await start();
    signal.throwIfAborted();
    const id=providerID(sdk,name);
    if(!id) throw Error('provider_disabled');
    const redirect=new URL('./return.html',import.meta.url).href;
    const {url}=await sdk.auth.oauth.generateURL(id,redirect);
    signal.throwIfAborted();
    if(new URL(url).protocol!=='https:') throw Error('provider_disabled');
    const {code,state}=await waitForCode(popup,url,signal);
    await sdk.auth.oauth.loginWithCode(code,state,id,undefined,'login-or-sign-up',options);
    // Custom OAuth integrations prove the Privy subject. The server independently
    // selects supported linked provider names from the signed identity profile.
    return proof(sdk,id===name?name:'privy');
  } finally { popup.close(); }
}
export async function proof(sdk,provider='privy') {
  const access_token=await sdk.getAccessToken();
  const identity_token=await sdk.getIdentityToken();
  if(!access_token) throw Error('invalid_privy_token');
  return {access_token,provider,...(identity_token?{identity_token}:{})};
}
export async function sendCode(sdk,email) {
  if(sdk.app.getConfig()?.email_auth===false) throw Error('email_disabled');
  await sdk.auth.email.sendCode(email);
}
export async function verifyEmail(sdk,email,code) {
  await sdk.auth.email.loginWithCode(email,code,'login-or-sign-up',options);
  return proof(sdk);
}
export async function passkey(sdk) {
  if(!globalThis.PublicKeyCredential?.parseRequestOptionsFromJSON ||
    !PublicKeyCredential.prototype.toJSON || !sdk.app.getConfig()?.passkey_auth) throw Error('passkey_disabled');
  const {options:request,relying_party}=await sdk.auth.passkey.generateAuthenticationOptions();
  const publicKey=PublicKeyCredential.parseRequestOptionsFromJSON(request);
  const credential=await navigator.credentials.get({publicKey});
  await sdk.auth.passkey.loginWithPasskey(credential.toJSON(),request.challenge,relying_party,options);
  return proof(sdk);
}
export async function wallet(sdk,provider=window.ethereum) {
  if(!provider?.request) throw Error('wallet_missing');
  if(sdk.app.getConfig()?.wallet_auth===false) throw Error('wallet_disabled');
  const [address]=await provider.request({method:'eth_requestAccounts'});
  const network=await provider.request({method:'eth_chainId'});
  if(!evmAddress(address) || !/^0x[0-9a-f]+$/i.test(network)) throw Error('invalid_wallet');
  const external={address,chainId:'eip155:'+BigInt(network),connectorType:'injected'};
  const {message}=await sdk.auth.siwe.init(external,location.host,location.origin);
  const bytes=new TextEncoder().encode(message);
  const hex='0x'+Array.from(bytes,n=>n.toString(16).padStart(2,'0')).join('');
  const signature=await provider.request({method:'personal_sign',params:[hex,address]});
  await sdk.auth.siwe.loginWithSiwe(signature,external,message,'login-or-sign-up',options);
  return proof(sdk);
}
