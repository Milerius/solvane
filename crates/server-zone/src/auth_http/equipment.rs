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
            } else if let Some(i) = g.set {
                PANOPLIES[i].name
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
                _ => ("Victory", 10000),
            };
            json!({"zone_id":zone,"family_id":family,"encounter_ids":mobs,"kind":kind,
            "mode":mode,"item_id":key,"qty":1,"chance_bp":chance_bp,
            "percent":f64::from(chance_bp)/100.0,"condition":condition})
        })
        .collect()
}
