// Tab 5 and the page reader. Pages come from /api/lore/pack, never from code.
import { node, sessionState } from '../state.js?v=32';
import { ornament, trivet } from './ornaments.js?v=32';
import { chip, chips, docText, mentions } from './links.js?v=32';

export const shelves=['cases','chronicles','orders','notices','cast'];
const prefixes={L:'cases',scroll:'cases',tome:'cases',era:'chronicles',frontier:'chronicles',codex:'orders',notice:'notices',dossier:'cast'};
export const shelfOf=id=>prefixes[/^L\d/.test(id)?'L':id.split('_')[0]];
export const leaves=Array.from({length:15},(_,i)=>'L'+String(i+1).padStart(2,'0'));
const charts={frontier_frostspire:'rimehold',frontier_cinderreach:'rimehold',frontier_four_lantern:'vaelen_koi',frontier_mistveil:'coralis'};
const resting=new Set(['codex_chronoseer','codex_oathbroker']);
const crests={dossier_trivet:'trivet_three_foot',dossier_comfort:'comfort_wax_seal'};
// The errand after which each shore has met Trivet. Later shores stay blank.
const met=[null,'Q1.1','Q2.2','Q2.4'];

const home=(store,id)=>store.pack.sites?.find(s=>s.docs.includes(id));
const zoneOf=(store,id)=>{
  const site=home(store,id);
  return charts[id] ?? (site && (site.space==='Dawnbreak'?'dawnbreak':'valdoria'));
};
export const zoneDocs=(store,zone)=>store?.pack?Object.keys(store.pack.docs).filter(id=>zoneOf(store,id)===zone):[];

/** Letters for the fifteen hooks. A hook gives its share only with its leaf. */
export function railLetters(phrase,found) {
  const letters=[...phrase].filter(c=>/\p{L}/u.test(c)), n=letters.length;
  return leaves.map((id,i)=>found(id)?letters.slice(Math.floor(i*n/15),Math.floor((i+1)*n/15)).join(''):null);
}

function pager(t,sheets,paint) {
  // Unopened sheets are skipped, so a gap never strands the reader.
  const box=node('div','','lore-sheets'), body=node('div','','lore-body'), nav=node('div','','lore-turn');
  const open=sheets.map((s,i)=>s?i:-1).filter(i=>i>=0);
  let at=0;
  function show(focus) {
    body.replaceChildren(...paint(sheets[open[at]]));
    const back=node('button','‹'), next=node('button','›');
    back.setAttribute('aria-label',t('previous'));
    next.setAttribute('aria-label',t('next'));
    back.disabled=at===0;
    next.disabled=at===open.length-1;
    back.onclick=()=>{at--;show('back')};
    next.onclick=()=>{at++;show('next')};
    nav.replaceChildren(back,node('span',t('page',{n:open[at]+1})+' / '+sheets.length),next);
    if(focus) (focus==='next' && !next.disabled || back.disabled?next:back).focus({preventScroll:true});
  }
  show();
  box.append(body);
  if(sheets.length>1) box.append(nav);
  return box;
}
const prose=page=>[...page.title?[node('h4',page.title)]:[],...page.text.split('\n').map(line=>node('p',line))];

function experts(store,doc) {
  const list=node('div','','lore-experts'), m=sessionState.character?.milestones ?? {};
  list.append(node('h4',store.t('experts')));
  doc.experts.forEach((e,i)=>{
    const known=i===0 || met[i] && m['quest_done:'+met[i]], row=node('div','');
    row.append(node('strong',e.shore),...known?[node('small',e.expert),node('p',e.verdict),node('small',store.t('holds',{name:e.holds}))]:
      [node('small',store.t('expert_blank'))]);
    list.append(row);
  });
  return list;
}

/** One filed page, with its hands, seals and page turns. */
export function reading(store,id) {
  const {t,pack}=store, doc=pack.docs[id], box=node('div','','lore-leaf');
  if(crests[id]) box.append(id==='dossier_trivet'?trivet(store.book?.active_trivet_hat_id):ornament(crests[id]));
  if(resting.has(id)) box.append(node('small',t('on_leave')));
  for(const key of ['vow','brag','grudge']) if(doc[key]) {
    const line=node('p','','lore-oath');
    line.append(node('small',t(key)),doc[key]);
    box.append(line);
  }
  box.append(pager(t,doc.pages,prose));
  for(const m of doc.margins ?? [doc.margin]) if(m) {
    const margin=node('blockquote',m.text);
    margin.append(node('small',m.hand));
    box.append(margin);
  }
  if(doc.signed) box.append(node('small',t('signed')+' · '+doc.signed));
  if(doc.experts) box.append(experts(store,doc));
  if(pack.untranslated?.includes(id)) box.append(node('small',t('english_only')));
  return box;
}

function card(id,label,title,known) {
  const box=node('article','','folio-card lore-card');
  box.dataset.lore=id;
  box.dataset.state=known?'found':'unread';
  if(label) box.append(node('small',label));
  if(title) box.append(node('h3',title));
  return box;
}

function docCard(store,guide,id,{go,locate}) {
  const doc=store.pack.docs[id], known=store.found(id), site=home(store,id), zone=zoneOf(store,id);
  const box=card(id,known?doc.place:store.t('unread'),known && doc.title,known), links=[];
  box.haystack=docText(doc);
  if(known) box.append(reading(store,id));
  else box.append(node('p',doc.hint));
  const z=guide.zones.find(z=>z.id===zone);
  if(z) links.push(chip(z.name,()=>go('zones',z.id),'zones',z.id));
  if(known) for(const m of mentions(guide,docText(doc))) {
    if(m.id!==zone) links.push(chip(m.name,()=>go(m.tab,m.id),m.tab,m.id));
  }
  // Hall shelves have no place on the continent chart, so they name their shelf.
  if(site && locate && site.space!=='ShrineInterior') {
    const name=store.pack.places[site.id];
    links.push(chip('⌖ '+name,()=>locate({zone_id:site.space==='Dawnbreak'?'dawnbreak':'valdoria',goal:{x:site.x,z:site.z,name}})));
  } else if(site) links.push(node('small',store.t('where')+' · '+store.pack.places[site.id]));
  if(links.length) box.append(chips('',links));
  return box;
}

function rail(store) {
  const {t,found}=store, letters=railLetters(t('rail'),found), n=letters.filter(l=>l!==null).length;
  const box=node('section','','lore-rail wide'), hooks=node('div','','lore-hooks');
  hooks.setAttribute('role','img');
  hooks.setAttribute('aria-label',t('rail_label')+' · '+t('found',{n,total:15}));
  hooks.append(...letters.map(l=>node('b',l ?? '·',l===null?'hook':'hook gilt')));
  box.append(hooks,node('small',n?t('found',{n,total:15}):t('rail_blank')));
  if(n<15) return box;
  const turn=node('button',t('turn_over')), back=node('div','','lore-reverse');
  back.hidden=true;
  back.append(node('h4',t('register')),node('p',t('reverse')));
  turn.setAttribute('aria-expanded','false');
  turn.onclick=()=>{
    back.hidden=!back.hidden;
    turn.textContent=t(back.hidden?'turn_over':'turn_back');
    turn.setAttribute('aria-expanded',String(!back.hidden));
  };
  box.append(turn,back);
  return box;
}

function scroll(store,id,go) {
  const {t,found}=store, s=store.pack.scrolls[id], n=s.needs.filter(found).length, known=n===s.needs.length;
  const box=card(id,known?s.place:t('unread'),known && s.title,known);
  if(known) box.append(node('p',s.text),node('small',s.note));
  else box.append(node('p',t('found',{n,total:s.needs.length})));
  box.append(chips('',s.needs.map((leaf,i)=>chip(found(leaf)?store.pack.docs[leaf].title:t('unread')+' '+(i+1),()=>go('lore',leaf),'lore',leaf))));
  return box;
}
function tome(store,id) {
  const {t,found}=store, book=store.pack.tomes[id], sheets=book.pages.map(p=>found(p.leaf)?p:null);
  const n=sheets.filter(Boolean).length, box=card(id,n?book.place:t('unread'),n && book.title,!!n);
  box.haystack=[book.title,book.note,...sheets.filter(Boolean).flatMap(p=>[p.title,p.text])].join(' ');
  if(n) box.append(node('small',book.note),pager(t,sheets,prose));
  if(n<sheets.length) box.append(node('p',t('missing_page')+' '+t('found',{n,total:sheets.length})));
  return box;
}

const heading=text=>node('h3',text,'lore-heading wide');
function sections(store,guide,ctx) {
  const {t,pack}=store, docs=prefix=>Object.keys(pack.docs).filter(id=>id.startsWith(prefix));
  const page=id=>[id,()=>docCard(store,guide,id,ctx)];
  return {
    cases:[
      ...[...'ABCDE'].map((name,i)=>[t('case',{name}),leaves.slice(i*3,i*3+3).map(page)]),
      [t('scrolls'),Object.keys(pack.scrolls).map(id=>[id,()=>scroll(store,id,ctx.go)])],
      [t('tomes'),Object.keys(pack.tomes).map(id=>[id,()=>tome(store,id)])]],
    chronicles:[[t('eras'),docs('era_').map(page)],[t('frontier'),docs('frontier_').map(page)]],
    orders:[[t('orders'),docs('codex_').map(page)]],
    notices:[[t('notices'),docs('notice_').map(page)]],
    cast:[[t('cast'),docs('dossier_').map(page)]]
  };
}

/** Cards for the chosen shelves. A search only ever looks inside filed pages. */
export function grimoire(store,guide,{search='',selected=new Set(),go,locate}) {
  if(!store?.pack) {
    const retry=node('button',store?.t('retry') ?? 'Try again');
    retry.onclick=()=>store?.sheet();
    return [node('p',store?.t('loading') ?? ''),retry];
  }
  const out=[], groups=sections(store,guide,{go,locate});
  for(const shelf of shelves) {
    if(selected.size && !selected.has(shelf)) continue;
    if(shelf==='cases' && !search) out.push(rail(store));
    for(const [name,rows] of groups[shelf]) {
      const cards=rows.map(([,make])=>make()).filter(el=>!search ||
        el.dataset.state==='found' && (el.haystack ?? el.textContent).toLowerCase().includes(search));
      if(cards.length) out.push(heading(name),...cards);
    }
  }
  if(!out.length) out.push(node('p',store.t('no_match')));
  return out;
}
