import { renderAccount, sessionKey, sessionState } from './state.js?v=32';

const request=(path,method,body)=>api(path,method,body,sessionState.token);
// A stale bearer would deny a public read during entry or reconnection.
export const publicData=path=>api(path,'GET',undefined,undefined,12000);
// Use only for reads or operations that reconcile an unknown server outcome.
export const timedRequest=(path,method,body)=>api(path,method,body,sessionState.token,12000);
async function api(path,method='GET',body,token,timeout,cache='no-store') {
  const headers={'Content-Type':'application/json'};
  if(token) headers.Authorization='Bearer '+token;
  const signal=timeout ? globalThis.AbortSignal?.timeout?.(timeout) : undefined;
  const res=await fetch('/api/'+path,{method,headers,body:JSON.stringify(body),cache,signal});
  if(!res.ok) throw Object.assign(new Error(await res.text()),{status:res.status});
  return res.json();
}
const itemsById=new Map();
let recipes=[], pendingCatalog;
export let catalogRev;
export const requestId=()=>String(BigInt(Date.now())*1000000n+BigInt(crypto.getRandomValues(new Uint32Array(1))[0]%1000000));
export let workshopRecipes=[], stations=[], equipmentSets=[], professions=[];
export const professionProgress=character_id=>request('professions?character_id='+character_id);
export const craftItem=(character_id,recipe_id,station_id)=>request('craft','POST',{character_id,recipe_id,station_id,
  ...(recipe_id.includes('/')?{request_id:requestId(),catalog_rev:catalogRev}:{})});
function loadCatalog() {
  if(!pendingCatalog) pendingCatalog=publicData('catalog').then(data=>{
    for(const item of data.items) itemsById.set(item.id,item);
    recipes=data.recipes;
    workshopRecipes=data.workshop_recipes ?? [];
    stations=data.workshops ?? [];
    catalogRev=data.catalog_rev;
    equipmentSets=data.panoplies ?? data.equipment_sets ?? [];
    professions=data.professions ?? [];
    return recipes;
  }).catch(error=>{
    pendingCatalog=null;
    throw error;
  });
  return pendingCatalog;
}
// Start alongside the world assets. On a network failure world entry can retry.
void loadCatalog().catch(error=>console.warn('Catalog unavailable',error));
export let residents=[], workshops=[], crypt={}, storySteps=[], stands={};
export async function dungeonAccess(id) {
  const data=await request('dungeons?character_id='+id);
  if(data.character_id!==id) throw new Error('invalid_session');
  return data;
}
let actQuests=[], pendingQuests;
function loadQuests() {
  pendingQuests ??= publicData('quests').then(({quests,npcs=[],workshops:stations=[],silent_crypt={},story_steps=[],stands:links={},belfry={}})=>{
    storySteps=story_steps;
    stands={...links,hatch:belfry};
    residents=npcs;
    workshops=stations;
    crypt=silent_crypt;
    actQuests=quests;
    return quests;
  }).catch(error=>{
    pendingQuests=null;
    throw error;
  });
  return pendingQuests;
}
void loadQuests().catch(error=>console.warn('Chronicles unavailable',error));
function savedToken() {
  try { return localStorage.getItem(sessionKey) || localStorage.getItem('valdoria.session'); }
  catch { return null; }
}
function storeToken(token) {
  sessionState.token=token;
  try {
    if(token) localStorage.setItem(sessionKey,token);
    else localStorage.removeItem(sessionKey);
    localStorage.removeItem('valdoria.session');
  } catch { /* Storage restrictions leave this session in memory only. */ }
}
function acceptSession({session_token,characters,active_char_id,preferred_realm,...account}) {
  storeToken(session_token);
  sessionState.account=account;
  sessionState.characters=characters;
  sessionState.realmId=preferred_realm;
  sessionState.character=characters.find(c=>c.char_id===active_char_id) ?? null;
  renderAccount();
}
function rememberHero(hero) {
  const roster=sessionState.characters;
  const index=roster.findIndex(c=>c.char_id===hero.char_id);
  if(index===-1) roster.push(hero);
  else roster[index]=hero;
  sessionState.character=hero;
  sessionState.account.active_char_by_realm[hero.realm_id]=hero.char_id;
}
const identityErrors=new Set(['invalid_credentials','username_taken','email_taken',
  'invalid_username','invalid_email','weak_password','name_taken','name_mismatch','roster_full']);
function errorKey(error) {
  if(identityErrors.has(error.message)) return 'err_'+error.message;
  if(['invalid_name','invalid_appearance','network_error'].includes(error.message)) return error.message;
  if(error.status===401) return 'invalid_session';
  if(error==='stream_error') return error;
  if(error.status || error==='accounts_unavailable') return 'accounts_unavailable';
  return 'network_error';
}

function connectWorld() {
 const scheme=location.protocol==='https:'?'wss:':'ws:';
 return new WebSocket(scheme+'//'+location.host+'/ws/world',
   ['world.v8','session.'+sessionState.token]);
}

export { acceptSession, actQuests, api, connectWorld, errorKey, itemsById, loadCatalog, loadQuests, recipes, rememberHero, request, savedToken, storeToken };

let pendingIsland;
export function loadIslandMeta() {
  pendingIsland ??= publicData('zone-meta/dawnbreak').catch(error=>{
    pendingIsland=undefined;
    throw error;
  });
  return pendingIsland;
}

let pendingMainland;
// A large map is worth keeping. The server answers 304 while it is unchanged.
export function loadMainlandMeta() {
  pendingMainland ??= api('zone-meta/continent','GET',undefined,undefined,30000,'no-cache').then(meta=>{
    const cells=meta.grid_width*meta.grid_depth;
    if(!(meta.grid_width>0 && meta.grid_depth>0 && meta.cell_size>0 && meta.surfaces?.length===cells)) throw new Error('invalid map');
    return meta;
  }).catch(error=>{
    pendingMainland=undefined;
    throw error;
  });
  return pendingMainland;
}

let guide;
export function loadGuide() {
  return guide ??= publicData('encyclopedia').catch(error=>{
    guide=undefined;
    throw error;
  });
}

const books=new Map();
/** Grimoire and prestige copy for one language. A failed read can be retried. */
export function loadLore(code) {
  if(!books.has(code)) books.set(code,publicData('lore/pack/'+code).catch(error=>{
    books.delete(code);
    throw error;
  }));
  return books.get(code);
}
