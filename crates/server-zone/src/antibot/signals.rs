//! Fixed-size evidence windows. An update is one ring write plus at most one
//! pass over eight lanes. Nothing allocates and nothing rescans history.
use proto::WorldClientIntent as Intent;

const WINDOW: u8 = 32;
const LANES: usize = 8;
/// Two rests match within this many microseconds. Trained drummers miss a beat
/// by several milliseconds, before a browser and a network add their own.
const TOLERANCE: u32 = 2_000;
/// Consecutive matches before a loop counts as evidence at all.
const REPLAY: u8 = 64;

/// What a request aims at. Every variant except `Walk` is one deliberate press:
/// the client ignores key auto-repeat and drives none of them from a timer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Act {
    Walk(i32, i32),
    Cell(i8, i8),
    Harvest(u8),
    Workshop(u8),
    Emote(sim_core::EmoteKind),
    Story(u8),
    EndTurn,
    Craft(u8),
}

impl Act {
    pub fn of(input: &Intent) -> Option<Self> {
        Some(match *input {
            Intent::MoveTo { x_mm, z_mm } => {
                Self::Walk(x_mm.div_euclid(1000), z_mm.div_euclid(1000))
            }
            Intent::CombatCast { gx, gz, .. }
            | Intent::CombatMove { gx, gz }
            | Intent::CombatPlace { gx, gz } => Self::Cell(gx, gz),
            Intent::HarvestNode(node) => Self::Harvest(node),
            Intent::UseWorkshop(station) => Self::Workshop(station),
            Intent::TriggerEmote(kind) => Self::Emote(kind),
            Intent::StoryStep(code) => Self::Story(code),
            Intent::CombatEndTurn => Self::EndTurn,
            // A held direction on a 144 Hz client can be perfectly periodic.
            // Cadence alone may raise diagnostics, never the macro streak.
            _ => return None,
        })
    }

    pub fn deliberate(self) -> bool {
        !matches!(self, Self::Walk(..))
    }

    // Dialogue and turn buttons have no target to vary.
    pub fn aimed(self) -> bool {
        !matches!(self, Self::Story(_) | Self::EndTurn)
    }
}

/// Rolling sums over the last 32 gaps, exact in integers.
#[derive(Default)]
pub(super) struct Gaps {
    ring: [u32; WINDOW as usize],
    next: u8,
    len: u8,
    short: u8,
    sum: u64,
    squares: u64,
}

impl Gaps {
    /// Callers bound `us` to one second, so no sum or product can overflow.
    pub fn push(&mut self, us: u32) {
        let old = std::mem::replace(&mut self.ring[usize::from(self.next)], us);
        self.next = (self.next + 1) % WINDOW;
        if self.len == WINDOW {
            self.short -= u8::from(old < 10_000);
            self.sum -= u64::from(old);
            self.squares -= u64::from(old).pow(2);
        } else {
            self.len += 1;
        }
        self.short += u8::from(us < 10_000);
        self.sum += u64::from(us);
        self.squares += u64::from(us).pow(2);
    }

    /// Population variance below (1 ms)^2 with a sub-10 ms mean.
    pub fn regular(&self) -> bool {
        let n = u64::from(self.len);
        n >= 16
            && self.sum < 10_000 * n
            && n * self.squares - self.sum * self.sum < 1_000_000 * n * n
    }

    /// Nine of ten gaps are too short for a hand.
    pub fn rapid(&self) -> bool {
        self.len >= 16 && u16::from(self.short) * 10 >= u16::from(self.len) * 9
    }

    /// A single delayed packet train arrives with almost no time between frames.
    pub fn spread(&self) -> bool {
        self.sum >= 250 * u64::from(self.len)
    }
}

/// One bit per movement request, newest in the lowest bit, set when denied.
#[derive(Default)]
pub(super) struct Moves {
    denied: u32,
    len: u32,
}

impl Moves {
    pub fn push(&mut self) {
        self.denied <<= 1;
        self.len = (self.len + 1).min(u32::BITS);
    }

    pub fn deny(&mut self) {
        self.denied |= u32::from(self.len != 0);
    }

    pub fn mostly_denied(&self) -> bool {
        self.len >= 10 && self.denied.count_ones() * 2 >= self.len
    }

    pub fn impossible(&self) -> bool {
        self.denied.count_ones() >= 10
    }
}

/// A script replays the same choices with the same rests. Compare each step
/// with the one `k` steps earlier for every route of one to eight steps.
///
/// ponytail: any mismatch restarts the count, so 2 ms of added noise evades
/// this. Widening it trades missed bots for accused people. Do not, without
/// labelled production traces.
#[derive(Default)]
pub(super) struct Routine {
    steps: [(u32, Option<Act>); LANES],
    next: usize,
    runs: [u8; LANES],
}

impl Routine {
    pub fn push(&mut self, rest: u32, act: Act) {
        // Frames released together after a stall say nothing about the hand.
        let paced = rest >= 10_000;
        for (k, run) in (1..=LANES).zip(&mut self.runs) {
            let (before, choice) = self.steps[(self.next + LANES - k) % LANES];
            let same = paced && choice == Some(act) && rest.abs_diff(before) <= TOLERANCE;
            *run = if same { run.saturating_add(1) } else { 0 };
        }
        self.steps[self.next] = (rest, Some(act));
        self.next = (self.next + 1) % LANES;
    }

    pub fn scripted(&self) -> bool {
        self.runs.iter().any(|&n| n >= REPLAY)
    }
}
