//! Stable species codes and sources remain bound to the combat and writer registries.
use super::{Result, text};
use serde::Deserialize;
use serde_json::{Value, json};

pub(super) fn rates(guide: &Value) -> Result<server_db::DropRates> {
    let rows = guide["equipment_sources"]
        .as_array()
        .ok_or("missing sources")?;
    let saved = rows
        .iter()
        .map(|row| {
            row["chance_bp"]
                .as_u64()
                .filter(|n| (1..=10_000).contains(n))
                .and_then(|n| u16::try_from(n).ok())
                .ok_or("invalid drop probability")
        })
        .collect::<Result<Vec<_>>>()?;
    // An archive written before the table grew pins the shorter one.
    server_db::widen(&saved).ok_or("invalid source count")
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Ability {
    name: String,
    element: String,
    ap_cost: u8,
    range: String,
    power: u16,
    effect: String,
    is_boss_mechanic: bool,
}

impl Ability {
    fn apply(&self, row: &mut Value) -> Result<()> {
        if !text(&self.name, 64)
            || !text(&self.effect, 320)
            || row["ap_cost"] != self.ap_cost
            || row["power"] != self.power
            || row["element"] != self.element
            || row["range"] != self.range
            || row["is_boss_mechanic"] != self.is_boss_mechanic
        {
            return Err("invalid monster spell kit");
        }
        row["name"] = json!(self.name);
        row["effect"] = json!(self.effect);
        row["effect_summary"] = json!(self.effect);
        Ok(())
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Monster {
    id: u8,
    name: String,
    family_id: String,
    zone_id: String,
    level_range: [u16; 2],
    hp: u32,
    follower_hp: u32,
    ai_archetype: String,
    lore: String,
    spells: Vec<Ability>,
    drop_ids: Vec<u8>,
}

impl Monster {
    fn apply(&self, row: &mut Value, drops: &[Drop]) -> Result<()> {
        let [lo, hi] = self.level_range;
        if !text(&self.name, 64)
            || !text(&self.lore, 1024)
            || lo == 0
            || hi > 200
            || lo > hi
            || row["kind"] != self.id
            || row["family_id"] != self.family_id
            || row["zone_id"] != self.zone_id
            || row["ai_archetype"] != self.ai_archetype
            || row["hp"] != self.hp
            || row["follower_hp"] != self.follower_hp
            || !self
                .drop_ids
                .iter()
                .copied()
                .eq(drops.iter().filter(|d| d.kind == self.id).map(|d| d.id))
        {
            return Err("invalid monster, level band or drop reference");
        }
        if row["is_archmonster"] == false {
            row["name"] = json!(self.name);
        }
        row["lore"] = json!(self.lore);
        row["level_range"] = json!(self.level_range);
        let skills = row["spells"].as_array_mut().ok_or("missing kit")?;
        if skills.len() != self.spells.len() {
            return Err("wrong monster spell count");
        }
        for (skill, compiled) in self.spells.iter().zip(skills) {
            skill.apply(compiled)?;
        }
        for row in row["drops"].as_array_mut().ok_or("missing drops")? {
            if let Some(drop) = drops
                .iter()
                .find(|d| row["item_id"] == d.item_id && row["kind"] == d.kind)
            {
                drop.project(row);
            }
        }
        Ok(())
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Drop {
    id: u8,
    item_id: String,
    kind: u8,
    encounter_ids: Vec<u8>,
    mode: String,
    condition: String,
    qty: u8,
    chance_bp: u16,
    no_drop_bp: u16,
    percent: f64,
}

impl Drop {
    fn validate(&self, index: usize, base: &Value, production: bool) -> Result<()> {
        if usize::from(self.id) != index + 1
            || base["item_id"] != self.item_id
            || base["kind"] != self.kind
            || base["encounter_ids"] != json!(self.encounter_ids)
            || base["mode"] != self.mode
            || base["condition"] != self.condition
            || base["qty"] != self.qty
        {
            return Err("unknown item or inconsistent source");
        }
        if !(1..=10000).contains(&self.chance_bp)
            || self.chance_bp.checked_add(self.no_drop_bp) != Some(10000)
            || self.percent.to_bits() != (f64::from(self.chance_bp) / 100.0).to_bits()
            || (production && base["chance_bp"] != self.chance_bp)
        {
            return Err("invalid drop probability");
        }
        Ok(())
    }

    fn project(&self, row: &mut Value) {
        row["chance_bp"] = json!(self.chance_bp);
        row["percent"] = json!(self.percent);
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Monsters {
    pub schema: u16,
    pub revision: u32,
    monster: Vec<Monster>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Drops {
    pub schema: u16,
    pub revision: u32,
    drop: Vec<Drop>,
}

pub(super) fn project(
    mut monsters: Monsters,
    mut drops: Drops,
    production: bool,
) -> Result<(Value, Value)> {
    let (mut guide, mut catalog) = crate::auth_http::base_guide();
    let sources = guide["equipment_sources"]
        .as_array_mut()
        .ok_or("missing sources")?;
    if drops.drop.len() != sources.len() || monsters.monster.len() != sim_core::MobKind::ALL.len() {
        return Err("incomplete set of sources or monsters");
    }
    drops.drop.sort_by_key(|d| d.id);
    for (i, (d, row)) in drops.drop.iter().zip(sources).enumerate() {
        d.validate(i, row, production)?;
        d.project(row);
        if d.item_id == "amulet_unrung_heart" {
            catalog["reward_policy"]["heart_chance_bp"] = json!(d.chance_bp);
        }
    }
    guide["reward_policy"] = catalog["reward_policy"].clone();
    monsters.monster.sort_by_key(|m| m.id);
    let list = guide["monsters"].as_array_mut().ok_or("missing monsters")?;
    for row in list {
        let id = row["kind"]
            .as_u64()
            .and_then(|n| usize::try_from(n).ok())
            .ok_or("unknown species")?;
        let m = monsters.monster.get(id).ok_or("unknown species")?;
        m.apply(row, &drops.drop)?;
    }
    Ok((guide, catalog))
}
