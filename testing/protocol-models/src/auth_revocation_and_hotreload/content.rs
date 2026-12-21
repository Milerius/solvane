//! Equality abstraction of a checked increasing version. At most three names
//! are retained (live and two pins). Recycling only forgotten names allows
//! arbitrarily many swaps without aliasing any observable snapshot.
use super::Action;
use Command::{
    Archive, CommitPlacement, EndBattle, Join, Publish, Ready, ReloadContent, StartBattle, Validate,
};
use Writer::{Archived, Building, Idle, Prepared};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
enum Writer {
    Idle,
    Building(bool),
    Prepared(u8),
    Archived(u8),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
enum Phase {
    Staged,
    Placement,
    Joined,
    Active,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
struct Battle {
    phase: Phase,
    selected: u8,
    rules: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub(super) struct Store {
    live: u8,
    latest_valid: u8,
    expected: Option<u8>,
    writer: Writer,
    battles: [Option<Battle>; 2],
    pub(super) rejected: bool,
    pub(super) stale_start: bool,
    changed_pin: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Command {
    ReloadContent(bool),
    Validate,
    Archive(bool),
    Publish,
    StartBattle(usize),
    CommitPlacement(usize),
    Join(usize),
    Ready(usize),
    EndBattle(usize),
}

impl Store {
    pub(super) fn initial() -> Self {
        Self {
            live: 1,
            latest_valid: 1,
            expected: None,
            writer: Writer::Idle,
            battles: [None; 2],
            rejected: false,
            stale_start: false,
            changed_pin: false,
        }
    }

    pub(super) fn actions(out: &mut Vec<Action>) {
        out.extend(
            [
                ReloadContent(true),
                ReloadContent(false),
                Validate,
                Archive(true),
                Archive(false),
                Publish,
                StartBattle(0),
                StartBattle(1),
                CommitPlacement(0),
                CommitPlacement(1),
                Join(0),
                Join(1),
                Ready(0),
                Ready(1),
                EndBattle(0),
                EndBattle(1),
            ]
            .map(Action::Content),
        );
    }

    fn fresh(self) -> Option<u8> {
        (1..=4).find(|&v| v != self.live && self.battles.iter().flatten().all(|b| b.selected != v))
    }

    pub(super) fn step(mut self, action: Command) -> Option<Self> {
        let before = self;
        let staging = self
            .battles
            .iter()
            .flatten()
            .any(|b| b.phase == Phase::Staged);
        match (action, self.writer) {
            // ContentStore::reload holds writer across prepare, persist and swap.
            (ReloadContent(valid), Idle) => self.writer = Building(valid),
            (Validate, Building(true)) => self.writer = Prepared(self.fresh()?),
            (Validate, Building(false)) | (Archive(false), Prepared(_)) => {
                self.writer = Idle;
                self.rejected = true;
            }
            (Archive(true), Prepared(v)) => self.writer = Archived(v),
            (Publish, Archived(v)) => {
                self.live = v;
                self.writer = Idle;
                self.rejected = false;
            }
            // combat_sheet loads one Arc after the build read. stage_seat clones
            // it only for a new battle. save_encounter can await across a swap.
            (StartBattle(i), _) if !staging && self.battles[i].is_none() => {
                self.battles[i] = Some(Battle {
                    phase: Phase::Staged,
                    selected: before.latest_valid,
                    rules: self.live,
                });
            }
            (CommitPlacement(i), _) if self.battles[i]?.phase == Phase::Staged => {
                self.battles[i].as_mut()?.phase = Phase::Placement;
            }
            (Join(i), _) if !staging && self.battles[i]?.phase == Phase::Placement => {
                self.battles[i].as_mut()?.phase = Phase::Joined;
            }
            (Ready(i), _)
                if !staging
                    && matches!(self.battles[i]?.phase, Phase::Placement | Phase::Joined) =>
            {
                self.battles[i].as_mut()?.phase = Phase::Active;
            }
            (EndBattle(i), _) if !staging && self.battles[i]?.phase == Phase::Active => {
                self.battles[i] = None;
            }
            _ => return None,
        }
        // Only a successful archived publication changes the required handle.
        match action {
            // Allocate once. A battle may retire between validation and
            // publication, freeing a different symbolic name.
            Validate if before.writer == Building(true) => self.expected = before.fresh(),
            Archive(false) => self.expected = None,
            Publish if matches!(before.writer, Archived(_)) => {
                if let Some(version) = before.expected {
                    self.latest_valid = version;
                }
            }
            _ => {}
        }
        if self.writer == Idle {
            self.expected = None;
        }
        for (old, new) in before.battles.into_iter().zip(self.battles) {
            if let Some(b) = new {
                if let Some(previous) = old {
                    self.changed_pin |= b.rules != previous.rules;
                } else {
                    self.stale_start |= b.rules != before.latest_valid;
                }
            }
        }
        Some(self)
    }

    pub(super) fn valid(self) -> bool {
        self.live == self.latest_valid
    }

    pub(super) fn pinned(self) -> bool {
        !self.changed_pin && self.battles.iter().flatten().all(|b| b.rules == b.selected)
    }

    pub(super) fn split(self) -> bool {
        matches!(self.battles, [Some(a), Some(b)] if a.phase == Phase::Active
            && b.phase == Phase::Active && a.rules != b.rules && b.rules == self.live)
    }

    pub(super) fn overlapped(self) -> bool {
        self.battles
            .iter()
            .flatten()
            .any(|b| b.phase == Phase::Staged && b.rules != self.live)
    }

    pub(super) fn label(self) -> &'static str {
        match self.writer {
            Writer::Building(_) => "Validating",
            Writer::Prepared(_) => "Prepared",
            Writer::Archived(_) => "Archived",
            Writer::Idle if self.rejected => "Rejected",
            Writer::Idle if self.split() => "DifferentPins",
            Writer::Idle if self.overlapped() => "ReloadDuringAdmission",
            Writer::Idle if self.battles.iter().any(Option::is_some) => "Pinned",
            Writer::Idle => "Live",
        }
    }
}
