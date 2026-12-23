// The mainland chart, drawn from whatever map the server publishes.
import { chartScale, fitChart, project } from './cartography.js?v=32';
import { humanize, surfacePaths } from './island.js?v=32';
import { svg } from './gilded.js?v=32';
import { get, regionNames } from '../state.js?v=32';

const WATER=4, GRASS=1;
// Blocked, stone, bridge and wood, then one meadow for each province.
const colors={0:'#2f4f4b',2:'#c9b98a',3:'#e2b063',5:'#a06a45',6:'#4f9166',7:'#8fae72',8:'#2f7352'};

/** Fit the frame and paint the land. Returns whether the drawn chart gave way. */
export function drawContinent(meta) {
  fitChart(meta);
  const {grid_width:w,grid_depth:d,cell_size:size,origin_x:x,origin_z:z,regions,surfaces}=meta;
  // The hand-drawn coast covers exactly the first export.
  if(w*size===48 && d*size===42 && x===-14 && z===-31) return false;
  const k=chartScale('continent'), layer=get('fitted-lands');
  const paths=surfacePaths(meta,i=>surfaces[i]===GRASS?6+(regions?.[i] ?? 0)%3:surfaces[i]);
  delete paths[WATER];
  const land=svg('g',{transform:'translate('+project('continent',{x,z},true).join(' ')+') scale('+k*size+')','shape-rendering':'crispEdges'});
  land.append(svg('path',{d:Object.values(paths).join(''),fill:'none',stroke:'#93f3d9','stroke-width':3}));
  for(const [code,path] of Object.entries(paths)) land.append(svg('path',{d:path,fill:colors[code] ?? colors[0],'data-surface':code}));
  layer.replaceChildren(land);
  const {solmere_dock:south,aethelwood_dock:north,waypoints=[]}=meta.skiff_route ?? {};
  if(south && north) {
    const quay=p=>({x:p.water_x,z:p.water_z});
    layer.append(svg('path',{d:'M'+[quay(south),...waypoints,quay(north)].map(p=>project('continent',p,true).join(' ')).join('L'),
      fill:'none',stroke:'#9ff5ec','stroke-width':6,'stroke-dasharray':'12 18'}));
  }
  get('drawn-lands').setAttribute('visibility','hidden');
  get('region-leaders').setAttribute('visibility','hidden');
  get('boat-hull').setAttribute('transform','scale('+Math.max(.4,k/30)+')');
  for(const text of get('region-callouts').querySelectorAll('text')) {
    const region=['region_valdoria','region_solmere','region_aethelwood'].indexOf(text.dataset.key);
    const at=project('continent',meta.region_centers?.find(c=>c.region===region));
    if(!at) continue;
    text.setAttribute('x',Math.round(at[0]));
    text.setAttribute('y',Math.round(at[1]));
  }
  return true;
}

const provinces=['valdoria','solmere','aethelwood'];
// Stones and doors have marks of their own. A bare name repeats a full one.
const marked=/waystone_arch$|^shrine_door$|^pond_center$/;
/** Districts first, so a crowded chart names the ward before its corners. */
export function places({districts=[],points_of_interest:sites={}}) {
  const rows=districts.map(({id,name,region,level_range:band,center})=>({id,name,at:center,
    summary:regionNames[region]+' district'+(band?' · Lv '+band.join(' to '):'')}));
  for(const [id,at] of Object.entries(sites)) {
    if(marked.test(id) || Object.hasOwn(sites,'valdoria_'+id)) continue;
    const bridge=id.match(/^Bridge_(\w+)_(\w+)$/), region=provinces.findIndex(p=>id.startsWith(p+'_'));
    const name=bridge?bridge[1]+' to '+bridge[2]+' Bridge':humanize(region<0?id:id.slice(provinces[region].length+1));
    rows.push({id,name,at,summary:region<0?'Landmark':regionNames[region]+' · Landmark'});
  }
  return rows;
}
