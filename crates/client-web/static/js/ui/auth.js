import { get, inWorld, node, notice, realmRoster, renderAccount, sessionState, set, tr } from '../state.js?v=32';
import { acceptSession, api, errorKey, request, savedToken, storeToken } from '../api.js?v=32';
import { catalog, heroLook, studioWords } from './catalog.js?v=32';
import { creationStudio, poses, stagePreview } from './studio.js?v=32';
import { sigil, levelOf, marksOf } from './widgets.js?v=32';
import { visualGear } from './wearables.js?v=32';
import { socialAuth } from './social_auth.js?v=32';
import { preferences } from './windows.js?v=32';
import { worldSession } from '../session.js?v=32';

function realmCard(realm,ping,select) {
  const card=node('button','','realm');
  card.dataset.realm=realm.id;
  const online=realm.status==='online';
  card.disabled=!online;
  card.onclick=()=>select(realm.id);
  const vista=node('span','','vista');
  const svg=document.createElementNS('http://www.w3.org/2000/svg','svg');
  const use=document.createElementNS(svg.namespaceURI,'use');
  svg.setAttribute('aria-hidden','true');
  svg.setAttribute('viewBox','0 0 240 76');
  svg.setAttribute('preserveAspectRatio','xMidYMid slice');
  use.setAttribute('href','#vista-'+realm.id);
  svg.append(use);
  vista.append(svg);
  const title=node('span','','row');
  title.append(node('strong',realm.name),node('span',tr(online?'realm_online':'offline'),online?'online':''));
  const meta=node('span','','meta');
  for(const [key,value] of [['realm_region',realm.region],['realm_ruleset',tr('realm_'+realm.ruleset)]]) {
    const chip=node('b',value);
    chip.title=tr(key);
    meta.append(chip);
  }
  const facts=node('span','','facts');
  for(const [key,value] of [
    ['realm_population',tr('realm_pop_'+realm.population)+' ('+realm.online_count+')'],
    ['realm_ping',ping+' ms'],['realm_chars',realm.your_characters]
  ]) {
    const row=node('span','','row');
    row.append(node('span',tr(key)),node('b',value));
    facts.append(row);
  }
  card.append(vista,title,meta,node('span',tr(realm.desc_key),'description'));
  if(realm.recommended) card.append(node('span',tr('realm_recommended'),'recommended'));
  card.append(facts);
  return card;
}
function realmDirectory() {
  const grid=get('realm-grid');
  let realms=[], selectedRealm, ping;
  function select(id) {
    selectedRealm=id;
    for(const card of grid.children) card.setAttribute('aria-pressed',String(card.dataset.realm===id));
    get('realm-enter').disabled=!realms.some(r=>r.id===id && r.status==='online');
  }
  function render() {
    grid.replaceChildren(...realms.map(realm=>realmCard(realm,ping,select)));
    select(selectedRealm);
  }
  function clear() {
    realms=[];
    selectedRealm=null;
    set('current-realm','');
    set('stage-realm','');
    render();
  }
  async function refresh() {
    grid.setAttribute('aria-busy','true');
    try {
      const start=performance.now();
      const result=await request('realms');
      ping=Math.round(performance.now()-start);
      realms=result.realms;
      selectedRealm=selectedRealm ?? result.selected_realm ?? 'orelia';
      render();
    } finally { grid.removeAttribute('aria-busy'); }
  }
  async function choose() {
    const result=await request('auth/realm','POST',{realm_id:selectedRealm,create_starter:false});
    acceptSession(result);
    const active=realms.find(r=>r.id===sessionState.realmId);
    if(!active || active.id!==selectedRealm) throw 'accounts_unavailable';
    set('current-realm',active.name+' · '+active.region);
    set('stage-realm',get('current-realm').textContent);
  }
  return {render,refresh,clear,choose};
}
function deleteDialog(run,refresh) {
  const dialog=get('delete-char-modal'), input=get('delete-name');
  let target;
  dialog.oncancel=e=>{if(dialog.inert) e.preventDefault()};
  get('delete-cancel').onclick=()=>dialog.close();
  input.oninput=()=>notice('delete-note');
  get('delete-form').onsubmit=e=>{
    e.preventDefault();
    const confirm_name=input.value.trim();
    if(!target || confirm_name!==target.name.trim()) {
      notice('delete-note','err_name_mismatch');
      input.focus();
      return;
    }
    void run(async()=>{
      acceptSession(await request('character/delete','POST',{char_id:target.char_id,confirm_name}));
      dialog.close();
      refresh();
    });
  };
  return hero=>{
    target=hero;
    input.value='';
    input.placeholder=tr('chars_delete_placeholder');
    set('delete-cancel',studioWords()[3]);
    get('delete-target').replaceChildren(node('strong',hero.name),catalog.get(heroLook(hero)[0]).name()+' · '+levelOf(hero));
    notice('delete-note');
    dialog.showModal();
  };
}
function heroCard(hero,select,remove) {
  const id=heroLook(hero)[0];
  const card=node('div','','hero-card'), button=node('button','','hero-choice');
  const name=node('strong',hero.name);
  name.title=hero.name;
  button.append(sigil(id),name,node('b',levelOf(hero),'rank'),node('span',catalog.get(id).name(),'order-tag'),
    node('span',hero.xp+' '+tr('combat_xp')+' · '+marksOf(hero),'hero-wealth'));
  button.dataset.charId=hero.char_id;
  button.onclick=()=>select(hero);
  const del=node('button',tr('chars_delete_btn'),'hero-delete');
  del.setAttribute('aria-label',del.textContent+' '+hero.name);
  del.setAttribute('aria-haspopup','dialog');
  del.onclick=e=>{e.stopPropagation();remove(hero)};
  card.append(button,del);
  return card;
}
function rosterScreen(run,preview,enter) {
  const list=get('char-list'), create=get('chars-create');
  let selectedChar, charPose=0;
  const resetPose=poses('char-poses',pose=>{charPose=pose;project()});
  const remove=deleteDialog(run,()=>show(selectedChar?.char_id));
  function project() {
    if(!selectedChar) return void preview();
    void preview(heroLook(selectedChar),visualGear(selectedChar),charPose);
  }
  function highlight() {
    for(const {firstElementChild:card} of list.children) {
      card.setAttribute('aria-pressed',String(card.dataset.charId===String(selectedChar.char_id)));
    }
    get('chars-enter').hidden=get('char-stage').hidden=!selectedChar;
    if(!selectedChar) return;
    const order=catalog.get(heroLook(selectedChar)[0]);
    set('char-name',selectedChar.name);
    set('char-summary',[order.name(),levelOf(selectedChar),marksOf(selectedChar)].join(' · '));
  }
  function select(hero) {
    selectedChar=hero;
    notice('chars-note');
    highlight();
    project();
  }
  function render(id=selectedChar?.char_id) {
    const realmChars=realmRoster(), maxChars=sessionState.account.max_characters_per_realm;
    selectedChar=realmChars.find(hero=>hero.char_id===id) ??
      realmChars.find(hero=>hero.char_id===sessionState.character?.char_id) ?? realmChars[0];
    set('chars-slots',realmChars.length+' / '+maxChars);
    get('chars-empty').hidden=!!realmChars.length;
    list.replaceChildren(...realmChars.map(hero=>heroCard(hero,select,remove)));
    create.classList.toggle('primary',!realmChars.length);
    get('chars-full').hidden=realmChars.length<maxChars;
    create.disabled=realmChars.length>=maxChars;
    highlight();
  }
  function show(id=sessionState.character?.char_id) {
    document.body.dataset.screen='chars';
    notice('chars-note');
    get('roster').scrollTop=0;
    charPose=0;
    resetPose();
    render(id);
    project();
  }
  get('chars-enter').onclick=()=>run(async()=>{
    const char_id=selectedChar.char_id;
    acceptSession(await request('character/select','POST',{char_id}));
    if(sessionState.character?.char_id!==char_id) throw 'accounts_unavailable';
    await enter();
  });
  return {show,render,resume:()=>show(selectedChar?.char_id)};
}
function authTabs(register) {
  get('signin-form').hidden=register;
  get('register-form').hidden=!register;
  get('signin-tab').setAttribute('aria-pressed',String(!register));
  get('register-tab').setAttribute('aria-pressed',String(register));
  notice('auth-note');
  set('login-status','');
}
function registration(form) {
  const {username,email,password}=form.elements;
  return {username:username.value.trim(),email:email.value.trim() || null,password:password.value};
}
function authForms(run,authenticated) {
  get('screen-auth').onkeydown=e=>e.stopPropagation();
  get('signin-tab').onclick=()=>authTabs(false);
  get('register-tab').onclick=()=>authTabs(true);
  get('signin-form').onsubmit=e=>{
    e.preventDefault();
    const {identifier,password}=e.currentTarget.elements;
    void run(async()=>authenticated(await api('auth/login','POST',{
      identifier:identifier.value.trim(),password:password.value
    })));
  };
  get('register-form').onsubmit=e=>{
    e.preventDefault();
    const fields=registration(e.currentTarget);
    void run(async()=>authenticated(await api('auth/register','POST',fields)));
  };
  get('play-guest').onclick=()=>run(async()=>authenticated(await api('auth/guest','POST',{})));
}
function upgrades(game,run,roster,worldRefresh) {
  const dialog=get('upgrade-modal'), form=get('upgrade-form');
  for(const button of document.querySelectorAll('.upgrade')) button.onclick=()=>{
    if(!sessionState.account?.is_guest) return;
    notice('upgrade-note');
    dialog.showModal();
  };
  get('cancel-upgrade').onclick=()=>dialog.close();
  dialog.onclose=()=>form.reset();
  form.onsubmit=e=>{
    e.preventDefault();
    void run(async()=>{
      // An invalid bearer is treated as public registration. Check the guest first.
      const guest=await request('auth/session');
      if(!guest.is_guest || guest.account_id!==sessionState.account.account_id) throw 'accounts_unavailable';
      const result=await request('auth/register','POST',registration(form));
      if(result.account_id!==guest.account_id) throw 'accounts_unavailable';
      acceptSession(result);
      if(inWorld()) worldRefresh(true);
      dialog.close();
      if(get('system-modal').open) notice('system-note','auth_upgraded',true);
      else if(inWorld()) game.notify('auth_upgraded');
      else if(document.body.dataset.screen==='chars') {
        roster.render();
        notice('chars-note','auth_upgraded',true);
      } else notice('realm-note','auth_upgraded',true);
    });
  };
}
function transitions(showAuth) {
  const menu=get('system-modal'), upgrade=get('upgrade-modal'), deletion=get('delete-char-modal');
  const front=get('frontend');
  let pending=false;
  const notes={auth:'auth-note',realms:'realm-note',chars:'chars-note',studio:'studio-note',world:'system-note'};
  const status=()=>upgrade.open?'upgrade-note':deletion.open?'delete-note':notes[document.body.dataset.screen];
  return async (action,report)=>{
    if(pending) return;
    pending=true;
    const previous=document.body.dataset.screen;
    const modal=get('privy-modal'),account=get('identity-modal');
    const scope=modal.open?modal:account.open?account:upgrade.open?upgrade:deletion.open?deletion:menu.open?menu:front;
    notice(status());
    front.inert=scope.inert=true;
    scope.setAttribute('aria-busy','true');
    try {
      await action();
    } catch(error) {
      const key=errorKey(error);
      if(report && previous===document.body.dataset.screen && error?.message!=='invalid_session') report(error);
      else if(key==='invalid_session') showAuth(key);
      else notice(status(),key);
    } finally {
      pending=false;
      front.inert=scope.inert=false;
      scope.removeAttribute('aria-busy');
      const screen=document.body.dataset.screen;
      if(previous!==screen && screen!=='world') {
        get(screen==='auth'?'signin-tab':screen+'-title').focus({preventScroll:true});
      }
    }
  };
}
function frontend(game,loadRig,audio) {
  const directory=realmDirectory();
  const run=transitions(showAuth), preview=stagePreview(game,loadRig);
  const roster=rosterScreen(run,preview,()=>world.enter());
  const studio=creationStudio(run,preview,()=>world.enter(),roster);
  const settings=preferences(game,directory,()=>{
    if(document.body.dataset.screen==='chars') roster.render();
    if(document.body.dataset.screen==='studio') studio.render();
  });
  const world=worldSession(game,loadRig,settings,audio);
  const front=get('frontend');
  for(const id of ['screen-chars','screen-studio','delete-char-modal','ribbon']) {
    get(id).onkeydown=e=>e.stopPropagation();
  }
  function showAuth(key) {
    world.leave();
    storeToken(null);
    sessionState.account=sessionState.realmId=sessionState.character=null;
    sessionState.characters=[];
    renderAccount();
    directory.clear();
    document.body.dataset.screen='auth';
    front.scrollTop=0;
    authTabs(false);
    notice('auth-note',key,key==='auth_logged_out');
  }
  async function showRealms() {
    world.leave();
    directory.clear();
    document.body.dataset.screen='realms';
    front.scrollTop=0;
    notice('realm-note');
    await directory.refresh();
  }
  async function authenticated(result) {
    acceptSession(result);
    get('signin-form').reset();
    get('register-form').reset();
    await showRealms();
  }
  authForms(run,authenticated);
  socialAuth(run,authenticated,revoked=>{
    if(inWorld()) return world.renew(revoked);
    else if(document.body.dataset.screen==='chars') roster.render();
  });
  upgrades(game,run,roster,world.renew);
  get('realm-refresh').onclick=()=>run(directory.refresh);
  get('realm-enter').onclick=()=>run(async()=>{
    await directory.choose();
    roster.show();
  });
  get('chars-create').onclick=()=>run(studio.show);
  get('studio-back').onclick=()=>run(roster.resume);
  get('char-switch').onclick=()=>run(async()=>{
    world.leave();
    document.body.dataset.screen='chars';
    const screen=get('screen-chars');
    screen.setAttribute('aria-busy','true');
    try {
      const fresh=await request('auth/session');
      if(fresh.preferred_realm===sessionState.realmId) acceptSession(fresh);
      else await directory.choose();
    } finally {
      screen.removeAttribute('aria-busy');
      roster.show();
    }
  });
  get('chars-back').onclick=get('realm-switch').onclick=()=>run(showRealms);
  for(const button of document.querySelectorAll('.logout')) button.onclick=()=>run(async()=>{
    try { await request('auth/logout','POST'); }
    catch(error) {
      if(error.status!==401) {showAuth(errorKey(error));return}
    }
    showAuth('auth_logged_out');
  });
  const token=savedToken();
  if(!token) {front.inert=false;return}
  get('auth-card').hidden=true;
  void run(async()=>authenticated(await api('auth/session','GET',undefined,token)))
    .finally(()=>{get('auth-card').hidden=false});
}

export { frontend };
