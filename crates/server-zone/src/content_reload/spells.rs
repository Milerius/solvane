//! Compile author-facing names and operands to the fixed spell ABI.
use super::{Result, text};
use kernel::{ClassId, deck::LEVELS};
use serde::Deserialize;
use serde_json::{Value, json};
use sim_core::{BattleRules, way_spell};

const ELEMENTS: [&str; 5] = ["Solar", "Tide", "Gale", "Root", "Order"];
const AIMS: [&str; 3] = ["Free", "Linear", "Diagonal"];
const CENTERS: [&str; 5] = ["E", "A", "S", "V", "G"];
const AREAS: [&str; 6] = ["Single", "Cross1", "Circle2", "Ring1", "Line3", "Cone3"];
const KINDS: [&str; 9] = [
    "Damage",
    "Heal",
    "Shield",
    "Push",
    "Pull",
    "Teleport",
    "ApplyState",
    "ConsumeState",
    "PlaceCairn",
];
const FLAGS: [&str; 8] = [
    "Burned", "Wet", "Shocked", "Rooted", "Guarded", "Hasted", "Weakened", "Poisoned",
];

fn code(keys: &[&str], key: &str) -> Result<u8> {
    keys.iter()
        .position(|s| *s == key)
        .and_then(|n| u8::try_from(n).ok())
        .ok_or("unknown spell field")
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Operation {
    kind: String,
    amount: Option<u8>,
    flag: Option<String>,
    target: String,
}

impl Operation {
    fn encode(&self) -> Result<[u8; 2]> {
        let kind = code(&KINDS, &self.kind)? + 1;
        let operand = match (kind, self.amount, self.flag.as_deref()) {
            (7 | 8, None, Some(name)) => 1 << code(&FLAGS, name)?,
            (1..=6 | 9, Some(amount), None) => amount,
            _ => return Err("invalid effect operand"),
        };
        Ok([kind, operand])
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Spell {
    id: u8,
    name: String,
    order_index: u8,
    unlock_slot: u8,
    unlock_level: u16,
    ap: u8,
    mp: u8,
    lp: u8,
    range: [u8; 2],
    branch: String,
    sight: bool,
    aim: String,
    center: String,
    area: String,
    cooldown: u8,
    casts: u8,
    ops: Vec<Operation>,
}

impl Spell {
    fn lower(&self, id: u8) -> Result<[u8; 21]> {
        if self.id != id
            || !text(&self.name, 64)
            || self.order_index != (id - 32) / 12
            || self.unlock_slot != (id - 32) % 12
            || self.unlock_level != LEVELS[usize::from(self.unlock_slot)]
            || !(1..=4).contains(&self.ops.len())
        {
            return Err("invalid spell ID, Order, unlock or effect count");
        }
        let mut r = [0; 21];
        r[..12].copy_from_slice(&[
            self.ap,
            self.mp,
            self.lp,
            self.range[0],
            self.range[1],
            code(&ELEMENTS, &self.branch)?,
            u8::from(self.sight),
            code(&AIMS, &self.aim)?,
            code(&CENTERS, &self.center)?,
            code(&AREAS, &self.area)?,
            self.cooldown,
            self.casts,
        ]);
        for (i, op) in self.ops.iter().enumerate() {
            match op.target.as_str() {
                "self" => r[12] |= 1 << i,
                "recipient" => {}
                _ => return Err("invalid spell target"),
            }
            r[13 + i * 2..15 + i * 2].copy_from_slice(&op.encode()?);
        }
        Ok(r)
    }

    fn project(&self, rules: &BattleRules) -> Result<Value> {
        let s = rules.tune(way_spell(self.id).ok_or("unknown spell")?);
        let order = ClassId::PLAYABLE
            .get(usize::from(self.order_index))
            .ok_or("unknown Order")?;
        let effects = s
            .program()
            .map(|(op, own)| format!("{}{op:?}", if own { "self " } else { "" }))
            .collect::<Vec<_>>();
        Ok(json!({"id":self.id,"name":self.name,"order":order.0,
            "unlock_level":self.unlock_level,"element":self.branch,"branch":code(&ELEMENTS,&self.branch)?,
            "ap":self.ap,"mp":self.mp,"lp":self.lp,"min_range":self.range[0],"max_range":self.range[1],
            "los":self.sight,"aim":self.aim,"center":self.center,"area":self.area,"cooldown":self.cooldown,
            "casts_per_turn":self.casts,"effects":effects,"summary":effects.join(", ")}))
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Spells {
    pub schema: u16,
    pub revision: u32,
    spell: Vec<Spell>,
}

impl Spells {
    pub fn lower(&mut self) -> Result<Vec<[u8; 21]>> {
        if self.spell.len() != 72 {
            return Err("expected spell IDs 32 through 103");
        }
        self.spell.sort_by_key(|s| s.id);
        (32..104)
            .zip(&self.spell)
            .map(|(id, s)| s.lower(id))
            .collect()
    }

    pub fn catalog(&self, rules: &BattleRules) -> Result<Value> {
        let spells = self
            .spell
            .iter()
            .map(|s| s.project(rules))
            .collect::<Result<Vec<_>>>()?;
        Ok(json!({"spells":spells,"passives":crate::auth_http::spell_passives(),"empty":255}))
    }
}
