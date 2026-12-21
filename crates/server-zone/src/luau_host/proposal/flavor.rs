//! Emotes, shrine rituals and optional objectives for
//! `flavor_and_challenges.luau`. Rust rolls the draw and pays any bonus.
use super::{Family, Input, Phase, Zone, words};
use serde::{Deserialize, Serialize};
use sim_core::{Challenge, EmoteKind};

words! {
    #[serde(rename_all = "snake_case")]
    Mount { OnFoot, SkyDrake, SunStrider, ReefSkimmer }
}

const EMOTES: [EmoteKind; 4] = [
    EmoteKind::Wave,
    EmoteKind::Bow,
    EmoteKind::OverHere,
    EmoteKind::ClassGreeting,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Motion {
    SolarBreath,
    SunStrut,
    MistSpray,
    CloakSweep,
    LanternTwirl,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Pattern {
    Round,
    Answer,
    Cascade,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum FlavorChallengeProposal {
    Quiet,
    Flourish {
        motion: Motion,
        beats: u8,
    },
    Ritual {
        pattern: Pattern,
        tolls: u8,
        glow_pct: u8,
    },
    Challenge {
        pick: Challenge,
    },
}

impl FlavorChallengeProposal {
    pub(super) fn fits(self, input: Input) -> bool {
        match (self, input) {
            (Self::Quiet, Input::Emote { .. } | Input::Shrine { .. } | Input::Challenge { .. }) => {
                true
            }
            (Self::Flourish { motion, beats }, Input::Emote { mount, .. }) => {
                let rider = match motion {
                    Motion::SolarBreath => Mount::SkyDrake,
                    Motion::SunStrut => Mount::SunStrider,
                    Motion::MistSpray => Mount::ReefSkimmer,
                    Motion::CloakSweep | Motion::LanternTwirl => Mount::OnFoot,
                };
                rider == mount && (1..=4).contains(&beats)
            }
            (
                Self::Ritual {
                    tolls, glow_pct, ..
                },
                Input::Shrine { .. },
            ) => (1..=8).contains(&tolls) && glow_pct <= 100,
            (Self::Challenge { .. }, Input::Challenge { zone, family, .. }) => family.roams(zone),
            _ => false,
        }
    }
}

pub(super) fn contexts() -> Vec<Input> {
    let mut all = Vec::new();
    for &mount in Mount::ALL {
        for emote in EMOTES {
            all.extend(Phase::ALL.iter().map(|&phase| Input::Emote {
                mount,
                emote,
                phase,
            }));
        }
    }
    for &phase in Phase::ALL {
        for guild in 0..4 {
            all.extend((0..8).map(|toll| Input::Shrine { phase, guild, toll }));
        }
    }
    for &zone in Zone::ALL {
        // Rust only offers an objective against a family that lives here.
        for &family in Family::ALL.iter().filter(|f| f.roams(zone)) {
            all.extend((0..12).map(|draw| Input::Challenge { zone, family, draw }));
        }
    }
    all
}
