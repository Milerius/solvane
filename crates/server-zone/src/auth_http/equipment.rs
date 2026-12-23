//! Act I equipment read model. JSON uses gameplay indices, poses use VISUAL.
use serde_json::{Value, json};
use server_db::{GEAR, PANOPLIES};

pub(super) const REV: &str = "act1.29.1";
pub(super) const KEYS: [&str; 12] = [
    "head",
    "cloak",
    "main_hand",
    "offhand",
    "amulet",
    "breastplate",
    "belt",
    "boots",
    "ring1",
    "ring2",
    "charm",
    "mount",
];
const WEIGHT: [u32; 12] = [100, 90, 100, 80, 80, 120, 80, 90, 60, 60, 70, 0];
const GRADES: [&str; 7] = [
    "common",
    "uncommon",
    "rare",
    "mythic",
    "legendary",
    "epic",
    "relic",
];
const FACTOR: [u32; 7] = [100, 110, 120, 130, 140, 155, 170];
const COLORS: [&str; 7] = [
    "#d8d5c8", "#3ad29f", "#4ea8ff", "#f59e0b", "#fbbf24", "#f43f5e", "#c084fc",
];
const RIDERS: [(&str, &str); 4] = [
    ("Unrung", "Gain 8 shield at half health or below."),
    ("Stillness", "Gain 4 shield beside an enemy."),
    ("Backwash", "Gain 6 shield when no enemy is adjacent."),
    ("Barkskin", "Gain 6 shield beside an ally."),
];

/// One line per panoply piece, verbatim from Volume 03 of the lore canon.
#[rustfmt::skip]
const LINES: [(&str, &str); 36] = [
    ("Thistledown Cap", "The nest came down with the cap. Its owner followed, scolding, all the way to breakfast."),
    ("Hopstep Boots", "One sole wore smooth climbing the same tree. The mother kept throwing the cap back down."),
    ("Pollen Sash", "Four hungry beaks appeared in the lining just as the judge called for a quiet room."),
    ("First Chime", "We fitted four little leg bands. The pebble in the nest has started asking for one."),
    ("Helm Sun Crest", "The guard bent the crest to point at the inn. It works until he turns round."),
    ("Crescent Blades", "In fog the left blade whistles. The pup at the inn joins in, with no technique."),
    ("Warden Cape", "A dog drew this map in mud. Every street in the village goes under a table."),
    ("Dawnbreak Boots", "Four paw prints end beside the little bed. The boots stayed on guard until morning."),
    ("Astral Crown", "A pearl slipped below the other stars. The apprentice asked the jeweler to leave it there."),
    ("Spirit Orb", "Breathe on it and it warms. The nursery has drawn a face in it every morning."),
    ("Guild Mantle", "A child chalked a sum across the hem. Six sailors kept it dry in a gale."),
    ("Sun-Dew Amulet", "The divers paid their youngest surveyor in cake. She missed the abbey floor by one spoon."),
    ("Crypt Belt", "Twenty notches, one for every rung, and a daughter counting aloud until he answered."),
    ("Echo Ring", "The old mender tapped every rung twice. One tap came back from inside his own pocket."),
    ("Mender Boots", "For thirty years the toes faced the shaft. Tonight he pointed them at the kitchen."),
    ("Resonance Breastplate", "When he hung it up for good, somebody downstairs unlaced a very heavy pair of boots."),
    ("Ranger Hood", "Six months of flour dust hid the forest. A shower brought back every path but one."),
    ("Vanguard Belt", "The smallest buckle in the Watch came off the flour sack she carried to her interview."),
    ("Vanguard Greaves", "She polished one knee crawling under the span. The other still bears the mill cat's scratches."),
    ("Watch Knot", "Her fingers stopped halfway down the gloves. She tied the empty ends together around the line."),
    ("Bell Hammer", "She rang until both palms bled. At the mill they danced to the change of shift."),
    ("Sun Buckler", "She flashed sunlight into the bakery. Nine streets came running with buckets and found the rope."),
    ("Astral Staff", "They sawed a tide reader's staff short to fit the wheel. The offcut came up waving."),
    ("Aegis Tower", "Nine names chalked on the back. She held the door until she had rubbed out nine."),
    ("Rune Pack", "The pack came up light. Inside, a child's drawing showed exactly where the last man lay."),
    ("Carillon Breastplate", "Some careful hand scratched an upward arrow beside his name. He wore it against his skin."),
    ("Eddy Crook", "She hooked the roof beam to steady herself. The whole abbey leaned in for the question."),
    ("Salt-Skip Boots", "The groom planted both feet on the ceiling to keep the bouquet inside the last bubble."),
    ("Foam Seal", "One wedding ring arrived in a cup of air. The smallest guest swallowed it by mistake."),
    ("Ebb Loop", "Three divers offered the crab a better ring. It held out for a piece of cake."),
    ("Wake Silk", "Two names run the length of the train. Twenty-seven fish signed as witnesses in tiny bites."),
    ("Amber Bough", "We left the postman an arrow cut into a branch. By spring it pointed straight up."),
    ("Heartwood Cuirass", "They took the lintel when they moved. The children can still stand against their father's chest."),
    ("Sun-Graft Belt", "Once this strap went round the kitchen. Then the kitchen put out a breakfast room."),
    ("Canopy Maul", "Half the village hung from the handle. The last peg came loose when somebody sneezed."),
    ("Resonance Shard", "Set the little doorstone down anywhere. By supper the ants will have found the new pantry."),
];

pub(super) fn extend(v: &mut Value) {
    v["catalog_rev"] = json!(REV);
    v["slots"] = json!(
        KEYS.iter()
            .enumerate()
            .map(|(code, key)| {
                let model = kernel::paperdoll::VISUAL.iter().position(|&n| n == code);
                let mut row = json!({"code":code,"key":key,"enabled":true,"mask":1u16<<code,
            "weight":WEIGHT[code],"model_index":model});
                if code == 2 {
                    row["two_hand_weight"] = json!(180);
                }
                row
            })
            .collect::<Vec<_>>()
    );
    v["rarities"]=json!(GRADES.iter().enumerate().map(|(code,key)|{
        json!({"code":code,"key":key,"color":COLORS[code],"factor":FACTOR[code],"limit":(code>=5).then_some(1)})
    }).collect::<Vec<_>>());
    v["passives"] = json!(
        RIDERS
            .iter()
            .enumerate()
            .map(|(index, (name, summary))| {
                json!({"code":index+1,"name":name,"summary":summary,"trigger":"turn_start"})
            })
            .collect::<Vec<_>>()
    );
    v["reward_policy"] =
        json!({"tokens":1,"heart_chance_bp":200,"mob":16,"tier":3,"requires_unowned":true});
    let sets = PANOPLIES
        .iter()
        .enumerate()
        .map(|(i, set)| {
            let mut row = json!(set);
            row["index"] = json!(i);
            row["name_key"] = json!(format!("set_{}_name", set.id));
            row["required_count"] = json!(set.pieces.len().min(5));
            row["choice_groups"] = if i == 2 {
                json!([["weapon_bell_hammer", "offhand_sun_buckler"]])
            } else {
                json!([])
            };
            row
        })
        .collect::<Vec<_>>();
    v["panoplies"] = json!(sets);
    v["equipment_sets"] = json!(sets);
}

pub(super) fn gear() -> Vec<Value> {
    let mut list = GEAR.iter().collect::<Vec<_>>();
    list.sort_unstable_by_key(|g| g.code);
    list.into_iter()
        .map(|g| {
            let slot = usize::from(g.slot_id);
            let grade = usize::from(g.rarity_id);
            let mask = if slot == 8 { 768 } else { 1u16 << slot };
            let hands = if g.two_handed { 2 } else { u8::from(slot == 2) };
            let weight = if g.two_handed { 180 } else { WEIGHT[slot] };
            let budget = (7 + (u32::from(g.level) - 1) / 3) * FACTOR[grade] * weight / 10000;
            let sources = server_db::WORKSHOP_RECIPES
                .iter()
                .chain(&server_db::FAMILY_RECIPES)
                .filter(|r| r.output == g.id)
                .map(|r| r.recipe_id)
                .collect::<Vec<_>>();
            let mut row = json!(g);
            let s = g.stats;
            let desc = if s.riders > 0 {
                RIDERS[s.riders.trailing_zeros() as usize].1
            } else if let Some(line) = LINES.iter().find(|l| l.0 == g.name) {
                line.1
            } else if slot == 11 {
                "Rideable mount"
            } else {
                "Dawnbreak practice equipment"
            };
            let ext = json!({"kind":"gear","enabled":true,"desc":desc,
            "name_key":format!("item_{}_name",g.id),"desc_key":format!("item_{}_desc",g.id),
            "slot":KEYS[slot],"slot_mask":mask,"hands":hands,"budget":budget,
            "rarity":GRADES[grade],"rarity_code":grade,"item_level":g.level,
            "points":[s.ap,s.mp],"passive":if s.riders==0{0}else{s.riders.trailing_zeros()+1},
            "source_ids":sources,"drop_region":auth::find_item(g.id).and_then(|i|i.drop_region),
            "set_id":g.set.map(|i|PANOPLIES[i].id)});
            if let (Some(row), Value::Object(ext)) = (row.as_object_mut(), ext) {
                row.extend(ext);
            }
            row["stats"]["damage_pct"] = json!(0);
            for (k, n) in ["solar_pct", "tide_pct", "gale_pct", "root_pct"]
                .into_iter()
                .zip(s.elements)
            {
                row["stats"][k] = json!(n);
            }
            row
        })
        .collect()
}

pub(super) fn sources() -> Vec<Value> {
    server_db::SOURCES
        .iter()
        .map(|&(zone, family, mobs, kind, mode, key)| {
            let (condition, chance_bp) = match (key, mode) {
                ("amulet_unrung_heart", _) => ("Tier 3 Unowned", 200_u16),
                (_, "replay") => ("Final Chest", 10000),
                (_, "room") => ("Final Chest", 5000),
                (_, "lesson") => ("First Victory", 10000),
                _ => ("Victory", 10000),
            };
            json!({"zone_id":zone,"family_id":family,"encounter_ids":mobs,"kind":kind,
            "mode":mode,"item_id":key,"qty":1,"chance_bp":chance_bp,
            "percent":f64::from(chance_bp)/100.0,"condition":condition})
        })
        .collect()
}
