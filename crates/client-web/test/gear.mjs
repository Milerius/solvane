import { read } from './fixture.mjs';

const grades=['common','uncommon','rare','mythic','legendary','epic','relic'];
const keys=['head','cloak','main_hand','offhand','amulet','breastplate','belt','boots','ring1','ring2','charm','mount'];
const registry=read('../server-db/src/registry.rs');
const items=[...registry.matchAll(/^entry!\(\d+,"([^"]+)","([^"]+)",(\d+),(true|false),(\d+),(\d+),(\d+),/gm)]
  .map(([,id,name,slot,two,level,grade,piece])=>({id,name,kind:'gear',slot:keys[slot],slot_id:+slot,
    two_handed:two==='true',slot_mask:slot==='8'?768:1<<slot,item_level:+level,
    rarity:grades[grade],piece_index:+piece,desc:name,stats:{elements:[0,0,0,0]}}));
// Mounts sit in slot 11 of the same registry, one per stall.
const mountItems=[...registry.matchAll(/^mount\((\d+),Mount::\w+,"([^"]+)",(\d),\[(\d+), (\d+), (\d+)\]\),$/gm)]
  .map(([,code,name,grade,...stats])=>({code:+code,name,kind:'gear',slot:'mount',slot_id:11,slot_mask:2048,item_level:1,
    rarity:grades[grade],desc:name,stats:{max_hp:+stats[0],initiative:+stats[1],mastery:+stats[2],elements:[0,0,0,0]}}));
export { grades, items, mountItems };
