import './mount.js?v=32';
import { loadIslandMeta } from './api.js?v=32';
import init, { Game, install_catalog, install_shaders, load_error, supports_webgpu } from '../client_web.js?v=32';
import { prepareWebGPU, reserveDetail } from './gpu/webgpu_bridge.js?v=32';
import { installPortraits } from './ui/bestiary.js?v=32';
import { installItems } from './ui/items.js?v=32';
import { asset, rigLoader, stream, streamNature, textured, upload, wardrobe } from './assets.js?v=32';
import { frontend } from './ui/auth.js?v=32';
import { createAudioEngine } from './audio/index.js?v=32';
import { bus, get, loading, tr } from './state.js?v=32';
import { loadTerrain } from './terrain.js?v=32';

void loadIslandMeta().catch(error=>console.warn('Island chart unavailable',error));

function retryRenderer() {
  const retry=get('renderer-retry');
  try { retry.textContent=tr('realm_refresh') || retry.textContent; }
  catch { /* The WASM catalog might still be unavailable. */ }
  retry.onclick=()=>location.reload();
  retry.hidden=false;
}

let renderer;
try {
  // The engine owns the gesture, mixer and bus subscriptions for this tab.
  const audio = createAudioEngine({ bus, baseUrl: '/assets/audio' });
  window.addEventListener('pagehide',event=>{ if(!event.persisted) audio.dispose(); });
  const canvas=get('world-canvas');
  canvas.addEventListener('webglcontextlost',retryRenderer);
  const engine=init({module_or_path:'./client_web_bg.wasm?v=32'});
  renderer=engine.then(()=>prepareWebGPU({
    canvas,badge:get('renderer-badge'),supported:supports_webgpu,onUnavailable:retryRenderer
  }));
  const [gpu,bytes,gear,monsters,locales,meta,icons,portraits,shaders,extraGear]=await Promise.all([
    renderer,asset('valdoria_runtime.glb'),
    textured('equipment_sets_pack.glb'),textured('monsters_pack.glb'),asset('locales.tsv'),asset('equipment_sets_meta.json'),
    asset('item_icons_adr27_meta.json').then(data=>JSON.parse(new TextDecoder().decode(data))).catch(()=>({})),
    asset('monster_portraits_meta.json').then(data=>JSON.parse(new TextDecoder().decode(data)))
      .catch(error=>{console.warn('Monster portraits unavailable',error);return {}}),
    // The scene layout samples the mainland, so its map comes before the scene.
    asset('shaders.bin'),wardrobe(),engine.then(()=>loadTerrain(Game,0))
  ]);
  install_shaders(shaders);
  installPortraits(portraits);
  installItems(JSON.parse(new TextDecoder().decode(meta)),icons);
  install_catalog(new TextDecoder().decode(locales));
  reserveDetail(canvas);
  const game=Game.new_backdrop(bytes,gpu);
  bus.on('GraphicsForecast',value=>gpu?.forecast(value));
  bus.on('GraphicsArrival',value=>gpu?.arrival(value));
  const motion=matchMedia('(prefers-reduced-motion: reduce)');
  game.reduced_motion(motion.matches);
  motion.addEventListener('change',event=>game.reduced_motion(event.matches));
  void streamNature(game);
  upload(game,6,gear);
  upload(game,17,extraGear);
  upload(game,7,monsters);
  const loadRig=rigLoader(game);
  frontend(game,loadRig,audio);
  void stream(game,loadRig);
  // The other zones follow at leisure. A crossing retries a failed download.
  for(const space of [2,1]) void loadTerrain(Game,space).catch(error=>console.warn('Terrain unavailable',error));
  loading.classList.add('ready');
  requestAnimationFrame(()=>void import('./gpu/graphics_ui.js?v=32')
    .then(({installGraphics})=>installGraphics(gpu,{get,bus}))
    .catch(error=>console.warn('Graphics settings unavailable',error)));
  setTimeout(()=>loading.remove(),400);
} catch(error) {
  console.error(error);
  void renderer?.then(gpu=>gpu?.shutdown(),()=>{});
  retryRenderer();
  const message=loading.querySelector('span');
  try { message.textContent=load_error(get('language').value) || 'Solvane'; }
  catch { message.textContent='Solvane'; }
}
