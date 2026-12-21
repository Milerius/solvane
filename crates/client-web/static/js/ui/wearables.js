// The network model stays four bytes (0..3). A saved item ID disambiguates
// pieces sharing those bytes. Extended numbers are private to the renderer.
const extensions=new Map();
const visualSlots=[0,2,3,1];
const sockets=['Socket_Head','Socket_HandR','Socket_HandL','Socket_Back'];
const expectedSlots=[0,0,3,1,1,2];
const order=['helm_thistledown','helm_amber_bough','cloak_wake_silk',
  'weapon_eddy_crook','weapon_canopy_maul','offhand_bark_sun'];

export function installWearables({items,rig_revision},nodes) {
  if(rig_revision!=='couture-24-v1' || nodes.length!==order.length) throw Error('Invalid Act I rig');
  const next=order.map((id,i)=>{
    const item=items[id], slot=sockets.indexOf(item?.rig_socket);
    if(slot!==expectedSlots[i] || item.item_id!==id || nodes[i].name!==item.node ||
      (nodes[i].mesh!==undefined && nodes[i].mesh!==i) ||
      (slot===0 && (!item.suppress_hair || item.coverage_mask!==3))) throw Error('Invalid socket for '+id);
    return [id,{slot,code:i+4,name:item.display_name,id}];
  });
  extensions.clear();
  for(const [id,piece] of next) extensions.set(id,piece);
}

export const signaturePieces=()=>Array.from(extensions.values());
export const displayCode=item=>extensions.get(item?.id)?.code ?? item?.piece_index ?? 0;
export function tryPiece(gear,slot,value,twoHanded=false) {
  const view=new Uint8Array(gear);
  if(slot<0 || slot>3) return view;
  view[slot]=value;
  if(slot===1 && (twoHanded || value===8)) view[2]=0;
  if(slot===2 && value && view[1]===8) view[1]=0;
  return view;
}
export function visualGear(hero) {
  const ids=hero.worn ?? hero.slots ?? hero.equipment_items ?? [];
  const gear=new Uint8Array(hero.equipment_bytes ?? hero.equipment);
  for(const [slot,index] of visualSlots.entries()) {
    const piece=extensions.get(ids[ids.length===12?index:slot]);
    if(piece?.slot===slot) gear[slot]=piece.code;
  }
  if(hero.offhand_locked || gear[1]===8) gear[2]=0;
  return gear;
}
