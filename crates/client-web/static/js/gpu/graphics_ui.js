import { presets, selectedQuality, persistQuality } from './quality.js?v=32';

const languages=['en','fr','es','pt','ja'];
const size=extent=>extent?.join('×')??'';
const mib=1024**2;

function control(id) {
  const label=document.createElement('label');
  label.className='graphics-quality';
  const caption=document.createElement('span');
  const select=document.createElement('select');
  select.id=id;
  const options=presets.map(value=>{
    const option=document.createElement('option');
    option.value=value;
    select.append(option);
    return option;
  });
  label.append(caption,select);
  return {label,select,localize(tr) {
    caption.textContent=tr('quality');
    options.forEach(option=>{option.textContent=tr(option.value)});
  }};
}

function technical(stats,tr) {
  const {output,scale,ms,gpu,shadows,stream}=stats;
  if(!output) return '';
  const lines=[
    tr('render')+' '+size(stats.size)+' · '+(scale===1?tr('native'):tr('scaled')+' '+Math.round(100*scale)+'%'),
    tr('output')+' '+size(output)+' · '+tr('shadows')+' '+shadows
  ];
  if(ms>0) lines.push((gpu?'GPU':tr('frame'))+' '+ms.toFixed(2)+' ms');
  if(stream) {
    const n=Math.max(...stream.sizes);
    const kind=stream.format?.split('-')[0].toUpperCase();
    const text=n?kind+' '+n+' px · '+(stream.bytes/mib).toFixed(1)+' MiB':tr('atlas');
    lines.push(tr('materials')+' '+text);
  }
  return lines.join('\n');
}

// The original GL canvas stays live beneath WebGPU. Its 448px turntable
// still renders here, so request only couture while the portrait is open.
function fallbackMaterials(get) {
  let fast,enabled='';
  async function start(want) {
    try {
      const gl=get('world-canvas')?.getContext?.('webgl2');
      if(!gl?.texStorage3D || gl.isContextLost()) return;
      const {startFast}=await import('./webgl_detail.js?v=32');
      if(enabled===want && !fast) fast=startFast(gl,{portrait:want==='portrait'});
    } catch { /* The forward shader still has the original atlases. */ }
  }
  return want=>{
    if(enabled!==want) {
      enabled=want;
      fast?.dispose();
      fast=null;
      if(want) void start(want);
    }
    if(want==='world') return fast?.stats.size;
  };
}

export async function installGraphics(gpu,{get,bus},load=fetch) {
  const response=await load('/js/gpu/locales.tsv?v=32');
  if(!response.ok) throw Error('Graphics catalog HTTP '+response.status);
  const rows=new Map((await response.text()).trimEnd().split(/\r?\n/).map(row=>{
    const [key,...values]=row.split('\t');
    return [key,values];
  }));
  let column=0;
  const tr=key=>rows.get('graphics_'+key)[column];
  const menu=control('settings-quality'), live=control('graphics-quality');
  const telemetry=document.createElement('output');
  telemetry.id='graphics-telemetry';
  telemetry.setAttribute('aria-live','off');
  const status=document.createElement('small');
  status.id='graphics-status';
  status.setAttribute('role','status');
  menu.label.append(status);
  get('system-modal').insertBefore(menu.label,get('system-note'));
  const overlay=get('net-crowd'), sky=get('sky-controls');
  overlay.insertBefore(live.label,sky);
  overlay.insertBefore(telemetry,sky);
  const fallback=fallbackMaterials(get);
  const portrait=get('item-view');
  let desired=selectedQuality(globalThis.location?.search);
  function paint() {
    const stats=gpu?.graphics()??{mode:'low',lost:true};
    const active=tr('active')+' · '+tr(stats.mode);
    const allow=desired!=='low' && !globalThis.navigator?.connection?.saveData;
    const showPortrait=stats.mode!=='low' && portrait?.hidden===false;
    const level=fallback(!allow?'':stats.lost?'world':showPortrait?'portrait':'');
    const note=level?tr('materials')+' · WebGL2 · '+level+' px':stats.loading?tr('loading'):stats.lost?tr('unavailable'):
      stats.mode==='low' && desired!=='low'?tr('fallback'):active;
    if(status.textContent!==note) status.textContent=note;
    const info=[note,technical(stats,tr)].filter(Boolean).join('\n');
    if(telemetry.textContent!==info) telemetry.textContent=info;
  }
  function localize() {
    column=Math.max(0,languages.indexOf(get('language').value));
    for(const entry of [menu,live]) {
      entry.localize(tr);
      entry.select.value=desired;
    }
    paint();
  }
  for(const {select} of [menu,live]) select.onchange=()=>{
    if(!presets.includes(select.value)) return;
    desired=select.value;
    persistQuality(desired);
    void Promise.resolve(gpu?.setQuality(desired)).then(paint,paint);
    localize();
  };
  for(const id of ['language','front-language']) get(id).addEventListener('change',localize);
  bus.on('GraphicsFrame',paint);
  gpu?.onFallback?.(paint);
  if(gpu && portrait && globalThis.MutationObserver) {
    new MutationObserver(paint).observe(portrait,{attributeFilter:['hidden']});
  }
  localize();
  return {menu:menu.select,live:live.select,telemetry,status};
}
