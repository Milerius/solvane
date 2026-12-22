//! One public patrol. Seat bits identify characters even after withdrawal.
//! The mailbox runs monster turns inside `EndTurn`. A lethal hit is a choice
//! over enemy HP, independent of the payment and receipt being checked.
use stateright::{Model, Property};

mod view;

#[derive(Clone, Copy)]
pub(crate) struct Lifecycle;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
enum Phase {
    Placement,
    Active,
    Victory,
    Defeat,
    Retreat,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub(crate) struct Battle {
    phase: Phase,
    revision: u8,
    ready_mask: u8,
    placement: [u8; 2],
    companion: u8,
    fight: u8,
    board: u8,
    seats: u8,
    online: u8,
    grace: u8,
    leases: u8,
    ended_event: bool,
    active: usize,
    enemies: u8,
    ap: u8,
    mp: u8,
    lp: [u8; 2],
    cooldown: [u8; 2],
    casts: u8,
    facing: u8,
    receipt: u8,
    credits: [u8; 2],
    modal: u8,
    stale_change: bool,
    illegal_spend: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Deploy {
    Place(u8),
    Ready,
    Unready,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Action {
    Deploy(usize, u8, Deploy),
    Face(usize, u8),
    Move(usize),
    Cast(usize, u8, bool),
    End(bool),
    Disconnect(usize),
    Reconnect(usize),
    Expire(usize),
    PlacementTimeout,
    ExpireAll,
    Recover,
    Retreat(usize),
    RetryVictory,
    Release,
    Continue(usize),
    Rematch,
}

/// A representative generation per reservation. Public Genesis IDs occupy
/// 8..=13. The two fixed dungeon spines have separate IDs 14 and 15.
fn generated(fight: u8) -> u8 {
    8 + fight % 6
}

/// A seat that withdrew holds no deployment tile.
const GONE: u8 = 4;

impl Battle {
    fn reserved(fight: u8) -> Self {
        Self {
            phase: Phase::Placement,
            revision: 1,
            ready_mask: 0,
            placement: [0, 1],
            companion: 2,
            fight,
            board: generated(fight),
            seats: 3,
            online: 3,
            grace: 0,
            leases: 3,
            ended_event: false,
            active: 0,
            enemies: 3,
            ap: 6,
            mp: 3,
            lp: [6; 2],
            cooldown: [0; 2],
            casts: 0,
            facing: 0,
            receipt: 0,
            credits: [0; 2],
            modal: 0,
            stale_change: false,
            illegal_spend: false,
        }
    }

    fn deploy(&mut self, i: usize, revision: u8, op: Deploy) {
        if revision != self.revision {
            return;
        }
        let bit = 1 << i;
        match op {
            Deploy::Place(p) if self.ready_mask & bit == 0 && !self.placement.contains(&p) => {
                // The unowned companion yields its tile. A human never does.
                if p == self.companion {
                    self.companion = self.placement[i];
                }
                self.placement[i] = p;
            }
            Deploy::Ready => self.ready_mask |= bit,
            Deploy::Unready => self.ready_mask &= !bit,
            Deploy::Place(_) => {}
        }
        if self.ready_mask == self.seats {
            self.phase = Phase::Active;
            // Forget starting cells after initiative.
            self.placement = [0; 2];
            self.companion = 0;
            self.active = usize::from(self.seats == 2);
        }
    }

    fn settle(&mut self) {
        for (i, n) in self.credits.iter_mut().enumerate() {
            let bit = 1 << i;
            if self.seats & bit != 0 && self.receipt & bit == 0 {
                *n = n.saturating_add(1);
                self.receipt |= bit;
            }
        }
    }

    fn finish(&mut self, phase: Phase) {
        self.phase = phase;
        if phase == Phase::Victory {
            self.settle();
        }
        if phase != Phase::Retreat {
            self.modal = self.online & self.seats;
        }
        self.grace = 0;
        self.ended_event = true;
    }

    fn end(&mut self, lethal: bool) {
        let other = 1 - self.active;
        let next = if self.seats & (1 << other) != 0 {
            other
        } else {
            self.active
        };
        // packs::order alternates H0 E0 H1 E1 for this hero-first patrol.
        // Skip a dead enemy. Both enemy slots pass a sole surviving seat.
        let responding = if next == self.active || self.seats.is_power_of_two() {
            self.enemies
        } else {
            self.enemies & (1 << self.active)
        };
        if lethal && responding != 0 {
            self.finish(Phase::Defeat);
            return;
        }
        self.active = next;
        self.ap = 6;
        self.mp = 3;
        self.casts = 0;
        self.lp[next] = (self.lp[next] + 1).min(6);
        self.cooldown[next] = self.cooldown[next].saturating_sub(1);
    }

    fn withdraw(&mut self, i: usize) {
        self.grace &= !(1 << i);
        if self.seats == 1 << i {
            self.finish(Phase::Retreat);
            return;
        }
        self.seats &= !(1 << i);
        self.leases &= !(1 << i);
        if self.phase == Phase::Placement {
            self.placement[i] = GONE;
            self.ready_mask = 0;
            self.revision += 1;
        } else if self.active == i {
            self.end(false);
        }
    }

    fn placement_timeout(&mut self) {
        // leases::timeout evicts an offline seat before forcing consent.
        if self.grace != 0 {
            self.withdraw(usize::from(self.grace & 1 == 0));
        } else {
            let first = usize::from((self.seats & !self.ready_mask) & 1 == 0);
            self.deploy(first, self.revision, Deploy::Ready);
        }
    }

    fn spend(&mut self, i: usize, cast: Option<(u8, bool)>) {
        if i != self.active {
            return;
        }
        let before = (self.ap, self.mp, self.lp[i]);
        let locked = self.cooldown[i] != 0;
        let payment = match cast {
            None if self.mp > 0 => (0, 1, 0),
            // Way 32, or Way 40 (cooldown one plus casting turn).
            Some((enemy, power)) if enemy == 0 || self.enemies & enemy != 0 => {
                if power {
                    if self.cooldown[i] != 0 || self.lp[i] < 2 || self.ap < 4 {
                        return;
                    }
                    self.cooldown[i] = 2;
                    (4, 0, 2)
                } else {
                    if self.casts >= 2 || self.ap < 2 {
                        return;
                    }
                    self.casts += 1;
                    (2, 0, 0)
                }
            }
            _ => return,
        };
        self.ap = self.ap.wrapping_sub(payment.0);
        self.mp = self.mp.wrapping_sub(payment.1);
        self.lp[i] = self.lp[i].wrapping_sub(payment.2);
        self.illegal_spend |= i != self.active
            || (locked && matches!(cast, Some((_, true))))
            || before.0.checked_sub(payment.0) != Some(self.ap)
            || before.1.checked_sub(payment.1) != Some(self.mp)
            || before.2.checked_sub(payment.2) != Some(self.lp[i]);
        if let Some((enemy, _)) = cast {
            self.enemies &= !enemy;
            if self.enemies == 0 {
                self.finish(Phase::Victory);
            }
        }
    }
}

impl Model for Lifecycle {
    type State = Battle;
    type Action = Action;

    fn init_states(&self) -> Vec<Battle> {
        vec![Battle::reserved(0)]
    }

    fn actions(&self, s: &Battle, out: &mut Vec<Action>) {
        if matches!(s.phase, Phase::Placement | Phase::Active) {
            out.push(Action::Recover);
            if s.online & s.seats == 0 {
                out.push(Action::ExpireAll);
            }
            if s.phase == Phase::Placement {
                out.push(Action::PlacementTimeout);
            }
        }
        if s.ended_event {
            out.push(Action::Release);
        }
        if s.phase == Phase::Victory {
            out.push(Action::RetryVictory);
        }
        // One rematch covers a changed reservation counter. The next fight
        // starts from a complete party, so only a released victory qualifies.
        if s.phase == Phase::Victory
            && !s.ended_event
            && s.modal == 0
            && s.online == 3
            && s.fight == 0
        {
            out.push(Action::Rematch);
        }
        for i in 0..2 {
            let bit = 1 << i;
            if s.seats & bit == 0 {
                continue;
            }
            if s.online & bit == 0 {
                out.push(Action::Reconnect(i));
                if s.grace & bit != 0 {
                    out.push(Action::Expire(i));
                }
                continue;
            }
            out.push(Action::Disconnect(i));
            match s.phase {
                Phase::Placement => {
                    out.push(Action::Retreat(i));
                    for r in 0..=s.revision {
                        for op in [
                            Deploy::Ready,
                            Deploy::Unready,
                            Deploy::Place(0),
                            Deploy::Place(1),
                            Deploy::Place(2),
                            Deploy::Place(3),
                        ] {
                            out.push(Action::Deploy(i, r, op));
                        }
                    }
                }
                Phase::Active => {
                    out.extend([Action::Retreat(i), Action::Move(i)]);
                    for f in 0..4 {
                        out.push(Action::Face(i, f));
                    }
                    // Zero means the targeted enemy survived.
                    for enemy in [0, 1, 2] {
                        out.extend([Action::Cast(i, enemy, false), Action::Cast(i, enemy, true)]);
                    }
                }
                _ if s.modal & bit != 0 => out.push(Action::Continue(i)),
                _ => {}
            }
        }
        if s.phase == Phase::Active {
            // Connected EndTurn, the offline 20 second deadline, or the 45 second
            // clock of a shared fight. All three end only the active seat.
            out.extend([Action::End(false), Action::End(true)]);
        }
    }

    fn next_state(&self, before: &Battle, action: Action) -> Option<Battle> {
        let mut next = *before;
        match action {
            Action::Deploy(i, revision, op) => {
                next.deploy(i, revision, op);
                next.stale_change |= revision != before.revision
                    && (before.placement, before.ready_mask) != (next.placement, next.ready_mask);
            }
            Action::Move(i) => next.spend(i, None),
            Action::Cast(i, enemy, power) => next.spend(i, Some((enemy, power))),
            Action::Face(i, f) if i == next.active => next.facing = f,
            Action::Face(..) => return None,
            Action::End(lethal) => next.end(lethal),
            Action::Expire(i) | Action::Retreat(i) => next.withdraw(i),
            Action::Disconnect(i) => {
                next.online &= !(1 << i);
                next.modal &= !(1 << i);
                next.leases &= !(1 << i);
                if matches!(next.phase, Phase::Placement | Phase::Active) {
                    next.grace |= 1 << i;
                }
            }
            Action::Reconnect(i) => {
                next.online |= 1 << i;
                if next.grace & (1 << i) != 0 {
                    next.grace &= !(1 << i);
                    next.leases |= 1 << i;
                }
            }
            Action::Recover => {
                // EncounterCheckpoint::restore keeps identity and clocks. Each
                // persisted seat awaits reconnect before it has an avatar.
                next.online = 0;
                next.leases = 0;
                next.grace = next.seats;
                // Recovery regenerates the board from the saved seed and
                // rejects a save whose masks differ.
                next.board = generated(next.fight);
            }
            Action::PlacementTimeout => next.placement_timeout(),
            Action::ExpireAll => {
                // EncounterBinding::advance retires a fully expired party
                // during Combat. BusFlush releases the leases in this tick.
                next.finish(Phase::Retreat);
                next.ended_event = false;
            }
            Action::RetryVictory => next.settle(),
            Action::Continue(i) => next.modal &= !(1 << i),
            Action::Release => {
                next.ended_event = false;
                next.leases = 0;
            }
            Action::Rematch => next = Battle::reserved(next.fight + 1),
        }
        (next != *before).then_some(next)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![
            Property::always("no_double_settlement", |_, s: &Battle| {
                let paid = if s.phase == Phase::Victory {
                    s.seats
                } else {
                    0
                };
                s.receipt == paid && s.credits == [paid & 1, paid >> 1]
            }),
            Property::always("no_stuck_battle_lease", |m, s: &Battle| {
                if matches!(s.phase, Phase::Placement | Phase::Active) {
                    s.leases == s.online & s.seats && s.grace == !s.online & s.seats
                } else {
                    let mut actions = vec![];
                    m.actions(s, &mut actions);
                    s.grace == 0
                        && (s.leases == 0
                            || (s.ended_event
                                && actions.contains(&Action::Release)
                                && m.next_state(s, Action::Release)
                                    .is_some_and(|t| t.leases == 0)))
                }
            }),
            Property::always("no_stale_deploy_race", |_, s: &Battle| !s.stale_change),
            Property::always("no_out_of_turn_or_underflow", |_, s: &Battle| {
                !s.illegal_spend
                    && s.ap <= 6
                    && s.mp <= 3
                    && s.lp.iter().all(|&p| p <= 6)
                    && s.casts <= 2
                    && s.cooldown.iter().all(|&n| n <= 2)
            }),
            Property::always("modal_always_dismissible", |m, s: &Battle| {
                let mut actions = vec![];
                m.actions(s, &mut actions);
                s.modal & !s.online == 0
                    && (0..2).all(|i| {
                        s.modal & (1 << i) == 0
                            || [Action::Continue(i), Action::Disconnect(i)]
                                .into_iter()
                                .all(|a| {
                                    actions.contains(&a)
                                        && m.next_state(s, a)
                                            .is_some_and(|t| t.modal & (1 << i) == 0)
                                })
                    })
            }),
            Property::always("board_frozen_until_release", |_, s: &Battle| {
                s.board == generated(s.fight)
            }),
            Property::always("public_board_excludes_private_spines", |_, s: &Battle| {
                (8..=13).contains(&s.board)
            }),
            Property::always("placements_distinct", |_, s: &Battle| {
                s.phase != Phase::Placement
                    || (s.placement[0] != s.placement[1] || s.placement[0] == GONE)
                        && !s.placement.contains(&s.companion)
            }),
            Property::sometimes("companion_swapped", |_, s: &Battle| {
                s.phase == Phase::Placement && s.companion < 2
            }),
            Property::sometimes("rematch_changes_board", |_, s: &Battle| {
                s.fight == 1 && s.board != generated(0)
            }),
            Property::sometimes("retry_at_cast_limit", |_, s: &Battle| {
                s.phase == Phase::Active && s.casts == 2 && s.ap == 2 && s.enemies == 3
            }),
            Property::sometimes("cooldown_on_refill", |_, s: &Battle| {
                s.phase == Phase::Active && s.cooldown[s.active] == 1 && s.ap == 6
            }),
            Property::sometimes("party_paid", |_, s: &Battle| {
                s.credits == [1, 1] && s.modal == 3
            }),
            Property::sometimes("defeat_released", |_, s: &Battle| {
                s.phase == Phase::Defeat && !s.ended_event
            }),
            Property::sometimes("retreat_released", |_, s: &Battle| {
                s.phase == Phase::Retreat && !s.ended_event
            }),
        ]
    }
}
