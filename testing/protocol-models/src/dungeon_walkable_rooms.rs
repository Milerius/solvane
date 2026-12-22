//! Each courtyard contracts to one node (near/far for interactions). Both
//! galleries keep all five treads. A seat can reverse at any time, including
//! while waiting for the last crossing. Reveals have separate durable bits.
use crate::chart::StatechartView;
use stateright::{Model, Property};

#[derive(Clone, Copy)]
pub(crate) struct Dungeon;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
enum Phase {
    Walk,
    Battle,
    Clear,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub(crate) struct Visit {
    room: u8,
    phase: Phase,
    revision: u8,
    paid_revision: u8,
    crossed: u8,
    position: [u8; 2],
    skipped: bool,
    exited: u8,
    near: u8,
    online: u8,
    view: [u8; 2],
    starts: [u8; 3],
    clears: u8,
    rewards: [u8; 2],
    opened: u8,
    durable_opened: u8,
    first: [u8; 2],
    stale_start: bool,
    stale_open: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Action {
    Recover,
    Connection(usize),
    Walk(usize),
    Step(usize, i8),
    Exit(usize),
    EngagePack(usize, u8, u8),
    Clear,
    OpenBossChest(usize, u8, u8),
}

impl Visit {
    fn effective(self, i: usize) -> u8 {
        1 + self.position[i] / 6
    }

    fn advance_revision(&mut self) {
        // Quotient the unbounded run counter into current vs stale requests.
        self.revision = 3 - self.revision;
    }

    fn step(&mut self, i: usize, delta: i8) {
        let Some(next) = self.position[i].checked_add_signed(delta) else {
            return;
        };
        let open = self.room - 1 + u8::from(self.phase == Phase::Clear);
        if delta.unsigned_abs() != 1 || next > 12 || next > 6 * open {
            return;
        }
        let previous = self.crossed;
        self.position[i] = next;
        self.near &= !(1 << i);
        self.view[i] = self.effective(i);
        if self.view[i] > self.room {
            self.crossed |= 1 << i;
        } else {
            self.crossed &= !(1 << i);
        }
        if self.crossed != previous {
            self.advance_revision();
        }
        if self.crossed == 3 {
            self.room += 1;
            self.crossed = 0;
            self.phase = Phase::Walk;
        }
    }

    fn engage(&mut self, i: usize, run: u8, rev: u8) {
        if run != 1
            || rev != self.revision
            || self.phase != Phase::Walk
            || self.online != 3
            || self.view != [self.room; 2]
            || self.near & (1 << i) == 0
        {
            return;
        }
        self.advance_revision();
        let n = &mut self.starts[usize::from(self.room - 1)];
        *n = n.saturating_add(1);
        self.phase = Phase::Battle;
        self.near = 0;
    }

    fn clear(&mut self) {
        self.clears |= 1 << (self.room - 1);
        self.phase = Phase::Clear;
        self.advance_revision();
        if self.room == 3 {
            self.paid_revision = self.revision;
            self.rewards = self.rewards.map(|n| n.saturating_add(1));
        }
    }

    fn open(&mut self, i: usize, run: u8, rev: u8) {
        if run != 1
            || rev != self.revision
            || self.phase != Phase::Clear
            || self.room != 3
            || self.near & (1 << i) == 0
        {
            return;
        }
        if self.durable_opened & (1 << i) == 0 {
            self.first[i] = self.first[i].saturating_add(1);
            self.durable_opened |= 1 << i;
        }
        self.opened |= 1 << i;
    }
}

impl Model for Dungeon {
    type State = Visit;
    type Action = Action;

    fn init_states(&self) -> Vec<Visit> {
        vec![Visit {
            room: 1,
            phase: Phase::Walk,
            revision: 1,
            paid_revision: 0,
            crossed: 0,
            position: [0; 2],
            skipped: false,
            exited: 0,
            near: 0,
            online: 3,
            view: [1, 1],
            starts: [0; 3],
            clears: 0,
            rewards: [0; 2],
            opened: 0,
            durable_opened: 0,
            first: [0; 2],
            stale_start: false,
            stale_open: false,
        }]
    }

    fn actions(&self, s: &Visit, out: &mut Vec<Action>) {
        out.push(Action::Recover);
        for i in 0..2 {
            if s.exited & (1 << i) != 0 {
                continue;
            }
            out.push(Action::Connection(i));
            if s.online & (1 << i) == 0 {
                continue;
            }
            if s.phase != Phase::Battle {
                out.extend([Action::Walk(i), Action::Exit(i)]);
                out.extend([-2, -1, 1, 2].map(|d| Action::Step(i, d)));
            }
            for (run, rev) in [(0, s.revision), (1, s.revision), (1, s.revision - 1)] {
                out.extend([
                    Action::EngagePack(i, run, rev),
                    Action::OpenBossChest(i, run, rev),
                ]);
            }
        }
        if s.phase == Phase::Battle && s.online != 0 {
            out.push(Action::Clear);
        }
    }

    fn next_state(&self, s: &Visit, a: Action) -> Option<Visit> {
        let mut t = *s;
        match a {
            // Recreate from the exact committed checkpoint, then mark_open
            // from SavedDescent::seats before any client sees the ceremony.
            Action::Recover => {
                t.online = 0;
                t.view = [0; 2];
                t.opened = t.durable_opened;
            }
            Action::Connection(i) => {
                t.online ^= 1 << i;
                t.view[i] = if t.online & (1 << i) != 0 {
                    t.effective(i)
                } else {
                    0
                };
            }
            Action::Walk(i) => {
                if s.position[i] == 6 * (s.room - 1) {
                    t.near ^= 1 << i;
                }
            }
            Action::Step(i, delta) => {
                t.step(i, delta);
                t.skipped |= s.position[i].abs_diff(t.position[i]) > 1;
            }
            Action::Exit(i) => {
                if s.position[i] == 12 && s.phase == Phase::Clear && s.room == 3 {
                    t.exited |= 1 << i;
                    t.online &= !(1 << i);
                    t.near &= !(1 << i);
                    t.view[i] = 0;
                }
            }
            Action::EngagePack(i, run, rev) => {
                t.engage(i, run, rev);
                t.stale_start |= (run, rev) != (1, s.revision) && t.starts != s.starts;
            }
            Action::Clear => t.clear(),
            Action::OpenBossChest(i, run, rev) => {
                t.open(i, run, rev);
                t.stale_open |= (run, rev) != (1, s.revision) && t.first != s.first;
            }
        }
        (t != *s).then_some(t)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![
            Property::always("door_locked_until_clear", |_, s: &Visit| {
                let completed = s.room - 1 + u8::from(s.phase == Phase::Clear);
                s.clears == (1 << completed) - 1
                    && (s.crossed == 0 || s.phase == Phase::Clear)
                    && s.position
                        .iter()
                        .all(|&p| u32::from(p) <= 6 * s.clears.count_ones())
            }),
            Property::always("continuous_steps_and_paid_exit", |_, s: &Visit| {
                !s.skipped
                    && (s.exited == 0 || s.clears == 7)
                    && s.exited & s.online == 0
                    && (0..2).all(|i| s.exited & (1 << i) == 0 || s.position[i] == 12)
            }),
            Property::always("single_pack_engagement", |_, s: &Visit| {
                !s.stale_start
                    && (s.phase != Phase::Battle || s.position == [6 * (s.room - 1); 2])
                    && (0..3).all(|n| {
                        s.starts[n]
                            == u8::from(
                                n + 1 < usize::from(s.room)
                                    || n + 1 == usize::from(s.room) && s.phase != Phase::Walk,
                            )
                    })
            }),
            Property::always("paid_walk_keeps_receipt_revision", |_, s: &Visit| {
                s.paid_revision == if s.clears == 7 { s.revision } else { 0 }
            }),
            Property::always("boss_chest_idempotent", |_, s: &Visit| {
                let won = s.clears == 7;
                !s.stale_open
                    && s.rewards == [u8::from(won); 2]
                    && s.opened == s.durable_opened
                    && (won || s.opened == 0)
                    && s.first == [s.opened & 1, s.opened >> 1]
            }),
            Property::always("party_room_coherence", |_, s: &Visit| {
                (0..2).all(|i| {
                    let room = 1 + s.position[i] / 6;
                    let connected = s.online & (1 << i) != 0;
                    s.view[i] == if connected { room } else { 0 }
                        && (s.crossed & (1 << i) != 0) == (room > s.room)
                })
            }),
            Property::sometimes("both_opened", |_, s: &Visit| s.first == [1, 1]),
            Property::sometimes("waiting_at_boss", |_, s: &Visit| {
                s.room == 2 && s.view == [3, 2] && s.crossed == 1
            }),
            Property::sometimes("reverse_both_flights", |_, s: &Visit| {
                s.room == 3 && s.position == [1, 7] && s.online == 3
            }),
            Property::sometimes("both_exited", |_, s: &Visit| s.exited == 3),
        ]
    }
}

impl StatechartView for Dungeon {
    const NAME: &'static str = "dungeon_walkable_rooms";
    fn bounds(&self) -> String {
        "1 run, 2 seats, 3 near/far rooms, 2 reversible 5-tread flights, invalid skips, clear without wipe, current/stale/wrong run, paid exits".into()
    }
    fn state(s: &Visit) -> &'static str {
        if s.exited == 3 {
            return "Outside";
        }
        match (s.room, s.phase) {
            (1, Phase::Walk) => "ExploreFirst",
            (1, Phase::Battle) => "FirstPack",
            (1, Phase::Clear) => "FirstDoor",
            (2, Phase::Walk) => "ExploreSecond",
            (2, Phase::Battle) => "SecondPack",
            (2, Phase::Clear) => "SecondDoor",
            (_, Phase::Walk) => "ExploreThird",
            (_, Phase::Battle) => "Boss",
            (_, Phase::Clear) if s.opened == 3 => "BothRevealed",
            _ => "PaidChest",
        }
    }
    fn step(a: Action) -> &'static str {
        match a {
            Action::Step(..) => "last seat crosses",
            Action::Exit(_) => "last seat exits",
            Action::EngagePack(..) => "engage pack",
            Action::Clear => "clear",
            _ => "reveal",
        }
    }
}
