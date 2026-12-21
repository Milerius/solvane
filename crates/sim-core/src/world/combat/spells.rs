//! Spell slots follow the playable order catalog, including the gap before Galeblade.

use super::{EffectOp as Op, StateFlag as Flag};
use Element::{Gale, Root, Solar, Tide};
use SpellEffect::{CrossAoe, Damage, Push, SelfHeal, SelfShield, Teleport};
use kernel::ClassId;
use serde::{Deserialize, Serialize};

/// Discriminants index the monster resistance table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum Element {
    /// Fire and sunlight.
    Solar = 0,
    /// Water and starlight.
    Tide = 1,
    /// Wind and displacement.
    Gale = 2,
    /// Stone and living earth.
    Root = 3,
}

/// Targeting and displacement rules. Any heal and shield amounts benefit the caster.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpellEffect {
    /// Strike one enemy.
    Damage,
    /// Guard the caster.
    SelfShield,
    /// Restore the caster's health.
    SelfHeal,
    /// Blink to an empty tile.
    Teleport,
    /// Strike and push away by up to this many tiles.
    Push(u8),
    /// Strike enemies at Manhattan distance zero or one from the target.
    CrossAoe,
}

/// Shared spell data for simulation and tactical previews.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClassSpell {
    /// Stable catalog ID across all Orders.
    pub id: u8,
    /// Localized spell name.
    pub key: &'static str,
    /// Action points spent on success.
    pub ap_cost: u8,
    /// Ley points spent on success.
    pub lp_cost: u8,
    /// Inclusive minimum Manhattan distance.
    pub min_range: u8,
    /// Inclusive maximum Manhattan distance.
    pub max_range: u8,
    /// Base damage before directional bonuses.
    pub damage: u16,
    /// Guard granted to the caster.
    pub shield: u16,
    /// Health restored to the caster.
    pub heal: u16,
    /// Damage affinity, including for non-damaging support spells.
    pub element: Element,
    /// Mask of states that grant an elemental reaction.
    pub reactions: u8,
    /// Target and displacement behavior.
    pub effect: SpellEffect,
}

// Only the compact derived metadata is needed by browser previews.
#[rustfmt::skip]
const OPS: [&[Op]; 24] = [
    &[Op::Damage(28)], // bell_strike 0
    &[Op::Shield(26)], // sun_aegis 1
    &[Op::Damage(22), Op::Push(2)], // shield_bash 2
    &[Op::Damage(40)], // resonant_slam 3
    &[Op::Damage(24), Op::ApplyState(Flag::Wet)], // astral_bolt 4
    &[Op::Teleport], // rift_blink 5
    &[Op::Heal(24), Op::Shield(10)], // starlight_mend 6
    &[Op::Damage(38), Op::ConsumeState(Flag::Burned), Op::ConsumeState(Flag::Wet), Op::ApplyState(Flag::Shocked)], // orbital_nova 7
    &[Op::Damage(24), Op::ApplyState(Flag::Burned)], // ember_toss 8
    &[Op::Heal(30)], // brew_mend 9
    &[Op::Shield(24)], // hearth_ward 10
    &[Op::Damage(38), Op::ApplyState(Flag::Rooted)], // bramble_wave 11
    &[Op::Damage(29), Op::ApplyState(Flag::Burned)], // forge_maul 12
    &[Op::Shield(30)], // runic_ward 13
    &[Op::Damage(26), Op::Push(1)], // cairn_toss 14
    &[Op::Damage(42)], // quake_hammer 15
    &[Op::Damage(25), Op::ApplyState(Flag::Poisoned)], // thorn_lash 16
    &[Op::Damage(18), Op::Push(1), Op::ApplyState(Flag::Rooted)], // briar_pulse 17
    &[Op::Damage(22), Op::ApplyState(Flag::Wet), Op::ApplyState(Flag::Poisoned), Op::Heal(16)], // hollow_siphon 18
    &[Op::Damage(42), Op::ApplyState(Flag::Wet)], // spirit_bloom 19
    &[Op::Damage(30), Op::ApplyState(Flag::Wet)], // crescent_cut 20
    &[Op::Teleport, Op::ApplyState(Flag::Hasted)], // wind_step 21
    &[Op::Damage(20), Op::Push(2), Op::ConsumeState(Flag::Burned)], // gale_push 22
    &[Op::Damage(48), Op::ConsumeState(Flag::Burned), Op::ConsumeState(Flag::Wet), Op::ApplyState(Flag::Shocked)], // tempest_flurry 23
];

impl ClassSpell {
    /// Immutable instructions in execution order for a catalog spell.
    pub fn ops(self) -> &'static [Op] {
        OPS.get(usize::from(self.id)).copied().unwrap_or_default()
    }
}

const fn spell(
    id: u8,
    key: &'static str,
    (ap_cost, lp_cost): (u8, u8),
    (min_range, max_range): (u8, u8),
    element: Element,
    mut effect: SpellEffect,
) -> ClassSpell {
    let ops = OPS[id as usize];
    let mut reactions = 0;
    let (mut damage, mut shield, mut heal) = (0, 0, 0);
    let mut i = 0;
    while i < ops.len() {
        match ops[i] {
            Op::Damage(n) => damage += n,
            Op::Heal(n) => heal += n,
            Op::Shield(n) => shield += n,
            Op::ConsumeState(flag) => reactions |= flag as u8,
            Op::Push(n) => effect = Push(n),
            Op::Teleport => effect = Teleport,
            Op::PlaceCairn | Op::Pull(_) | Op::ApplyState(_) => {}
        }
        i += 1;
    }
    if damage == 0 && heal > 0 {
        effect = SelfHeal;
    } else if damage == 0 && shield > 0 {
        effect = SelfShield;
    }
    ClassSpell {
        id,
        key,
        ap_cost,
        lp_cost,
        min_range,
        max_range,
        damage,
        shield,
        heal,
        element,
        reactions,
        effect,
    }
}

#[rustfmt::skip]
const KITS: [[ClassSpell; 4]; 6] = [
    [
        spell(0, "spell_bell_strike", (2, 0), (1, 4), Root, Damage),
        spell(1, "spell_sun_aegis", (2, 0), (0, 0), Solar, Damage),
        spell(2, "spell_shield_bash", (3, 0), (1, 1), Root, Damage),
        spell(3, "spell_resonant_slam", (4, 2), (1, 2), Solar, CrossAoe),
    ],
    [
        spell(4, "spell_astral_bolt", (2, 0), (1, 5), Tide, Damage),
        spell(5, "spell_rift_blink", (2, 1), (1, 4), Gale, Damage),
        spell(6, "spell_starlight_mend", (2, 0), (0, 0), Tide, Damage),
        spell(7, "spell_orbital_nova", (4, 2), (1, 4), Gale, CrossAoe),
    ],
    [
        spell(8, "spell_ember_toss", (2, 0), (1, 4), Solar, Damage),
        spell(9, "spell_brew_mend", (2, 0), (0, 0), Root, Damage),
        spell(10, "spell_hearth_ward", (2, 0), (0, 0), Solar, Damage),
        spell(11, "spell_bramble_wave", (4, 2), (1, 3), Root, CrossAoe),
    ],
    [
        spell(12, "spell_forge_maul", (2, 0), (1, 4), Solar, Damage),
        spell(13, "spell_runic_ward", (2, 0), (0, 0), Solar, Damage),
        spell(14, "spell_cairn_toss", (3, 0), (1, 4), Root, Damage),
        spell(15, "spell_quake_hammer", (4, 2), (1, 2), Root, CrossAoe),
    ],
    [
        spell(16, "spell_thorn_lash", (2, 0), (1, 4), Root, Damage),
        spell(17, "spell_briar_pulse", (2, 0), (1, 3), Root, Damage),
        spell(18, "spell_hollow_siphon", (3, 0), (1, 3), Tide, Damage),
        spell(19, "spell_spirit_bloom", (4, 2), (1, 4), Tide, CrossAoe),
    ],
    [
        spell(20, "spell_crescent_cut", (2, 0), (1, 4), Tide, Damage),
        spell(21, "spell_wind_step", (2, 0), (1, 4), Gale, Damage),
        spell(22, "spell_gale_push", (2, 0), (1, 2), Gale, Damage),
        spell(23, "spell_tempest_flurry", (4, 2), (1, 2), Gale, Damage),
    ],
];

/// Four slots for a playable Order. Reserved IDs have no spells.
pub fn class_spells(class: ClassId) -> Option<&'static [ClassSpell; 4]> {
    ClassId::PLAYABLE
        .iter()
        .position(|&id| id == class)
        .map(|i| &KITS[i])
}

#[test]
fn legacy_kits_lower_to_the_same_runtime_effects_outside_the_versioned_id_range() {
    let mut ids = std::collections::BTreeSet::new();
    for row in KITS.into_iter().flatten() {
        assert!(ids.insert(row.id));
        assert!(row.id < 32);
        let lowered = spell(
            row.id,
            row.key,
            (row.ap_cost, row.lp_cost),
            (row.min_range, row.max_range),
            row.element,
            row.effect,
        );
        assert_eq!(lowered, row);
        assert_eq!(super::BattleRules::default().tune(row), row);
    }
    assert_eq!(
        ids.into_iter().collect::<Vec<_>>(),
        (0..24).collect::<Vec<_>>()
    );
}
