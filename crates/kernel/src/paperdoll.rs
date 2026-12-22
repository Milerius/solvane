//! Gameplay slots are independent of visual model order.
use serde::Serialize;
/// Stable Slot indices.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[repr(u8)]
pub enum Slot {
    /// Head.
    Head = 0,
    /// Cloak.
    Cloak = 1,
    /// Main hand.
    MainHand = 2,
    /// Offhand.
    Offhand = 3,
    /// Amulet.
    Amulet = 4,
    /// Breastplate.
    Breastplate = 5,
    /// Belt.
    Belt = 6,
    /// Boots.
    Boots = 7,
    /// Ring1.
    Ring1 = 8,
    /// Ring2.
    Ring2 = 9,
    /// Charm.
    Charm = 10,
    /// Rideable mount.
    Mount = 11,
}
/// Stable Rarity indices.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[repr(u8)]
pub enum Rarity {
    /// Common.
    Common = 0,
    /// Uncommon.
    Uncommon = 1,
    /// Rare.
    Rare = 2,
    /// Mythic.
    Mythic = 3,
    /// Legendary.
    Legendary = 4,
    /// Epic.
    Epic = 5,
    /// Relic.
    Relic = 6,
}

/// Canonical text IDs in numbered gameplay slots.
pub type Slots = [Option<&'static str>; 12];
/// Four legacy visual positions map to these gameplay slots.
pub const VISUAL: [usize; 4] = [0, 2, 3, 1];

/// Additive modifiers, in Solar, Tide, Gale, Root order.
#[derive(Clone, Copy, Serialize, serde::Deserialize, Default, Debug, PartialEq, Eq)]
pub struct Grants {
    /// Flat health.
    pub max_hp: u32,
    /// Permanent tackle.
    pub lock: u16,
    /// Permanent escape.
    pub dodge: u16,
    /// AP per refill.
    pub ap: u8,
    /// MP per refill.
    pub mp: u8,
    /// Universal mastery.
    pub mastery: u16,
    /// Affinity-specific mastery.
    pub elements: [u16; 4],
    /// Resistance in percentage points.
    pub resist: [u8; 4],
    /// Four signatures followed by Ember and Dew.
    pub riders: u8,
    /// Turn priority. Receipts written before mounts lack this field.
    #[serde(default)]
    pub initiative: u16,
}
impl Grants {
    /// Combine disjoint slot and threshold grants.
    pub fn add(&mut self, other: Self) {
        self.max_hp += other.max_hp;
        self.lock += other.lock;
        self.dodge += other.dodge;
        self.ap += other.ap;
        self.mp += other.mp;
        self.mastery += other.mastery;
        self.initiative += other.initiative;
        self.riders |= other.riders;
        for i in 0..4 {
            self.elements[i] += other.elements[i];
            self.resist[i] += other.resist[i];
        }
    }
}
