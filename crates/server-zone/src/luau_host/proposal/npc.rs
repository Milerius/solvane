//! Greetings, nudges and acting cues for `act1_quests_and_npcs.luau`. Quest
//! evidence, rewards and spoken text stay in Rust. This only directs the actor.
use super::{Input, Phase, Weather, words};
use serde::{Deserialize, Serialize};

words! {
    /// Island residents, then the five mainland guides.
    #[serde(rename_all = "snake_case")]
    Npc {
        ElderBellkeeper, Miller, Herbalist, Forester, Smith, Tailor, DrillGuide,
        CryptKeeper, Innkeeper, Merchant, Bellkeeper, Ferrymaster, GroveArchivist,
        TideCantor, RootWarden,
    }
}
words! {
    /// Progress on the quest this character gives, as committed by the server.
    #[serde(rename_all = "snake_case")]
    Stage { None, Offered, Active, Ready, Done }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Greeting {
    DawnWelcome,
    DayWelcome,
    DuskWelcome,
    LanternWelcome,
    RainCheck,
    MistCaution,
    VeteranSalute,
    Gratitude,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Hint {
    AcceptOffer,
    PrepareGear,
    FollowObjective,
    TurnIn,
    SeekNextGuide,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Emotion {
    Warm,
    Proud,
    Worried,
    Stern,
    Weary,
    Playful,
    Reverent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Gesture {
    Wave,
    Bow,
    Point,
    Beckon,
    HandOnHeart,
    ShieldEyes,
    RingBell,
    Shrug,
}

/// Recorded line keys from `assets/runtime/audio/voices_meta.json`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum VoiceClip {
    #[serde(rename = "greeting")]
    Greeting,
    #[serde(rename = "quest_fc01_elder")]
    ElderOpening,
    #[serde(rename = "quest_fc05_elder")]
    ElderFarewell,
    #[serde(rename = "quest_q1_1_map")]
    BridgeMap,
    #[serde(rename = "quest_q2_1_board")]
    FerryBoard,
    #[serde(rename = "quest_q2_2_ask")]
    CantorAsk,
    #[serde(rename = "quest_q2_3_spring")]
    ArchivistSpring,
    #[serde(rename = "quest_q2_4_warn")]
    WardenWarn,
    #[serde(rename = "quest_q2_4_key")]
    WardenKey,
}

impl VoiceClip {
    const fn spoken_by(self, npc: Npc) -> bool {
        match self {
            Self::Greeting => matches!(
                npc,
                Npc::Bellkeeper
                    | Npc::Ferrymaster
                    | Npc::GroveArchivist
                    | Npc::Merchant
                    | Npc::Tailor
                    | Npc::CryptKeeper
            ),
            Self::ElderOpening | Self::ElderFarewell => matches!(npc, Npc::ElderBellkeeper),
            Self::BridgeMap => matches!(npc, Npc::Bellkeeper),
            Self::FerryBoard => matches!(npc, Npc::Ferrymaster),
            Self::CantorAsk => matches!(npc, Npc::TideCantor),
            Self::ArchivistSpring => matches!(npc, Npc::GroveArchivist),
            Self::WardenWarn | Self::WardenKey => matches!(npc, Npc::RootWarden),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ActingCues {
    pub emotion: Emotion,
    pub gesture: Gesture,
    pub head_tilt_deg: i8,
    /// Absent for residents without a recorded voice.
    pub voice_clip_hint: Option<VoiceClip>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NpcNarrativeProposal {
    pub greeting: Greeting,
    pub hint: Option<Hint>,
    pub acting_cues: ActingCues,
}

impl NpcNarrativeProposal {
    pub(super) fn fits(self, input: Input) -> bool {
        let Input::Npc { npc, stage, .. } = input else {
            return false;
        };
        // A nudge must never contradict the committed quest stage.
        let honest = match self.hint {
            None => true,
            Some(Hint::AcceptOffer) => stage == Stage::Offered,
            Some(Hint::PrepareGear) => matches!(stage, Stage::Offered | Stage::Active),
            Some(Hint::FollowObjective) => stage == Stage::Active,
            Some(Hint::TurnIn) => stage == Stage::Ready,
            Some(Hint::SeekNextGuide) => stage == Stage::Done,
        };
        let cues = self.acting_cues;
        honest
            && (-20..=20).contains(&cues.head_tilt_deg)
            && cues.voice_clip_hint.is_none_or(|clip| clip.spoken_by(npc))
    }
}

impl Input {
    /// Level bands follow Act I: the island, the mainland roads and the Spire.
    pub fn npc(npc: Npc, stage: Stage, weather: Weather, phase: Phase, level: u16) -> Self {
        Self::Npc {
            npc,
            stage,
            weather,
            phase,
            rank: match level {
                0..=14 => 0,
                15..=24 => 1,
                _ => 2,
            },
        }
    }
}

pub(super) fn contexts() -> Vec<Input> {
    let mut all = Vec::new();
    for &npc in Npc::ALL {
        for &stage in Stage::ALL {
            for &weather in Weather::ALL {
                for &phase in Phase::ALL {
                    all.extend([1, 15, 25].map(|lv| Input::npc(npc, stage, weather, phase, lv)));
                }
            }
        }
    }
    all
}
