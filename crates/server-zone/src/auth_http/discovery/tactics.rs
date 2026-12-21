//! Player-facing names for the native AI's strikes, movement and chamber rules.
//! `ai::attack_hero` passes no element to effect. Do not imply elemental damage
//! from the species' resistances or treat movement as a second paid cast.
use serde_json::{Value, json};
use sim_core::{AiArchetype, MobKind};

fn spell(
    name: &str,
    element: &str,
    ap: u8,
    range: &str,
    power: u16,
    effect: &str,
    boss: bool,
) -> Value {
    json!({"name":name,"element":element,"ap_cost":ap,"range":range,"power":power,
        "effect":effect,"effect_summary":effect,"is_boss_mechanic":boss})
}

// Base values from sim_core::world::combat::turns::attack, before level,
// party size, facing and resonance scaling. The Archon only uses scripted pulses.
fn strike(k: MobKind) -> (&'static str, &'static str, u16, &'static str) {
    match k {
        MobKind::BellHound => ("Bell Bite", "1", 18, "Pack Pursuit"),
        MobKind::TideSentinel => ("Undertow Surge", "2-4", 17, "Receding Tide"),
        MobKind::ThornWisp => ("Thorn Lash", "1-2", 16, "Briar Snare"),
        MobKind::HollowEcho => ("Mute Pulse", "1-2", 6, "Resonant Phase"),
        MobKind::EchoWisp => ("Echo Dart", "1-4", 10, "Fading Note"),
        MobKind::ThornSprout => ("Root Lance", "1-5", 12, "Tangled Roots"),
        MobKind::Briarback => ("Briar Bash", "1-2", 15, "Bark Guard"),
        MobKind::BellPup => ("Brass Snap", "1", 8, "Pack Rush"),
        MobKind::WildBellHound => ("Wild Fang", "1", 16, "Hunting Rush"),
        MobKind::ChalkBeetle => ("Chalk Crush", "1", 14, "Shell Guard"),
        MobKind::CloisterSentinel => ("Cloister Toll", "1-3", 18, "Stone Ward"),
        MobKind::Latchback => ("Vault Slam", "1-3", 23, "Crypt Lock"),
        MobKind::BronzeSentinel => ("Bronze Toll", "1-3", 18, "Bronze Ward"),
        MobKind::TideLurker => ("Riptide", "1-3", 17, "Undertow"),
        MobKind::ThornStalker => ("Thorn Pounce", "1", 16, "Flanking Hunt"),
        MobKind::BelfryEcho => ("Overtone", "1-4", 13, "Reverberation"),
        MobKind::BellArchon => ("Chime Cleave", "Lane", 28, "Belfry Sweep"),
    }
}

fn trait_skill(k: MobKind, skill: &str, range: &str, boss: bool) -> Value {
    match k.archetype() {
        AiArchetype::Protector => spell(
            skill,
            "Guard",
            1,
            "1-2",
            18,
            "Shields a wounded, unshielded ally. Prefers to stand between the ally and a hero.",
            false,
        ),
        AiArchetype::Controller => spell(
            skill,
            "Control",
            0,
            range,
            1,
            "On hit, roots and wets the target or consumes Wet to weaken it. Pushes or pulls one tile.",
            boss,
        ),
        AiArchetype::Skirmisher => spell(
            skill,
            "Movement",
            0,
            "Self",
            0,
            "Spends remaining MP after firing to retreat toward maximum range.",
            false,
        ),
        AiArchetype::Pursuer if k == MobKind::HollowEcho => spell(
            skill,
            "Stance",
            0,
            "Self",
            0,
            "Holds its ground even when no hero is in reach. Use the ring to practice positioning.",
            false,
        ),
        AiArchetype::Pursuer => spell(
            skill,
            "Movement",
            0,
            "Self",
            0,
            "Spends MP to approach a clear attack tile. Prefers a rear strike over a frontal hit.",
            false,
        ),
    }
}

pub(super) fn kit(k: MobKind) -> Vec<Value> {
    let (name, range, power, skill) = strike(k);
    if k == MobKind::BellArchon {
        return vec![
            spell(
                name,
                "Neutral",
                0,
                range,
                power,
                "The marked lane hits at round end. The Archon gains 12 shield if unshielded.",
                true,
            ),
            spell(
                skill,
                "Neutral",
                0,
                "Lanes",
                36,
                "Below 65% HP a second lane can appear. Below 30%, a cross hits for 44.",
                true,
            ),
            spell(
                "Chime Shield",
                "Guard",
                0,
                "Self",
                0,
                "In phase two, strike the ringing bell or step on its pad to cancel the pulse and expose the Archon for two rounds.",
                true,
            ),
        ];
    }
    let effect = match k {
        MobKind::BellHound => "Bites an adjacent hero. Followers have 13 base power.",
        MobKind::HollowEcho => {
            "Strikes from its starting tile. Break line of sight to avoid the pulse."
        }
        MobKind::ThornSprout => {
            "Strikes from a fixed position. Stay outside five tiles or behind cover."
        }
        _ => match k.archetype() {
            AiArchetype::Skirmisher => "Fires along a clear line. Prefers to shoot before moving.",
            AiArchetype::Pursuer => {
                "Closes in for a directional hit. Keep your back away from the pack."
            }
            AiArchetype::Protector => {
                "Attacks a visible hero when it has no wounded ally to protect."
            }
            AiArchetype::Controller => "Hits a visible hero and controls the survivor's position.",
        },
    };
    let boss = k == MobKind::Latchback;
    let secondary = trait_skill(k, skill, range, boss);
    let mut spells = vec![
        spell(name, "Neutral", 1, range, power, effect, boss),
        secondary,
    ];
    if boss {
        spells.push(spell("Slack Bell","Neutral",0,"Lane",24,"In the final crypt room the danger stripe alternates direction. If everyone dodges, Latchback takes 12 damage.",true));
    }
    spells
}
