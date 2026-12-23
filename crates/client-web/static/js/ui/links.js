// Shared cross-reference chips. A chip always opens the exact record it names.
import { node } from '../state.js?v=32';

export const tabKeys=['bestiary','items','recipes','zones','lore'];

export function chip(label,fn,tab,id) {
  const link=node('button',label,'link-chip');
  link.onclick=fn;
  if(tab) {
    link.dataset.tab=tab;
    link.dataset.target=id;
  }
  return link;
}
export function chips(label,links) {
  const row=node('div','','link-row');
  if(label) row.append(node('small',label));
  row.append(...links);
  return row;
}

/** Every item one drop row can hand over. */
export const dropIds=d=>[...new Set([d.item_id,...(d.items ?? []).map(i=>i.id),...d.rotation ?? [],...d.pick_one ?? [],d.fallback].filter(Boolean))];

export function rate(drop) {
  const n=drop.percent ?? drop.chance_bp/100;
  return Number.isFinite(n) && n>0 && n<=100?n+'%':'Rate unavailable';
}

export function docText(doc) {
  return [doc.title,doc.place,doc.signed,doc.vow,doc.brag,doc.grudge,...(doc.pages ?? []).flatMap(p=>[p.title,p.text]),
    ...(doc.margins ?? [doc.margin]).filter(Boolean).map(m=>m.text)].filter(Boolean).join(' ');
}

// ponytail: a plain scan for the exact English names the guide prints. In other
// languages only untranslated names match. Tag the pages if that ever matters.
export function mentions(guide,text) {
  const rows=[['bestiary',guide.monsters],['bestiary',guide.families],['items',guide.items],['zones',guide.zones],['zones',guide.dungeons]];
  return rows.flatMap(([tab,list])=>(list ?? []).filter(r=>r.id!==undefined && r.name?.length>3 && text.includes(r.name))
    .map(({id,name})=>({tab,id,name})));
}

/** Filed pages which name this record. Unread pages never give themselves away. */
export function loreAbout(store,name) {
  const docs=store?.pack?.docs;
  return docs?Object.keys(docs).filter(id=>store.found(id) && docText(docs[id]).includes(name)):[];
}
export const loreChips=(store,ids,go)=>ids.map(id=>chip(store.found(id)?store.pack.docs[id].title:
  store.t('unread')+' · '+store.pack.docs[id].hint,()=>go('lore',id),'lore',id));
