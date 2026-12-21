import { assetJSON, optionalAssets } from '../optional.js?v=32';

const file='spells_72_atlas.png',url='/assets/textures/'+file+'?v=32';
let atlas,pending;
const cells=new Map(),painted=new WeakMap();

export function verifyAtlas(meta,spells) {
  if(!meta || spells.length!==72 || Object.keys(meta).length!==72) return false;
  const cells=new Set();
  for(const s of spells) {
    const cell=meta[s.id];
    if(!cell || cell.name!==s.name || cell.atlas!==file || cell.cols!==12 ||
      ![6,8].includes(cell.rows) || cell.rows!==meta[32]?.rows ||
      !Number.isInteger(cell.col) || cell.col<0 || cell.col>=cell.cols ||
      !Number.isInteger(cell.row) || cell.row<0 || cell.row>=cell.rows) return false;
    cells.add(cell.row*cell.cols+cell.col);
  }
  return cells.size===72;
}

// The sheet is promoted only after the entire identity table and decoded
// texture agree. Never replace a visible spell with a pending or broken image.
export function loadSpellArt(spells) {
  if(typeof Image!=='function') return;
  return pending ??= (async()=>{
    if((await optionalAssets())?.spells===false) return;
    const meta=await assetJSON('spells_72_meta.json');
    if(!verifyAtlas(meta,spells)) return;
    const sheet=new Image();
    sheet.src=url;
    await sheet.decode();
    if(sheet.naturalWidth!==128*meta[32].cols || sheet.naturalHeight!==128*meta[32].rows) return;
    atlas=meta;
    cells.clear();
    for(const art of document.querySelectorAll('.medallion')) {
      if(art.dataset.technique) spellArt(art,+art.dataset.technique);
    }
    return true;
  })().catch(()=>false);
}

function atlasCell(id) {
  const technique=id>=32 && id<=103;
  const cell=atlas?.[id];
  const index=technique?id-32:id,cols=technique?12:4,rows=cell?.rows ?? 6;
  const col=cell?.col ?? index%cols,row=cell?.row ?? Math.floor(index/cols);
  return {technique,paint:cell?'painted':'enamel',
    image:technique?'url("'+(cell?url:'/css/ways.svg?v=32')+'")':'',
    size:technique?cols*100+'% '+rows*100+'%':'',
    position:col*100/(cols-1)+'% '+row*100/(rows-1)+'%'};
}

export function spellArt(art,id) {
  let cell=cells.get(id);
  if(!cell) cells.set(id,cell=atlasCell(id));
  const last=painted.get(art);
  if(last===cell) return;
  if(cell.technique) {
    if(+art.dataset.technique!==id) art.dataset.technique=id;
    if(cell.paint!==last?.paint || !last?.technique) art.dataset.paint=cell.paint;
  } else if(art.dataset.technique!=null) {
    delete art.dataset.technique;
    delete art.dataset.paint;
  }
  if(last?.image!==cell.image) art.style.backgroundImage=cell.image;
  if(last?.size!==cell.size) art.style.backgroundSize=cell.size;
  if(last?.position!==cell.position) art.style.backgroundPosition=cell.position;
  painted.set(art,cell);
}
