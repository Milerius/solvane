// One compact map per coordinate space, in registry order. The engine ships
// without any of them. It names the exact bytes it was built with and checks
// them again on arrival.
const maps=['continent','shrine','dawnbreak'];
const loads=new Map();

async function download(Game,space) {
  const revision=Game.terrain_key(space).toString(16).padStart(8,'0');
  const response=await fetch('/api/zone-terrain/'+maps[space]+'?v='+revision,{signal:AbortSignal.timeout(12000)});
  if(!response.ok) throw new Error(maps[space]+' terrain '+response.status);
  const bytes=new Uint8Array(await response.arrayBuffer());
  if(!Game.load_terrain(space,bytes)) throw new Error(maps[space]+' terrain belongs to another build');
}

/** Hydrate one space. Callers share a download, and a failed one can be retried. */
export function loadTerrain(Game,space) {
  if(!loads.has(space)) loads.set(space,download(Game,space).catch(error=>{
    loads.delete(space);
    throw error;
  }));
  return loads.get(space);
}

/** Frame callback. Fetch the map of the zone the hero has just entered. */
export function followTerrain(game) {
  let retry=0;
  return time=>{
    const space=game.missing_terrain?.();
    if(space===undefined || time<retry) return;
    retry=time+2000;
    void loadTerrain(game.constructor,space).catch(error=>console.warn('Terrain unavailable',error));
  };
}
