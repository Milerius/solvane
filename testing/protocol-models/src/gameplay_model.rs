//! Exhaustive checks against the production ledgers. Simulation dependencies
//! are dev-only. Every request is atomic and rejected retries may repeat freely.
//!
//! ```yaml
//! sync_commit: null # New files in the uncommitted fleet workspace.
//! tool: stateright 0.31.0
//! command: CARGO_TARGET_DIR=/tmp/gaming-w3-gameplay cargo test -p protocol-models gameplay_model -- --nocapture
//! bounds: One character, one site for 0..=600 ticks, all phrases for 0..=40 ticks,
//!   and every u16 count independently for one node of each resource kind.
//! covered_files:
//!   - crates/sim-core/src/world/gameplay.rs::HarvestLedger::try_harvest
//!   - crates/sim-core/src/world/gameplay.rs::EmoteLedger::trigger_emote
//! exclusions: Movement, network delivery, persistence, interactions between different keys.
//! ```

#[cfg(test)]
mod tests {
    use kernel::{CharId, SpaceId};
    use sim_core::{EmoteKind, EmoteLedger, HARVEST_NODES, HarvestLedger};
    use stateright::{Checker, Model, Property};

    const PLAYER: CharId = CharId(1);

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum Scenario {
        Harvest,
        Capacity,
        Emote,
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum Action {
        Advance,
        Gather,
        Say(EmoteKind),
    }

    #[derive(Clone, Debug, Default, Hash, Eq, PartialEq)]
    struct State {
        now: u64,
        last_success: Option<u64>,
        site: usize,
        harvests: HarvestLedger,
        emotes: EmoteLedger,
        wrong_time: bool,
        wrong_count: bool,
    }

    struct Gameplay {
        scenario: Scenario,
        bypass_cooldown: bool,
    }

    impl Gameplay {
        fn guarded(scenario: Scenario) -> Self {
            Self {
                scenario,
                bypass_cooldown: false,
            }
        }

        // Use the specified limits independently of the implementation constants.
        fn request(&self, before: &State, action: Action) -> State {
            let mut next = before.clone();
            let limit = if self.scenario == Scenario::Emote {
                20
            } else {
                300
            };
            let ready = before
                .last_success
                .is_none_or(|last| before.now - last >= limit);
            // Negative control: make a premature request see an expired cooldown.
            let tick = if self.bypass_cooldown && !ready {
                before.now + limit
            } else {
                before.now
            };
            let mut should_accept = ready;
            let accepted = match action {
                Action::Gather => {
                    let site = HARVEST_NODES[before.site];
                    let index = site.kind as usize;
                    let mut expected = before.harvests.satchel(PLAYER);
                    should_accept &= expected[index] < u16::MAX;
                    if should_accept {
                        expected[index] += 1;
                    }
                    let result = next.harvests.try_harvest(
                        PLAYER,
                        site.pos,
                        SpaceId::Exterior,
                        site.id,
                        tick,
                    );
                    next.wrong_count = next.harvests.satchel(PLAYER) != expected;
                    result.is_ok()
                }
                Action::Say(kind) => next.emotes.trigger_emote(PLAYER, kind, tick).is_ok(),
                Action::Advance => unreachable!("clock advances are not requests"),
            };
            next.wrong_time = accepted != should_accept;
            if accepted {
                next.last_success = Some(before.now);
                if self.scenario == Scenario::Capacity {
                    next.now += 300;
                }
            }
            next
        }
    }

    // Seed every 256th reachable count to keep BFS witness paths short. BFS
    // still visits each intervening count and attempts one more award at MAX.
    fn capacity_seeds() -> Vec<State> {
        let mut seeds = Vec::new();
        for site in [0, 4, 8] {
            let mut state = State {
                site,
                ..State::default()
            };
            let node = HARVEST_NODES[site];
            for count in 0..=u16::MAX {
                if count.is_multiple_of(256) {
                    seeds.push(state.clone());
                }
                if count == u16::MAX {
                    break;
                }
                assert!(
                    state
                        .harvests
                        .try_harvest(PLAYER, node.pos, SpaceId::Exterior, node.id, state.now)
                        .is_ok()
                );
                state.last_success = Some(state.now);
                state.now += 300;
            }
        }
        seeds
    }

    impl Model for Gameplay {
        type State = State;
        type Action = Action;

        fn init_states(&self) -> Vec<State> {
            match self.scenario {
                Scenario::Capacity => capacity_seeds(),
                _ => vec![State::default()],
            }
        }

        fn actions(&self, state: &State, actions: &mut Vec<Action>) {
            if state.wrong_time || state.wrong_count {
                return;
            }
            match self.scenario {
                Scenario::Harvest | Scenario::Capacity => actions.push(Action::Gather),
                Scenario::Emote => actions.extend([
                    Action::Say(EmoteKind::Wave),
                    Action::Say(EmoteKind::Bow),
                    Action::Say(EmoteKind::OverHere),
                    Action::Say(EmoteKind::ClassGreeting),
                ]),
            }
            if (self.scenario == Scenario::Harvest && state.now < 600)
                || (self.scenario == Scenario::Emote && state.now < 40)
            {
                actions.push(Action::Advance);
            }
        }

        fn next_state(&self, state: &State, action: Action) -> Option<State> {
            if action == Action::Advance {
                return Some(State {
                    now: state.now + 1,
                    ..state.clone()
                });
            }
            let next = self.request(state, action);
            (next != *state).then_some(next)
        }

        fn properties(&self) -> Vec<Property<Self>> {
            let mut properties = vec![Property::always("cooldown", |_, s: &State| !s.wrong_time)];
            if self.scenario != Scenario::Emote {
                properties.push(Property::always("exact_satchel", |_, s: &State| {
                    !s.wrong_count
                }));
            }
            properties
        }
    }

    fn verify(scenario: Scenario) {
        let checker = Gameplay::guarded(scenario).checker().spawn_bfs().join();
        checker.assert_properties();
        println!(
            "{scenario:?} BFS explored {} unique states ({} including repeats), {} invariants, {} counterexamples",
            checker.unique_state_count(),
            checker.state_count(),
            checker.model().properties().len(),
            checker.discoveries().len()
        );
        if scenario == Scenario::Capacity {
            assert_eq!(checker.unique_state_count(), 3 * 65_536);
        }
    }

    #[test]
    fn harvest_cooldown_exhaustive() {
        verify(Scenario::Harvest);
    }

    #[test]
    fn satchel_all_counts_exhaustive() {
        verify(Scenario::Capacity);
    }

    #[test]
    fn emote_cooldown_exhaustive() {
        verify(Scenario::Emote);
    }

    fn check_bypass(scenario: Scenario, first: Action, retry: Action) {
        let broken = Gameplay {
            scenario,
            bypass_cooldown: true,
        };
        let checker = broken.checker().spawn_bfs().join();
        checker.assert_discovery("cooldown", vec![first, retry]);

        // Replay the witness on unmodified production ledgers.
        let guarded = Gameplay::guarded(scenario);
        let once = guarded.request(&State::default(), first);
        assert_eq!(once.last_success, Some(0));
        assert_eq!(guarded.request(&once, retry), once);
    }

    #[test]
    fn break_the_fix_double_harvest() {
        check_bypass(Scenario::Harvest, Action::Gather, Action::Gather);
    }

    #[test]
    fn break_the_fix_phrase_spam() {
        check_bypass(
            Scenario::Emote,
            Action::Say(EmoteKind::Wave),
            Action::Say(EmoteKind::Bow),
        );
    }
}
