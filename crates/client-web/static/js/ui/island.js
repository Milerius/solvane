import { bus, get, move, node, set, sessionState } from '../state.js?v=32';
import { actQuests, loadIslandMeta, residents, workshops } from '../api.js?v=32';

const done=(q,hero)=>hero.milestones['quest_done:'+q.id]===1;
export const available=(q,hero)=>!done(q,hero) && (!q.prereq || hero.milestones['quest_done:'+q.prereq]);
export const evidence=(q,hero)=>(q.evidence??[]).every(([key,min])=>(hero.milestones[key]??0)>=min);
export const humanize=key=>key.split('_').map(part=>part[0].toUpperCase()+part.slice(1)).join(' ');
const name=key=>residents.find(n=>n.key===key)?.name ?? humanize(key);
export const residentKeys=['elder_bellkeeper','miller','herbalist','forester','smith','tailor','drill_guide','crypt_keeper','innkeeper','merchant'];

function svg(tag,attrs={},text) {
  const el=document.createElementNS('http://www.w3.org/2000/svg',tag);
  for(const [key,value] of Object.entries(attrs)) el.setAttribute(key,value);
  if(text) el.textContent=text;
  return el;
}

// Each horizontal run becomes one rectangle. The same paths feed both SVG views.
export function surfacePaths({grid_width:w,grid_depth:h,surfaces},code=i=>surfaces[i]) {
  const paths={};
  for(let row=0;row<h;row++) {
    for(let i=0,j;i<w;i=j) {
      const key=code(row*w+i);
      for(j=i+1;j<w && code(row*w+j)===key;j++);
      paths[key]=(paths[key] ?? '')+'M'+i+' '+row+'h'+(j-i)+'v1H'+i+'Z';
    }
  }
  return paths;
}
function terrain(meta,point) {
  const {cell_size,origin_x:x,origin_z:z}=meta, paths=surfacePaths(meta);
  const layer=get('isle-terrain');
  layer.setAttribute('transform',point({x,z})+' scale('+10*cell_size+')');
  const colors=['','#438572','#beac77','#d7904d','#237688','#935d43'];
  for(let i=1;i<colors.length;i++) {
    const path=svg('path',{d:paths[i] ?? '',fill:colors[i]});
    if(i===4) path.append(svg('title',{},'Sun-Dew Brook and Cascade Plunge Pool'));
    layer.append(path);
  }
}

const pins=new Map();
export const residentPin=key=>pins.get(key);
function landmarks(meta,point) {
  pins.clear();
  const sites=get('isle-sites');
  function add(p,label,shape,attributes={}) {
    const g=svg('g',{transform:point(p),...attributes});
    g.append(svg('title',{},label),shape);
    sites.append(g);
    if(attributes.id) pins.set(attributes.id,g);
  }
  for(const n of meta.harvest_sites) add(n.stand,humanize(n.resource),svg('circle',{
    r:8,fill:n.protected_sample?'#ffe689':'#b4e17d',stroke:'#214429','stroke-width':3}),{class:'harvest'});
  for(const n of meta.npcs) add(n.stand,name(n.key),svg('circle',{r:14}),{id:n.key,class:'resident'});
  for(const w of meta.workshops) add(w.stand,humanize(w.key),svg('path',{d:'M0-17L17 0 0 17 -17 0Z'}),{class:'workshop'});
  for(const p of meta.points_of_interest.waterfalls) {
    add(p,'Twin Waterfalls',svg('path',{d:'M-16-18Q-28 0-16 20M0-18Q-12 0 0 20M16-18Q4 0 16 20',
      fill:'none',stroke:'#c8faff','stroke-width':7}),{class:'falls'});
  }
  add(meta.silent_crypt.entrance.stand,'Silent Crypt',svg('path',{
    d:'M-23 19V-4A23 23 0 0 1 23-4V19H10V-4A10 10 0 0 0-10-4V19Z',fill:'#251d43',stroke:'#d6c3ff','stroke-width':5}),{class:'crypt'});
  add(meta.dawn_skiff_pier.stand,'Dawn-Skiff Pier',svg('text',{y:15,fill:'#fff1c0',stroke:'#132a37','stroke-width':7},'⚓'),{class:'pier'});
}

// Routes and the active chart beacon must use the same stand, including
// the raw material stop before an errand can be taken to its workshop.
export function harvestStop(meta,site,hero) {
  const m=hero.milestones;
  const station=workshops.find(w=>w.key===site);
  if(station) {
    const sites=meta.harvest_sites.filter(n=>!n.protected_sample && n.resource===station.resource);
    if(!sites.some(n=>m.dawnbreak_gathered_sites & (1<<n.id))) return sites[0];
  }
  if(site==='gather') return meta.harvest_sites.find(n=>n.protected_sample &&
    !(m.dawnbreak_sample_mask & (1<<n.id)) && (m.dawnbreak_gathered_sites || !hero.inventory['mat_'+n.resource]));
}

function chart(meta) {
  const pins=get('district-pins'), list=get('district-list');
  const {districts}=meta;
  const point=({x,z})=>'translate('+(840+x*10)+' '+(740+z*10)+')';
  terrain(meta,point);
  landmarks(meta,point);
  const details=[
    'Meet the Elder Bellkeeper north of the arrival dais.',
    'Gather samples by Sun-Dew Brook. Two bridges cross the water between the falls.',
    'Look for windwood and the lumber bench among the blossoms.',
    'Sort limestone, work the anvil and forge the Initiate Charm.',
    'Challenge the Hollow Echo or seek out the Ring Instructor.',
    'Enter the Silent Crypt. '+meta.silent_crypt.rooms.join(' · '),
    'Find the inn and the fishing table. Board the Dawn-Skiff at the southern pier.'
  ];
  function select(index) {
    districts.forEach((_,i)=>{
      list.children[i].setAttribute('aria-pressed',String(i===index));
      pins.children[i].classList.toggle('selected',i===index);
    });
    set('district-detail',details[index]);
  }
  const offsets=[[-7,-6],[2,11],[9,0],[10,-7],[0,-9],[11,4],[-7,1]];
  districts.forEach(({id,name,center},i)=>{
    const [dx,dz]=offsets[i];
    const pin=svg('g',{transform:point({x:center.x+dx,z:center.z+dz})});
    pin.append(svg('circle',{r:34}),svg('text',{y:16},id));
    pins.append(pin);
    const button=node('button',id+'   '+name);
    button.onclick=pin.onclick=()=>select(i);
    list.append(button);
  });
  select(0);
  const targets=Object.fromEntries([...meta.npcs,...meta.workshops,...meta.monster_patrol_anchors,...meta.fixtures].map(n=>[n.key,n]));
  Object.assign(targets,{ring:targets.hollow_echo,tally_forge:targets.tally_bowl,
    silent_crypt:targets.crypt_gate,dawn_skiff:targets.boarding_ring});
  let current;
  return ({goal,site,quest})=>{
    const hero=sessionState.character;
    const target=harvestStop(meta,site,hero) ?? targets[site],beacon=get('quest-beacon');
    beacon.setAttribute('visibility',target?'visible':'hidden');
    set('local-goal',target?goal:'Explore Dawnbreak Isle');
    if(target) {
      beacon.setAttribute('transform',point(target.stand));
      if(current!==target) select(districts.findIndex(d=>d.id===target.district));
    }
    current=target;
    const layer=get('isle-quests');
    layer.replaceChildren();
    for(const q of actQuests.filter(q=>q.chapter===0 && available(q,hero))) {
      const missing=q.evidence?.find(([key,min])=>(hero.milestones[key]??0)<min);
      const station=workshops.find(w=>w.milestone_id===missing?.[0]);
      const dest=station?.key ?? (missing?.[0]==='dawnbreak_echo_wisp'?'echo_wisp':q.npc_id);
      const stand=(q.id===quest && target?target:targets[dest])?.stand;
      if(!stand) continue;
      const g=svg('g',{'data-quest':q.id,transform:point(stand)});
      g.append(svg('title',{},q.title),svg('text',{y:-22,fill:'#ffe27c',stroke:'#31251b','stroke-width':7},
        q.optional && evidence(q,hero)?'?':'!'));
      layer.append(g);
    }
  };
}

export function districtGuide() {
  let render,loading,last;
  bus.on('ObjectiveChanged',objective=>{last=objective;render?.(last);});
  return ()=>{
    loading ??= loadIslandMeta().then(meta=>{
      render=chart(meta);
      if(last) render(last);
    }).catch(error=>{
      loading=undefined;
      set('district-detail','Chart unavailable. Reopen the map to retry.');
      console.warn('Island chart unavailable',error);
    });
  };
}

export function islandGlyphs(game) {
  const layer=get('island-glyphs');
  let badges=[];
  bus.on('ObjectiveChanged',({site})=>{
    const hero=sessionState.character;
    badges=residentKeys.map(key=>{
      const q=actQuests.find(q=>q.npc_id===key && available(q,hero));
      if(!q) return ['◆','resident'];
      return (q.optional?evidence(q,hero):site===key && q.id!=='Q0.1')?['?','ready']:['!','quest'];
    });
  });
  return ()=>{
    const data=game.island_glyphs();
    let used=0;
    for(let i=0;i<data.length;i+=3) {
      const badge=layer.children[used++] || node('b','');
      if(!badge.parentElement) layer.append(badge);
      const [text,kind]=badges[data[i]]??['⚒','station'];
      if(badge.textContent!==text) badge.textContent=text;
      if(badge.dataset.kind!==kind) badge.dataset.kind=kind;
      move(badge,'translate('+data[i+1]+'px,'+data[i+2]+'px) translate(-50%,-100%)');
    }
    while(layer.children.length>used) layer.lastElementChild.remove();
  };
}
