//! World events for `dawnbreak_ambient.luau`. Rust owns the sky, spawns and
//! buffs. A script may only suggest which announcement suits them.
use super::{Input, words};
use serde::{Deserialize, Serialize};

words! {
    #[serde(rename_all = "snake_case")]
    Zone { Dawnbreak, Valdoria, Solmere, Aethelwood }
}
// Phase and weather keep the names used by `sim_core::world_time` and the client.
words! { Phase { Dawn, Morning, Noon, Sunset, Twilight, LanternNight } }
words! { Weather { SunlitBreeze, PetalGusts, MorningMist, AlpineRain } }
words! {
    #[serde(rename_all = "snake_case")]
    Family { BriarThorn, Clockwork, Hollow, SaltReef, SunMeadow }
}

impl Family {
    /// Home ranges from `data/content/monsters.toml`.
    pub const fn roams(self, zone: Zone) -> bool {
        match self {
            Self::BriarThorn => !matches!(zone, Zone::Solmere),
            Self::Clockwork => matches!(zone, Zone::Valdoria),
            Self::Hollow | Self::SunMeadow => matches!(zone, Zone::Dawnbreak),
            Self::SaltReef => matches!(zone, Zone::Solmere | Zone::Valdoria),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Mood {
    Drift,
    Ambush,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Haven {
    Inn,
    Cloister,
    GuildShrine,
    TideAbbey,
    CanopyHall,
}

impl Haven {
    const fn stands_in(self, zone: Zone) -> bool {
        match self {
            Self::Inn | Self::Cloister => matches!(zone, Zone::Dawnbreak),
            Self::GuildShrine => matches!(zone, Zone::Valdoria),
            Self::TideAbbey => matches!(zone, Zone::Solmere),
            Self::CanopyHall => matches!(zone, Zone::Aethelwood),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Resource {
    LeyHerb,
    TidePearl,
    AmberShard,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum AmbientEventProposal {
    Quiet,
    LanternWisps { mood: Mood, wisps: u8 },
    DawnChime { chimes: u8, blessing_minutes: u8 },
    RainShelter { haven: Haven, urgency: u8 },
    Archmonster { family: Family },
    HarvestBloom { resource: Resource, nodes: u8 },
}

impl AmbientEventProposal {
    pub(super) fn fits(self, input: Input) -> bool {
        let Input::World {
            zone,
            phase,
            weather,
            crowd,
            ..
        } = input
        else {
            return false;
        };
        match self {
            Self::Quiet => true,
            // Nobody is ambushed in an empty zone.
            Self::LanternWisps { mood, wisps } => {
                matches!(phase, Phase::Twilight | Phase::LanternNight)
                    && (1..=6).contains(&wisps)
                    && (mood == Mood::Drift || crowd > 0)
            }
            Self::DawnChime {
                chimes,
                blessing_minutes,
            } => phase == Phase::Dawn && (1..=5).contains(&chimes) && blessing_minutes <= 5,
            Self::RainShelter { haven, urgency } => {
                weather == Weather::AlpineRain
                    && haven.stands_in(zone)
                    && (1..=3).contains(&urgency)
            }
            Self::Archmonster { family } => crowd > 0 && family.roams(zone),
            Self::HarvestBloom { nodes, .. } => crowd > 0 && (1..=3).contains(&nodes),
        }
    }
}

impl Input {
    /// Quantize live room facts into the domain that a reload has checked.
    pub fn world(zone: Zone, phase: Phase, weather: Weather, peers: usize, tick: u64) -> Self {
        Self::World {
            zone,
            phase,
            weather,
            crowd: match peers {
                0 => 0,
                1..=4 => 1,
                5..=31 => 2,
                _ => 3,
            },
            beat: u8::try_from(tick / 100 % 12).unwrap_or_default(),
        }
    }
}

pub(super) fn contexts() -> Vec<Input> {
    let mut all: Vec<_> = (0..3)
        .flat_map(|cycle| (0..3).map(move |crowd| Input::Ambient { cycle, crowd }))
        .collect();
    for &zone in Zone::ALL {
        for &phase in Phase::ALL {
            for &weather in Weather::ALL {
                for peers in [0, 1, 5, 32] {
                    for beat in 0..12 {
                        all.push(Input::world(zone, phase, weather, peers, beat * 100));
                    }
                }
            }
        }
    }
    all
}
