// Include complete shared WGSL sections. Animation, camera cuts, arena holes,
// wave normals and bed rejection have exactly one source in both renderers.
export const cinemaFiles=['frame','shadows','surface','pbr','world','hero','botanical','grass',
  'water','depth','atmosphere','clouds','reflections','lens','bloom','grade'];

function sections(classic) {
  const parts={};
  for(const [name,code] of classic) {
    if(!['world','hero','botanical','water_fx','spell_fx'].includes(name)) continue;
    const pieces=code.split(/^\/\/ @part (\w+)\r?$/gm);
    for(let i=1;i<pieces.length;i+=2) {
      const key=pieces[i];
      if(parts[key] && parts[key]!==pieces[i+1]) throw Error('Conflicting WGSL section '+key);
      parts[key]=pieces[i+1];
    }
  }
  return parts;
}

export function assembleCinema(classic,stages) {
  const shared=sections(classic);
  const prelude=[shared.abi,shared.geometry,shared.air,shared.gloss,shared.shore,stages.frame];
  const lit=[stages.shadows,stages.surface];
  const programs={
    world:[...lit,shared.world_geometry,stages.pbr,stages.world],
    hero:[...lit,shared.actor_pose,shared.actor_finish,stages.hero],
    botanical:[...lit,shared.plants,shared.leaf_cutoff,stages.botanical],
    water:[stages.shadows,shared.water_vertex,shared.waves,shared.water_optics,shared.rain_fx,shared.spells,stages.water],
    grass:[stages.grass],
    depth:[stages.depth],
    atmosphere:[stages.atmosphere],
    clouds:[stages.clouds],
    reflections:[stages.shadows,stages.reflections],
    lens:[stages.lens],
    bloom:[stages.bloom],
    grade:[stages.grade]
  };
  return Object.entries(programs).map(([name,chunks])=>{
    const code=[...prelude,...chunks];
    if(code.some(s=>!s?.trim())) throw Error('Missing Cinema WGSL in '+name);
    return [name,code.join('\n')];
  });
}

export async function fetchCinema(classic,load,signal) {
  const files=await Promise.all(cinemaFiles.map(async name=>{
    const res=await load('/assets/shaders_wgsl/cinema_'+name+'.wgsl?v=32',{signal});
    if(!res.ok) throw Error('Cinema shader '+name+' HTTP '+res.status);
    return [name,await res.text()];
  }));
  return assembleCinema(classic,Object.fromEntries(files));
}
