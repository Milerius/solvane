import test from 'node:test';
import assert from 'node:assert/strict';
import { fixture, hero, html, read } from './test/fixture.mjs';
import { Privy, InMemoryCache } from './static/js/auth/privy-sdk.js?v=30';
import { names } from './static/js/templates/social.js?v=30';

const ids=['facebook','google','steam','apple','twitch','discord'];
const address='0x1234'+'b0'.repeat(16)+'abcd';
function providers(enabled=true) {
  return {providers:ids,...Object.fromEntries(ids.map(id=>[id,enabled])),password:true,guest:true,
    dev_mode:true,privy:enabled,privy_enabled:enabled,privy_app_id:enabled?'public-app':null,
    wallet:enabled,identities:[],wallet_address:null};
}
function receipt(overrides={}) {
  return {session_token:'replacement',account_id:7,characters:[hero],active_char_id:hero.char_id,
    preferred_realm:hero.realm_id,username:'Mira',email:'mira@example.org',is_guest:false,
    wallet_address:address,identities:['privy',...ids].map(provider=>({provider,
      provider_subject:'private-id',wallet_address:provider==='privy'?address:null,
      email:provider==='privy'?'private@example.org':null,linked_at_ms:11})),...overrides};
}
const submit=(get,id)=>get(id).onsubmit({preventDefault(){}});
async function launch({directory=providers(),guest=false,login=false,host='localhost'}={}) {
  const ui=await fixture(), {app,env,calls,replies,state}=ui;
  const events=[];
  Object.assign(env.location,{hostname:host,host,origin:'https://'+host});
  if(login) {
    env.document.body.dataset.screen='auth';
    state.account=state.token=null;
  } else app.acceptSession(receipt({session_token:'first',identities:[],is_guest:guest,
    username:guest?null:'Mira',wallet_address:null}));
  const connect=async appId=>{
    assert.equal(appId,'public-app');
    return {getAccessToken:async()=>'proof',getIdentityToken:async()=>'profile',
      app:{getConfig:()=>({email_auth:true})},auth:{email:{
        sendCode:async email=>events.push(['otp',email]),
        loginWithCode:async (...args)=>events.push(args)
      }}};
  };
  replies.push(directory);
  calls.length=0;
  const run=async(action,report)=>{ try {await action()} catch(error){report(error)} };
  const flow=app.socialAuth(run,result=>{events.push('login');app.acceptSession(result)},value=>events.push(value),connect);
  await flow.discover();
  return {...ui,events,flow};
}
test('both credential tabs share one ordered launcher and a self-hosted, on-demand SDK',async()=>{
  assert.deepEqual(Object.keys(names),ids);
  for(const scope of ['login','link']) {
    const order=ids.map(id=>html.indexOf('id="'+scope+'-'+id+'"'));
    assert.ok(order[0]>html.indexOf('id="register-form"'));
    assert.deepEqual(order,[...order].sort((a,b)=>a-b));
    assert.ok(order.at(-1)<html.indexOf('id="'+scope+'-privy"'));
  }
  assert.match(read('static/js/auth/privy.js'),/await import\('\.\/privy-sdk\.js\?v=30'\)/);
  assert.match(read('static/js/auth/return.js'),/history\.replaceState/);
  const sdk=new Privy({appId:'test-app',storage:new InMemoryCache(),sessions:{cookieWriteBehavior:'never'}});
  for(const method of [sdk.auth.email.loginWithCode,sdk.auth.oauth.generateURL,sdk.auth.oauth.loginWithCode,
    sdk.auth.siwe.init,sdk.auth.siwe.loginWithSiwe,sdk.auth.passkey.loginWithPasskey,sdk.getIdentityToken]) {
    assert.equal(typeof method,'function');
  }
});
test('unconfigured buttons explain availability without sending login proofs or opening an empty dialog',async()=>{
  const {get,calls,replies}=await launch({login:true,directory:providers(false)});
  for(const id of [...ids,'privy']) {
    if(id==='google') replies.push({configured:false});
    await get('login-'+id).click();
    assert.ok(get('login-status').textContent.length>12,id);
    assert.equal(get('privy-modal').open,false);
  }
  assert.deepEqual(calls.map(c=>c.url),['/api/auth/providers','/api/auth/google/start']);
  assert.ok(calls.every(c=>!c.auth && c.method==='GET'));
  assert.ok(get('dev-proof').hidden);
});
test('OTP login sends exactly the two signed tokens to the public exchange and requests an embedded wallet',async()=>{
  const {get,events,calls,replies,state}=await launch({login:true});
  await get('login-privy').click();
  assert.ok(get('privy-modal').open);
  get('privy-email').value=' mira@example.org ';
  await submit(get,'privy-form');
  assert.equal(get('privy-email').readOnly,true);
  assert.equal(get('code-label').hidden,false);
  get('privy-code').value='731045';
  replies.push(receipt());
  await submit(get,'privy-form');
  assert.equal(get('privy-modal').open,false);
  assert.equal(get('privy-code').value,'');
  assert.equal(state.token,'replacement');
  assert.deepEqual(events,[['otp','mira@example.org'],['mira@example.org','731045','login-or-sign-up',
    {embedded:{ethereum:{createOnLogin:'users-without-wallets'}}}],'login']);
  assert.deepEqual(calls.at(-1),{method:'POST',url:'/api/auth/privy',auth:undefined,
    body:{provider:'privy',access_token:'proof',identity_token:'profile'}});
});
test('linked methods expose only provider names and copy the verified session wallet',async t=>{
  const {app,get}=await launch();
  const addresses=[];
  Object.defineProperty(navigator,'clipboard',{value:{writeText:async text=>addresses.push(text)},configurable:true});
  t.after(()=>delete navigator.clipboard);
  app.acceptSession(receipt());
  get('account-menu').click();
  assert.ok(get('identity-modal').open);
  for(const scope of ['account','menu']) {
    assert.equal(get(scope+'-wallet').textContent,'0x1234...abcd');
    assert.doesNotMatch(get(scope+'-badges').textContent,/private/);
    for(const id of ids) {
      assert.ok(get(scope+'-badges').textContent.includes(names[id]));
      assert.ok(get('link-'+id).disabled);
    }
    await get(scope+'-copy').click();
  }
  assert.deepEqual(addresses,[address,address]);
  app.acceptSession(receipt({wallet_address:'0xshort'}));
  assert.ok(get('menu-copy').hidden);
  assert.equal(get('menu-wallet').textContent,'');
  assert.equal(get('menu-copy-status').textContent,'');
});
test('guest upgrade uses the active bearer and rotates it on the same account only',async()=>{
  const {get,replies,calls,state,events}=await launch({guest:true});
  get('link-menu').click();
  assert.ok(get('password-options').hidden);
  await get('link-privy').click();
  assert.equal(get('dev-proof').hidden,false);
  for(const id of [9,7]) {
    get('access-proof').value='signed';
    get('identity-proof').value='linked';
    replies.push(receipt({account_id:id}));
    await submit(get,'proof-form');
    if(id===9) {
      assert.equal(state.token,'first');
      assert.match(get('privy-status').textContent,/account changed/);
    }
    assert.equal(get('access-proof').value,'');
    assert.equal(get('identity-proof').value,'');
  }
  assert.deepEqual(calls.at(-1),{url:'/api/auth/link',method:'POST',auth:'Bearer first',
    body:{access_token:'signed',identity_token:'linked',provider:'privy'}});
  assert.equal(state.token,'replacement');
  assert.equal(state.account.account_id,7);
  assert.deepEqual(events,[true]);
});
test('a late provider response never links to the next signed-in character',async()=>{
  const {get,app,replies,events,state}=await launch();
  get('link-menu').click();
  await get('link-privy').click();
  get('access-proof').value='signed';
  let release;
  replies.push(new Promise(resolve=>{release=resolve}));
  const pending=submit(get,'proof-form');
  await Promise.resolve();
  app.acceptSession(receipt({session_token:'next',account_id:8}));
  release(receipt());
  await pending;
  assert.equal(state.token,'next');
  assert.equal(state.account.account_id,8);
  assert.deepEqual(events,[]);
});
test('local proof controls stay hidden off localhost and in production',async()=>{
  for(const option of [{host:'example.org'},{directory:{...providers(),dev_mode:false}}]) {
    const {get,calls}=await launch(option);
    get('link-menu').click();
    await get('link-privy').click();
    assert.ok(get('dev-proof').hidden);
    await submit(get,'proof-form');
    assert.equal(calls.length,1);
  }
});
test('invalid current password stays inline, success adopts the rotated session and reconnects',async()=>{
  const {get,replies,events,state,calls}=await launch();
  get('link-menu').click();
  for(const reply of [Object.assign(Error('invalid_credentials'),{status:401}),receipt()]) {
    get('current-password').value='before';
    get('new-password').value='after';
    replies.push(reply);
    await submit(get,'reset-form');
    assert.equal(get('current-password').value+get('new-password').value,'');
    assert.deepEqual(calls.at(-1),{url:'/api/auth/reset-password',auth:'Bearer first',method:'POST',
      body:{current_password:'before',new_password:'after'}});
    if(reply instanceof Error) {
      assert.match(get('link-status').textContent,/incorrect/);
      assert.equal(state.token,'first');
    }
  }
  assert.deepEqual(events,[true]);
  assert.equal(state.token,'replacement');
  assert.equal(get('link-status').textContent,'Password changed.');
});
test('SIWE signs only the Privy challenge and exchanges signed proof without a client wallet hint',async()=>{
  const {app}=await launch();
  const methods=[];
  const provider={request:async({method,params})=>{
    methods.push(method);
    if(method==='eth_requestAccounts') return [address];
    if(method==='eth_chainId') return '0x1';
    assert.deepEqual(params,['0x74657374',address]);
    return 'sig';
  }};
  const result=await app.wallet({app:{getConfig:()=>({wallet_auth:true})},
    auth:{siwe:{init:async(external,host,origin)=>{
      assert.equal(external.chainId,'eip155:1');
      assert.equal(host,'localhost');assert.equal(origin,'https://localhost');
      return {message:'test'};
    },loginWithSiwe:async(sig,external,message)=>{
      assert.equal(sig,'sig');assert.equal(external.address,address);assert.equal(message,'test');
    }}},getAccessToken:async()=>'signed',getIdentityToken:async()=>null},provider);
  assert.deepEqual(methods,['eth_requestAccounts','eth_chainId','personal_sign']);
  assert.deepEqual(result,{access_token:'signed',provider:'privy'});
});
test('OAuth restricts callbacks to the matching popup and origin, then delegates code and state to Privy',async()=>{
  const {app,env}=await launch();
  const events=[];
  const popup={location:{replace(url){
    assert.equal(url,'https://accounts.example.org/');
    const data={type:'privy-return',code:'wrong',state:'bad'};
    const origin=env.location.origin;
    const message=env.window.onmessage;
    message({source:popup,origin:'https://example.org',data});
    message({source:{},origin,data});
    message({source:popup,origin,data:{...data,code:'abc',state:'ok'}});
  }},close(){events.push('closed')}};
  env.window.removeEventListener=()=>{};
  env.window.open=()=>popup;
  const sdk={app:{getConfig:()=>({google_oauth:true,custom_oauth_providers:[
    {enabled:true,provider:'custom:steam'},{enabled:false,provider:'custom:facebook'}]})},
    auth:{oauth:{generateURL:async(name,uri)=>{
      assert.equal(name,'google');assert.match(uri,/\/auth\/return.html$/);
      return {url:'https://accounts.example.org/'};
    },loginWithCode:async(code,state,name)=>events.push([code,state,name])}},
    getAccessToken:async()=>'ok',getIdentityToken:async()=>'identity'};
  assert.equal(app.providerID(sdk,'steam'),'custom:steam');
  assert.equal(app.providerID(sdk,'facebook'),undefined);
  assert.deepEqual(await app.oauth(async()=>sdk,'google',new AbortController().signal),
    {access_token:'ok',identity_token:'identity',provider:'google'});
  assert.deepEqual(events,[['abc','ok','google'],'closed']);
});
