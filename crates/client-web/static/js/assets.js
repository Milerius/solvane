import { installWearables } from './ui/wearables.js?v=32';
import { api, loadIslandMeta } from './api.js?v=32';
import { get, heroFiles } from './state.js?v=32';
import { installMounts } from './mounts.js?v=32';

async function asset(file) {
  const response=await fetch('/assets/'+file+'?v=32',{cache:'no-store'});
  if(!response.ok) throw new Error(file+' '+response.status);
  return new Uint8Array(await response.arrayBuffer());
}
async function textured(file) {
  return decodePack(await asset(file));
}
async function decodePack(bytes,wardrobeMeta) {
  const length=new DataView(bytes.buffer,bytes.byteOffset).getUint32(12,true);
  const {images,bufferViews,nodes}=JSON.parse(new TextDecoder().decode(bytes.subarray(20,20+length)));
  if(wardrobeMeta) installWearables(wardrobeMeta,nodes);
  const binStart=28+length;
  const bitmaps=await Promise.all(images.map(img=>{
    const {byteOffset=0,byteLength}=bufferViews[img.bufferView];
    const start=binStart+byteOffset;
    const blob=new Blob([bytes.subarray(start,start+byteLength)],{type:img.mimeType});
    // Alpha is an independent dye channel. Preserve RGB even at zero alpha.
    return createImageBitmap(blob,{premultiplyAlpha:'none',colorSpaceConversion:'none'});
  }));
  return {bytes,bitmaps,nodes};
}
function upload(game,index,{bytes,bitmaps}) {
  try {
    game.stream_textured(index,bytes,bitmaps);
  } finally {
    for(const bitmap of bitmaps) bitmap.close();
  }
}
export async function wardrobe() {
  const [bytes,meta]=await Promise.all([
    asset('equipment_act1_ext_pack.glb'),asset('equipment_act1_ext_meta.json')
  ]);
  // Reject a stale or misordered pack before allocating its GPU images.
  return decodePack(bytes,JSON.parse(new TextDecoder().decode(meta)));
}
function streamError(name,error) {
  console.error(name,error);
  get('stream-error').hidden=false;
}
function rigLoader(game) {
  // Entry, fitting and background streaming share the same in-flight upload.
  const rigs=new Map();
  return order=>{
    if(!rigs.has(order)) {
      const file=heroFiles.get(order);
      rigs.set(order,textured(file).then(asset=>{
        upload(game,10+order,asset);
        return true;
      }).catch(error=>{
        rigs.delete(order);
        streamError(file,error);
        return false;
      }));
    }
    return rigs.get(order);
  };
}
// The Crypt's Latchback uses mesh 5 even on a direct return to its vault.
let islandUpload, worldProps;
function loadProps(game) {
  worldProps ??= textured('world_npcs_and_altars.glb').then(pack=>upload(game,8,pack))
    .catch(error=>{worldProps=undefined;throw error});
  return worldProps;
}

function loadIsland(game) {
  islandUpload ??= Promise.all([
    loadIslandMeta(),
    loadProps(game),
    asset('world_dawnbreak_v2.glb').then(bytes=>game.stream(5,bytes)),
    loadCast(game),
    asset('dawnbreak_v2_foliage.glb').then(bytes=>game.stream(7,bytes)),
    natureTexture(game,'foliage_atlas.png',4),
    natureTexture(game,'bark_atlas.png',5)
  ]).catch(error=>{
    islandUpload=null;
    throw error;
  });
  return islandUpload;
}
async function stream(game,loadRig) {
  // Solmere and Aethelwood ship as untextured regional chunks in slots 2 and 3.
  const chunks=['transit_and_interior.glb','solmere_chunk.glb','aethelwood_chunk.glb','heroes_pack.glb'];
  const world=chunks.map(async (name,index)=>{
    try {
      game.stream(index+1,await asset(name));
    } catch(error) {
      streamError(name,error);
    }
  });
  world.push(loadBelfry(game).catch(error=>streamError('Belfry',error)));
  world.push(loadCrypt(game).catch(error=>streamError('Crypt',error)));
  world.push(asset('dungeon_entrances.glb').then(bytes=>game.stream(11,bytes))
    .catch(error=>streamError('Dungeon entrances',error)));
  world.push(loadIsland(game).catch(error=>streamError('Dawnbreak Isle',error)));
  const nature='nature_foliage_pack.glb';
  world.push(textured(nature).then(pack=>upload(game,9,pack)).catch(error=>streamError(nature,error)));
  await Promise.all([...world,...Array.from(heroFiles.keys(),loadRig)]);
  await loadMounts(game).catch(error=>console.warn('Mounts unavailable',error));
}
// Last in line. Riders stay on foot until the stable is resident.
async function loadMounts(game) {
  const pack=await textured('mounts_pack.glb');
  upload(game,18,{...pack,bytes:installMounts(pack.bytes)});
}

export { asset, loadIsland, rigLoader, stream, textured, upload };

// Rows stay in PNG order. The first texel of the meadow is at (0, 0).
export function streamNature(game) {
  const files=['terrain_albedo.png','terrain_normal_ao.png','cloud_mist.png','vfx_sprites.png'];
  return Promise.all(files.map((file,index)=>natureTexture(game,file,index).catch(error=>streamError(file,error))));
}

async function natureTexture(game,file,index) {
  const bytes=await asset('textures/'+file);
  const bitmap=await createImageBitmap(new Blob([bytes],{type:'image/png'}),{
    imageOrientation:'none',premultiplyAlpha:'none',colorSpaceConversion:'none'
  });
  try { game.stream_nature(index,bitmap); }
  finally { bitmap.close(); }
}

// Both the ring and the Spire use the cast pack. Share one decode across
// background streaming, travel and a reconnect directly into a chamber.
let cast, belfry, crypt;
function loadCast(game) {
  cast ??= asset('dawnbreak_cast_pack.glb').then(bytes=>game.stream(6,bytes))
    .catch(error=>{cast=undefined;throw error});
  return cast;
}
export function loadBelfry(game) {
  belfry ??= Promise.all([
    api('zone-meta/belfry'),loadCast(game),
    asset('dungeon_belfry.glb').then(bytes=>game.stream(8,bytes)),
    asset('act1_cast_pack.glb').then(bytes=>game.stream(9,bytes))
  ]).then(([meta])=>meta.chambers).catch(error=>{belfry=undefined;throw error});
  return belfry;
}

export function loadCrypt(game) {
  crypt ??= Promise.all([
    api('zone-meta/crypt'),loadProps(game),
    asset('dungeon_crypt.glb').then(bytes=>game.stream(10,bytes))
  ]).then(([meta])=>meta.chambers).catch(error=>{crypt=undefined;throw error});
  return crypt;
}
