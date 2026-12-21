//! Bell-Archon and Silent Crypt staging for `belfry_boss_cues.luau`. Thresholds,
//! damage, the exposed pillar and hazard tiles are already committed in Rust.
use super::{Input, words};
use serde::{Deserialize, Serialize};

words! {
    /// The committed transition that asked for a cue.
    #[serde(rename_all = "snake_case")]
    Moment { Door, Engage, Phase, Pulse }
}
words! {
    /// Resonant pillars in `kernel::dungeon::BELL_SOCKETS` order.
    #[serde(rename_all = "snake_case")]
    Bell { West, East, North, South }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Motif {
    Ascend,
    Hush,
    Toll,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Tell {
    StripeGlow,
    DustFall,
    ChainRattle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum CryptLine {
    WatchTheFloor,
    KeepTogether,
    LatchbackStirs,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum BossPhaseProposal {
    Quiet,
    ChimeShield {
        rings: u8,
        telegraph_ticks: u8,
    },
    BellPillars {
        order: [Bell; 4],
        interval_ticks: u8,
    },
    Enrage {
        tempo_pct: u8,
        tremor: u8,
    },
    Fanfare {
        motif: Motif,
        swell: u8,
    },
    CryptTrap {
        tell: Tell,
        lead_ticks: u8,
    },
    CryptDialogue {
        line: CryptLine,
    },
}

impl BossPhaseProposal {
    pub(super) fn fits(self, input: Input) -> bool {
        match (self, input) {
            (Self::Quiet, Input::Archon { .. } | Input::Crypt { .. }) => true,
            (
                Self::Fanfare { swell, .. },
                Input::Archon { moment, .. } | Input::Crypt { moment, .. },
            ) => moment == Moment::Door && (1..=3).contains(&swell),
            (
                Self::ChimeShield {
                    rings,
                    telegraph_ticks,
                },
                Input::Archon { phase: 1, .. },
            ) => (1..=4).contains(&rings) && (5..=30).contains(&telegraph_ticks),
            // The lights must start at the pillar that is truly exposed and
            // visit each bell once, or they would teach the wrong mechanic.
            (
                Self::BellPillars {
                    order,
                    interval_ticks,
                },
                Input::Archon { phase: 2, bell, .. },
            ) => {
                order[0] == bell
                    && Bell::ALL.iter().all(|b| order.contains(b))
                    && (2..=15).contains(&interval_ticks)
            }
            (Self::Enrage { tempo_pct, tremor }, Input::Archon { phase: 3, .. }) => {
                (100..=150).contains(&tempo_pct) && tremor <= 3
            }
            (Self::CryptTrap { lead_ticks, .. }, Input::Crypt { moment, .. }) => {
                moment == Moment::Pulse && (5..=20).contains(&lead_ticks)
            }
            (Self::CryptDialogue { line }, Input::Crypt { room, .. }) => {
                line != CryptLine::LatchbackStirs || room == 3
            }
            _ => false,
        }
    }
}

pub(super) fn contexts() -> Vec<Input> {
    let mut all = vec![
        Input::Belfry { from: 1, to: 2 },
        Input::Belfry { from: 1, to: 3 },
        Input::Belfry { from: 2, to: 3 },
    ];
    for &moment in Moment::ALL {
        for step in 1..=3 {
            for party in 1..=4 {
                all.extend(Bell::ALL.iter().map(|&bell| Input::Archon {
                    moment,
                    phase: step,
                    bell,
                    party,
                }));
                all.extend((0..4).map(|turn| Input::Crypt {
                    moment,
                    room: step,
                    turn,
                    party,
                }));
            }
        }
    }
    // Keep each hook contiguous for readable validation reports.
    all.sort_by_key(|input| input.hook().1);
    all
}
