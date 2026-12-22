// Per-draw palettes let four materials share the same twelve sampled-texture
// floor as terrain. The first four stream indices are the Wave 31 ABI.
export const palette=[
  [],             // 0 No surface detail
  [0,1,3],        // 1 Paving, cliff, loam
  [0,7,3],        // 2 Paved bridge or terrace with dressed stone sides
  [2,2],          // 3 Cedar deck and sides
  [7,8,9,2],      // 4 House or tower
  [7],            // 5 Carved stone
  [2],            // 6 Timber
  [10],           // 7 Trunk
  [11],           // 8 Crown, petal or blade
  [4,5,6],        // 9 Body, equipment and rigid characters
  [4,5,6],        // 10 Mount with saddle B and tack A
  [4,5,6],        // 11 Vertex-painted cast
  [10,11],        // 12 Mainland trees
  [null,11]       // 13 Mainland undergrowth
];

const dressed=/Dais|Tally_Forge|Bridge|Terrace|Ritual_Circle|Resonance|Pier_Court/;
const house=/Millhouse|Terrace_Windmill|Travelers_Inn|Merchants_Row|Abbey_Masonry|Bell_Tower|Tower_Joinery|Guild_Hall|Env_Shrine/;
const stone=/Arch|Shrine|Orders|Colonnade|Parapet|Cloister|Crypt|Viaduct|Amphitheater|Overlook|Standing_Stone|Listening_Stones|Tally_(Bowl|Altar)|Limestone_Cuts|Nave|Gallery|Spire|Shattered_Bell|Spring_Basin/;
const wood=/Piles|Rails|Bench|Table|Mooring|Wheel|Millwheel|Windmill_Sails|Skiff|Frame|Sorter|Quest_Board|Pergola|Festival|Sparring_Yard|Split_Sail|Smiths_Anvil|Herbalist_Still/;

export function family(mesh,mode) {
  const {kind,name='',material}=mesh;
  if(kind==='cast') return 11;
  if(kind==='hero') {
    if(mode>=8 && mode<=15) return mode===13?0:mode<=11?12:13;
    return mesh.mount?10:9;
  }
  if(kind==='botanical') {
    if(material===1) return 8;
    if(material!==0) return 0;
    return name==='Prop_LanternPost'?6:7;
  }
  if(kind!=='world') return 0;
  if(mode===8) return dressed.test(name)?2:1;
  if(mode===9) return 3;
  // Dungeon masonry and paving sample the ground sheets.
  if(mode===17 || mode===23) return 1;
  if(mode===10) return 8;
  // Leave glass, emissive primitives, lanterns and the dais inlay alone.
  if(mode!==0 || material>0) return 0;
  if(/OakTrunk|Redwood|Suspension_Roots|Whispering_Grove/.test(name)) return 7;
  if(house.test(name)) return 4;
  if(stone.test(name)) return 5;
  return wood.test(name)?6:0;
}

// Demand follows the projected subject. A skin swatch can be only a few
// atlas texels across even when its wearer fills the portrait camera.
const metres=[2.4,3.2,1.8,1.6,1.9,1.6,1.4,2.88,2.16,2.52,1.65,2.6];

export function demand(density,category,px) {
  for(const slot of palette[category]) {
    if(slot!==null) density[slot]=Math.max(density[slot],metres[slot]*px);
  }
}
