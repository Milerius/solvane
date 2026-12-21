//! A single managed visit. Walking paths collapse to near/far. Door crossings
//! and `EngagePack` are checkpointed. Reveals use a separate durable seat bit.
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
    crossed: u8,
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
    Door(usize),
    EngagePack(usize, u8, u8),
    Clear,
    OpenBossChest(usize, u8, u8),
}

impl Visit {
    fn effective(self, i: usize) -> u8 {
        self.room + ((self.crossed >> i) & 1)
    }
    fn door(&mut self, i: usize) {
        if self.phase != Phase::Clear || self.room == 3 || self.crossed & (1 << i) != 0 {
            return;
        }
        self.crossed |= 1 << i;
        self.near &= !(1 << i);
        self.view[i] += 1;
        self.revision += 1;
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
            || self.crossed != 0
            || self.near & (1 << i) == 0
        {
            return;
        }
        self.revision += 1;
        let n = &mut self.starts[usize::from(self.room - 1)];
        *n = n.saturating_add(1);
        self.phase = Phase::Battle;
        self.near = 0;
    }

    fn clear(&mut self) {
        self.clears |= 1 << (self.room - 1);
        self.phase = Phase::Clear;
        self.revision += 1;
        if self.room == 3 {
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
            crossed: 0,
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
            out.push(Action::Connection(i));
            if s.online & (1 << i) == 0 {
                continue;
            }
            if s.phase != Phase::Battle {
                out.extend([Action::Walk(i), Action::Door(i)]);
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
            Action::Walk(i) => t.near ^= 1 << i,
            Action::Door(i) => t.door(i),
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
                s.clears == (1 << completed) - 1 && (s.crossed == 0 || s.phase == Phase::Clear)
            }),
            Property::always("single_pack_engagement", |_, s: &Visit| {
                !s.stale_start
                    && (0..3).all(|n| {
                        s.starts[n]
                            == u8::from(
                                n + 1 < usize::from(s.room)
                                    || n + 1 == usize::from(s.room) && s.phase != Phase::Walk,
                            )
                    })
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
                    s.view[i]
                        == if s.online & (1 << i) == 0 {
                            0
                        } else if s.crossed & (1 << i) != 0 {
                            s.room + 1
                        } else {
                            s.room
                        }
                })
            }),
            Property::sometimes("both_opened", |_, s: &Visit| s.first == [1, 1]),
            Property::sometimes("waiting_at_boss", |_, s: &Visit| s.view == [3, 2]),
        ]
    }
}

impl StatechartView for Dungeon {
    const NAME: &'static str = "dungeon_walkable_rooms";
    fn bounds(&self) -> String {
        "One run, 2 seats, 3 rooms, near/far paths, clear without wipe, current/stale/wrong run, cyclic retries".into()
    }
    fn state(s: &Visit) -> &'static str {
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
            Action::Door(_) => "last seat crosses",
            Action::EngagePack(..) => "engage pack",
            Action::Clear => "clear",
            _ => "reveal",
        }
    }
}
