//! The typed boundary between content and law. A script reads one frozen `Input`
//! as words and small integers, then answers with exactly one `Proposal`.
//! Names are checked by serde, authority by `Proposal::matches`. Every input is
//! quantized to a finite domain, so a reload can try all of them in advance.
mod ambient;
mod boss;
mod flavor;
mod npc;
#[cfg(test)]
mod tests;

pub(crate) use ambient::{AmbientEventProposal, Family, Phase, Weather, Zone};
pub(crate) use boss::{Bell, BossPhaseProposal, Moment};
pub(crate) use flavor::{FlavorChallengeProposal, Mount};
pub(crate) use npc::{Npc, NpcNarrativeProposal, Stage};

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Map, Value};
use sim_core::EmoteKind;

/// Script words with a complete list, for inputs that a reload enumerates.
macro_rules! words {
    ($(#[$meta:meta])* $name:ident { $($word:ident),+ $(,)? }) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
        $(#[$meta])*
        pub(crate) enum $name { $($word),+ }
        impl $name {
            pub const ALL: &[Self] = &[$(Self::$word),+];
        }
    };
}
use words;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Script {
    Quests,
    Boss,
    Ambient,
    Flavor,
}

impl Script {
    pub const ALL: [Self; 4] = [Self::Quests, Self::Boss, Self::Ambient, Self::Flavor];

    /// Installed file name and the reason shown to an author whose edit failed.
    pub const fn names(self) -> (&'static str, &'static str) {
        macro_rules! file {
            ($name:literal) => {
                ($name, concat!($name, " rejected, see the server log"))
            };
        }
        match self {
            Self::Quests => file!("act1_quests_and_npcs.luau"),
            Self::Boss => file!("belfry_boss_cues.luau"),
            Self::Ambient => file!("dawnbreak_ambient.luau"),
            Self::Flavor => file!("flavor_and_challenges.luau"),
        }
    }

    pub fn named(file: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|s| s.names().0 == file)
    }

    /// The first hook also answers for a module that returns a bare function.
    pub const fn hooks(self) -> &'static [&'static str] {
        match self {
            Self::Quests => &["narrative"],
            Self::Boss => &["taunt", "archon", "crypt"],
            Self::Ambient => &["bark", "world_event"],
            Self::Flavor => &["emote", "shrine", "challenge"],
        }
    }

    /// Every input this module can ever receive, grouped by hook.
    pub fn contexts(self) -> Vec<Input> {
        match self {
            Self::Quests => npc::contexts(),
            Self::Boss => boss::contexts(),
            Self::Ambient => ambient::contexts(),
            Self::Flavor => flavor::contexts(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Input {
    Ambient {
        cycle: u8,
        crowd: u8,
    },
    /// `beat` counts ten-second steps through a two-minute cycle.
    World {
        zone: Zone,
        phase: Phase,
        weather: Weather,
        crowd: u8,
        beat: u8,
    },
    Belfry {
        from: u8,
        to: u8,
    },
    /// `bell` is the pillar Rust has already chosen.
    Archon {
        moment: Moment,
        phase: u8,
        bell: Bell,
        party: u8,
    },
    Crypt {
        moment: Moment,
        room: u8,
        turn: u8,
        party: u8,
    },
    Npc {
        npc: Npc,
        stage: Stage,
        weather: Weather,
        phase: Phase,
        rank: u8,
    },
    Emote {
        mount: Mount,
        emote: EmoteKind,
        phase: Phase,
    },
    Shrine {
        phase: Phase,
        guild: u8,
        toll: u8,
    },
    /// `draw` is a server roll. Scripts weigh it and never roll their own.
    Challenge {
        zone: Zone,
        family: Family,
        draw: u8,
    },
}

impl Input {
    pub const fn hook(self) -> (Script, &'static str) {
        match self {
            Self::Ambient { .. } => (Script::Ambient, "bark"),
            Self::World { .. } => (Script::Ambient, "world_event"),
            Self::Belfry { .. } => (Script::Boss, "taunt"),
            Self::Archon { .. } => (Script::Boss, "archon"),
            Self::Crypt { .. } => (Script::Boss, "crypt"),
            Self::Npc { .. } => (Script::Quests, "narrative"),
            Self::Emote { .. } => (Script::Flavor, "emote"),
            Self::Shrine { .. } => (Script::Flavor, "shrine"),
            Self::Challenge { .. } => (Script::Flavor, "challenge"),
        }
    }

    /// The exact fields a script sees on `ctx`.
    pub fn fields(self) -> Map<String, Value> {
        match serde_json::to_value(self) {
            Ok(Value::Object(tagged)) => tagged
                .into_iter()
                .find_map(|(_, body)| match body {
                    Value::Object(fields) => Some(fields),
                    _ => None,
                })
                .unwrap_or_default(),
            _ => Map::new(),
        }
    }

    /// Whether `ctx.field` can ever hold this word. Catches misspelled branches
    /// that would otherwise be silently unreachable.
    pub fn can_hold(self, field: &str, word: &str) -> bool {
        let Ok(Value::Object(mut tagged)) = serde_json::to_value(self) else {
            return false;
        };
        for body in tagged.values_mut() {
            body[field] = Value::from(word);
        }
        serde_json::from_value::<Self>(Value::Object(tagged)).is_ok()
    }

    /// Turn a plain script table into the one proposal type this hook permits.
    pub fn decode(self, table: Value) -> Result<Proposal, String> {
        let proposal = match self {
            Self::Ambient { .. } => typed(table).map(|Bark { bark }| Proposal::Bark(bark)),
            Self::Belfry { .. } => typed(table).map(|Taunt { taunt }| match taunt {
                Speaker::Bellkeeper => Proposal::Bellkeeper,
                Speaker::Archon => Proposal::Archon,
            }),
            Self::World { .. } => typed(table).map(Proposal::Ambient),
            Self::Archon { .. } | Self::Crypt { .. } => typed(table).map(Proposal::Boss),
            Self::Npc { .. } => typed(table).map(Proposal::Npc),
            Self::Emote { .. } | Self::Shrine { .. } | Self::Challenge { .. } => {
                typed(table).map(Proposal::Flavor)
            }
        }?;
        if proposal.matches(self) {
            Ok(proposal)
        } else {
            Err(format!("{proposal:?} is not permitted for {self:?}"))
        }
    }
}

fn typed<T: DeserializeOwned>(table: Value) -> Result<T, String> {
    serde_json::from_value(table).map_err(|e| e.to_string())
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Bark {
    bark: u8,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Taunt {
    taunt: Speaker,
}

#[derive(Deserialize)]
enum Speaker {
    #[serde(rename = "npc_ambient_bellkeeper")]
    Bellkeeper,
    #[serde(rename = "mob_bell_archon")]
    Archon,
}

/// A request, never an effect. No variant can carry damage, items, currency,
/// positions or free text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Proposal {
    Bark(u8),
    Bellkeeper,
    Archon,
    Ambient(AmbientEventProposal),
    Boss(BossPhaseProposal),
    Npc(NpcNarrativeProposal),
    Flavor(FlavorChallengeProposal),
}

impl Proposal {
    /// Checked in the worker and again by the supervisor, which trusts neither
    /// the script nor the process that ran it.
    pub(super) fn matches(self, input: Input) -> bool {
        match (self, input) {
            (Self::Bark(line), Input::Ambient { cycle, crowd }) => {
                line <= 2 && cycle <= 2 && crowd <= 2
            }
            (Self::Bellkeeper | Self::Archon, Input::Belfry { from, to }) => {
                from >= 1 && from < to && to <= 3
            }
            (Self::Ambient(p), _) => p.fits(input),
            (Self::Boss(p), _) => p.fits(input),
            (Self::Npc(p), _) => p.fits(input),
            (Self::Flavor(p), _) => p.fits(input),
            _ => false,
        }
    }

    /// Cue frame: tag, kind, then a fixed index or a postcard body.
    pub fn packet(self) -> Vec<u8> {
        fn frame(kind: u8, body: &impl Serialize) -> Vec<u8> {
            postcard::to_extend(body, vec![0xb3, kind]).unwrap_or_default()
        }
        match self {
            Self::Bark(index) => vec![0xb3, 0, index],
            Self::Bellkeeper => vec![0xb3, 1, 0],
            Self::Archon => vec![0xb3, 1, 1],
            Self::Ambient(p) => frame(2, &p),
            Self::Boss(p) => frame(3, &p),
            Self::Npc(p) => frame(4, &p),
            Self::Flavor(p) => frame(5, &p),
        }
    }
}
