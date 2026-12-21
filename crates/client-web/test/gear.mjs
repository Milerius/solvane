import { read } from './fixture.mjs';

const grades=['common','uncommon','rare','mythic','legendary','epic','relic'];
const keys=['head','cloak','main_hand','offhand','amulet','breastplate','belt','boots','ring1','ring2','charm','companion'];
const registry=read('../server-db/src/registry.rs');
const items=[...registry.matchAll(/^entry!\(\d+,"([^"]+)","([^"]+)",(\d+),(true|false),(\d+),(\d+),(\d+),/gm)]
  .map(([,id,name,slot,two,level,grade,piece])=>({id,name,kind:'gear',slot:keys[slot],slot_id:+slot,
    two_handed:two==='true',slot_mask:slot==='8'?768:1<<slot,item_level:+level,
    rarity:grades[grade],piece_index:+piece,desc:name,stats:{elements:[0,0,0,0]}}));
export { grades, items };
