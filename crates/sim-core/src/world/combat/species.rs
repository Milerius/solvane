//! Wire order is append-only. Every species has one combat profile.

use serde::{Deserialize, Serialize};

/// Stable monster catalog codes.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[repr(u8)]
pub enum MobKind {
    /// Valdoria melee hunter.
    BellHound = 0,
    /// Solmere ranged guardian.
    TideSentinel = 1,
    /// Aethelwood spirit.
    ThornWisp = 2,
    /// Personal training opponent.
    HollowEcho = 3,
    /// Amphitheater spirit.
    EchoWisp,
    /// Rooted grove ambusher.
    ThornSprout,
    /// Armored grove defender.
    Briarback,
    /// Meadow runner.
    BellPup,
    /// Grove pack hunter.
    WildBellHound,
    /// Quarry shield bearer.
    ChalkBeetle,
    /// Courtyard guardian.
    CloisterSentinel,
    /// Keeper of the Slack Bell.
    Latchback,
    /// Spire tender.
    BellArchon = 12,
    /// Nave protector.
    BronzeSentinel,
    /// Gallery controller.
    TideLurker,
    /// Gallery pursuer.
    ThornStalker,
    /// Nave skirmisher, distinct from the Ring's stationary tutorial echo.
    BelfryEcho,
}

/// Tactical policy chosen by species.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AiArchetype {
    /// Close for a directional strike.
    Pursuer,
    /// Shoot and withdraw.
    Skirmisher,
    /// Interpose and guard wounded allies.
    Protector,
    /// Deny movement and displace enemies.
    Controller,
}

impl MobKind {
    /// Every species has a stable tactical policy.
    pub const fn archetype(self) -> AiArchetype {
        use AiArchetype::{Controller, Protector, Pursuer, Skirmisher};
        match self {
            Self::BellHound
            | Self::WildBellHound
            | Self::BellPup
            | Self::HollowEcho
            | Self::ThornStalker => Pursuer,
            Self::TideSentinel | Self::EchoWisp | Self::BelfryEcho => Skirmisher,
            Self::ChalkBeetle | Self::Briarback | Self::CloisterSentinel | Self::BronzeSentinel => {
                Protector
            }
            Self::ThornWisp
            | Self::ThornSprout
            | Self::Latchback
            | Self::TideLurker
            | Self::BellArchon => Controller,
        }
    }

    /// Affinity of the natural attack. A pursuer bites without one.
    pub const fn element(self) -> Option<super::Element> {
        match self.archetype() {
            AiArchetype::Controller => Some(super::Element::Solar),
            AiArchetype::Skirmisher => Some(super::Element::Tide),
            AiArchetype::Protector => Some(super::Element::Root),
            AiArchetype::Pursuer => None,
        }
    }

    /// Percentage reduction in Solar, Tide, Gale and Root order.
    pub const fn resistances(self) -> [i16; 4] {
        match self {
            Self::HollowEcho | Self::BelfryEcho | Self::BellArchon => [0; 4],
            Self::BellHound => [15, -15, 0, 0],
            Self::TideSentinel | Self::TideLurker => [0, 20, -10, -20],
            Self::ThornWisp | Self::ThornStalker => [-20, 0, 10, 20],
            Self::EchoWisp => [0, -15, 15, 0],
            Self::ThornSprout => [-20, 5, 0, 15],
            Self::Briarback => [-15, 0, -5, 20],
            Self::BellPup => [5, -10, 0, 0],
            Self::WildBellHound => [10, -10, 10, 0],
            Self::ChalkBeetle => [10, -20, 0, 15],
            Self::CloisterSentinel | Self::BronzeSentinel => [15, 5, -15, 0],
            Self::Latchback => [-10, 15, 0, 10],
        }
    }

    /// Base health, lock and dodge.
    pub const fn stats(self, leader: bool) -> (u32, u16, u16) {
        match self {
            Self::BellHound => (if leader { 72 } else { 48 }, 35, 20),
            Self::TideSentinel | Self::TideLurker => (82, 25, 30),
            Self::ThornWisp | Self::ThornStalker => (68, 15, 40),
            Self::HollowEcho => (42, 0, 0),
            Self::EchoWisp => (54, 5, 35),
            Self::ThornSprout => (62, 20, 0),
            Self::Briarback => (92, 35, 5),
            Self::BellPup => (46, 10, 20),
            Self::WildBellHound => (84, 25, 30),
            Self::ChalkBeetle => (88, 30, 10),
            Self::CloisterSentinel => (105, 30, 20),
            Self::Latchback => (190, 40, 15),
            Self::BronzeSentinel => (72, 30, 20),
            Self::BelfryEcho => (48, 5, 35),
            Self::BellArchon => (360, 0, 0),
        }
    }

    pub(super) const fn points(self) -> (u8, u8) {
        match self {
            Self::ThornSprout => (1, 0),
            Self::Briarback | Self::ChalkBeetle => (1, 2),
            Self::BellPup | Self::WildBellHound => (1, 4),
            Self::Latchback => (2, 2),
            _ => (1, 3),
        }
    }

    /// True for species exclusive to the starter sanctuary.
    pub const fn starter(self) -> bool {
        matches!(
            self,
            Self::HollowEcho | Self::ThornSprout | Self::CloisterSentinel | Self::Latchback
        )
    }

    /// Stable roster entry, shared by patrol hover and combat.
    pub fn name_key(self, mob_id: u8, leader: bool) -> &'static str {
        match self {
            Self::BellHound if mob_id < 2 && leader => "mob_bell_hound_alpha",
            Self::BellHound if mob_id < 2 => "mob_bell_hound_pup",
            Self::BellHound => "mob_bell_hound",
            Self::TideSentinel => "mob_tide_sentinel",
            Self::ThornWisp => "mob_thorn_wisp",
            Self::HollowEcho => "mob_hollow_echo",
            Self::BelfryEcho => "mob_belfry_echo",
            Self::EchoWisp => "mob_echo_wisp",
            Self::ThornSprout => "mob_thorn_sprout",
            Self::Briarback => "mob_briarback",
            Self::BellPup => "mob_bell_pup",
            Self::WildBellHound => "mob_wild_bell_hound",
            Self::ChalkBeetle => "mob_chalk_beetle",
            Self::CloisterSentinel => "mob_cloister_sentinel",
            Self::Latchback => "mob_latchback",
            Self::BronzeSentinel => "mob_bronze_sentinel",
            Self::TideLurker => "mob_tide_lurker",
            Self::ThornStalker => "mob_thorn_stalker",
            Self::BellArchon => "mob_bell_archon",
        }
    }
}
