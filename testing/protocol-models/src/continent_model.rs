//! ADR-0004 safety model for one player and one independently advancing skiff.
//! A walk abstracts a route between exterior landmarks. A phase step abstracts
//! all ticks until the next transport boundary. No bound is placed on trips.

use stateright::{Model, Property};

/// Region indices in the player's attunement mask.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Region {
    /// Initially attuned.
    Valdoria,
    /// Southern quay.
    Solmere,
    /// Northern cove.
    Aethelwood,
}

impl Region {
    fn bit(self) -> u8 {
        1 << (self as u8)
    }
}

/// Exterior destinations. The skiff deck moves with the current phase.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Site {
    /// Exact position at the shrine threshold in millimeters, including height.
    Door([i32; 3]),
    /// Solmere quay.
    SolmerePier,
    /// Aethelwood cove.
    AethelwoodPier,
    /// A waystone's attunement zone.
    Waystone(Region),
    /// Accessible only by boarding.
    Deck,
}

use Region::{Aethelwood, Solmere, Valdoria};
use Site::{AethelwoodPier, Deck, Door, SolmerePier, Waystone};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Space {
    Exterior(Site),
    ShrineInterior([i32; 3]),
}

use Space::{Exterior, ShrineInterior};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum SkiffPhase {
    DockedSolmere,
    SailingToAethelwood,
    DockedAethelwood,
    SailingToSolmere,
}

use SkiffPhase::{DockedAethelwood, DockedSolmere, SailingToAethelwood, SailingToSolmere};

impl SkiffPhase {
    fn advance(self) -> Self {
        match self {
            DockedSolmere => SailingToAethelwood,
            SailingToAethelwood => DockedAethelwood,
            DockedAethelwood => SailingToSolmere,
            SailingToSolmere => DockedSolmere,
        }
    }

    fn dock(self) -> Option<Site> {
        match self {
            DockedSolmere => Some(SolmerePier),
            DockedAethelwood => Some(AethelwoodPier),
            SailingToSolmere | SailingToAethelwood => None,
        }
    }
}

/// Inputs include out-of-context requests, even while inside or at sea.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Action {
    /// Reach an exterior landmark on foot.
    WalkTo(Site),
    /// Cross the shrine threshold.
    EnterShrine,
    /// Return through the shrine doorway.
    ExitShrine,
    /// Request a place on the skiff.
    Board,
    /// Step off onto the current pier.
    Disembark,
    /// Request fast travel to a destination arch.
    WarpWaystone(Region),
    /// The server reaches the next arrival or departure.
    AdvancePhase,
}

use Action::{AdvancePhase, Board, Disembark, EnterShrine, ExitShrine, WalkTo, WarpWaystone};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct World {
    space: Space,
    phase: SkiffPhase,
    attuned: u8,
}

/// Retain the last accepted edge so a later valid state cannot hide a bad transfer.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct ContinentState {
    now: World,
    previous: Option<(World, Action)>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Fault {
    IgnoreInterior,
    BoardWhileSailing,
    IgnoreAttunement,
}

/// Exhaustive navigation model with all authority checks enabled by default.
#[derive(Default)]
pub struct ContinentModel {
    fault: Option<Fault>,
}

impl Model for ContinentModel {
    type State = ContinentState;
    type Action = Action;

    fn init_states(&self) -> Vec<Self::State> {
        vec![ContinentState {
            now: World {
                space: Exterior(Waystone(Valdoria)),
                phase: DockedSolmere,
                attuned: Valdoria.bit(),
            },
            previous: None,
        }]
    }

    fn actions(&self, _: &Self::State, actions: &mut Vec<Action>) {
        // Two approaches distinguish restoring a saved anchor from a fixed spawn.
        actions.extend([
            WalkTo(Door([5250, 88, -250])),
            WalkTo(Door([5100, 90, -325])),
            WalkTo(SolmerePier),
            WalkTo(AethelwoodPier),
            EnterShrine,
            ExitShrine,
            Board,
            Disembark,
            AdvancePhase,
        ]);
        for region in [Valdoria, Solmere, Aethelwood] {
            actions.extend([WalkTo(Waystone(region)), WarpWaystone(region)]);
        }
    }

    fn next_state(&self, state: &Self::State, action: Action) -> Option<Self::State> {
        let mut next = state.now;
        if matches!(next.space, ShrineInterior(_))
            && !matches!(action, AdvancePhase | ExitShrine)
            && self.fault != Some(Fault::IgnoreInterior)
        {
            return None;
        }
        match action {
            AdvancePhase => next.phase = next.phase.advance(),
            EnterShrine => {
                let Exterior(Door(anchor)) = next.space else {
                    return None;
                };
                next.space = ShrineInterior(anchor);
            }
            ExitShrine => {
                let ShrineInterior(anchor) = next.space else {
                    return None;
                };
                next.space = Exterior(Door(anchor));
            }
            WalkTo(site) => {
                if next.space == Exterior(Deck) || site == Deck {
                    return None;
                }
                next.space = Exterior(site);
                if let Waystone(region) = site {
                    next.attuned |= region.bit();
                }
            }
            Board => {
                let Exterior(pier @ (SolmerePier | AethelwoodPier)) = next.space else {
                    return None;
                };
                match next.phase.dock() {
                    Some(dock) if pier != dock => return None,
                    None if self.fault != Some(Fault::BoardWhileSailing) => return None,
                    _ => next.space = Exterior(Deck),
                }
            }
            Disembark => {
                if next.space != Exterior(Deck) {
                    return None;
                }
                next.space = Exterior(next.phase.dock()?);
            }
            WarpWaystone(region) => {
                // A passenger must step onto the matching pier before fast travel.
                if next.space == Exterior(Deck)
                    || (next.attuned & region.bit() == 0
                        && self.fault != Some(Fault::IgnoreAttunement))
                {
                    return None;
                }
                next.space = Exterior(Waystone(region));
            }
        }
        Some(ContinentState {
            now: next,
            previous: Some((state.now, action)),
        })
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![
            Property::always("interior_isolation", |_, s: &ContinentState| {
                s.previous.is_none_or(|(before, action)| {
                    !matches!(before.space, ShrineInterior(_))
                        || action == ExitShrine
                        || (action == AdvancePhase && before.space == s.now.space)
                })
            }),
            Property::always("exact_return_anchor", |_, s: &ContinentState| {
                s.previous.is_none_or(|(before, action)| {
                    match (before.space, action, s.now.space) {
                        (Exterior(Door(a)), EnterShrine, ShrineInterior(b))
                        | (ShrineInterior(a), ExitShrine, Exterior(Door(b))) => a == b,
                        (_, EnterShrine | ExitShrine, _) => false,
                        _ => true,
                    }
                })
            }),
            Property::always("skiff_cycle", |_, s: &ContinentState| {
                s.previous.is_none_or(|(before, action)| {
                    if action != AdvancePhase {
                        return before.phase == s.now.phase;
                    }
                    before.space == s.now.space
                        && matches!(
                            (before.phase, s.now.phase),
                            (DockedSolmere, SailingToAethelwood)
                                | (SailingToAethelwood, DockedAethelwood)
                                | (DockedAethelwood, SailingToSolmere)
                                | (SailingToSolmere, DockedSolmere)
                        )
                })
            }),
            Property::always("matching_docked_pier", |_, s: &ContinentState| {
                s.previous.is_none_or(|(before, action)| {
                    let deck = Exterior(Deck);
                    let pier = match action {
                        Board if s.now.space == deck => before.space,
                        Disembark if before.space == deck => s.now.space,
                        Board | Disembark => return false,
                        _ => return (before.space == deck) == (s.now.space == deck),
                    };
                    matches!(
                        (before.phase, pier),
                        (DockedSolmere, Exterior(SolmerePier))
                            | (DockedAethelwood, Exterior(AethelwoodPier))
                    )
                })
            }),
            Property::always("no_warp_at_sea", |_, s: &ContinentState| {
                s.previous.is_none_or(|(before, action)| {
                    !matches!(action, WarpWaystone(_))
                        || before.space != Exterior(Deck)
                        || matches!(before.phase, DockedSolmere | DockedAethelwood)
                })
            }),
            Property::always("waystone_attunement", |_, s: &ContinentState| {
                s.previous.is_none_or(|(before, action)| match action {
                    WarpWaystone(region) => {
                        before.attuned & region.bit() != 0
                            && s.now.space == Exterior(Waystone(region))
                    }
                    _ => true,
                })
            }),
            Property::always("only_approach_adds_bits", |_, s: &ContinentState| {
                let Some((before, action)) = s.previous else {
                    return s.now.attuned == 1;
                };
                let gained = match action {
                    WalkTo(Waystone(region)) => region.bit(),
                    _ => 0,
                };
                s.now.attuned == before.attuned | gained
            }),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use stateright::Checker;

    #[test]
    fn continent_safety_exhaustive() {
        let checker = ContinentModel::default().checker().spawn_bfs().join();
        checker.assert_properties();
        println!(
            "Continent BFS explored {} unique states ({} including repeats), {} invariants, {} counterexamples",
            checker.unique_state_count(),
            checker.state_count(),
            checker.model().properties().len(),
            checker.discoveries().len()
        );
    }

    #[test]
    fn round_trip_reaches_both_piers_and_attunes_all_three_regions() {
        let model = ContinentModel::default();
        let mut state = model.init_states()[0];
        let door = Door([5100, 90, -325]);
        for (action, expected) in [
            (WalkTo(door), Exterior(door)),
            (EnterShrine, ShrineInterior([5100, 90, -325])),
            (ExitShrine, Exterior(door)),
            (WalkTo(Waystone(Solmere)), Exterior(Waystone(Solmere))),
            (WalkTo(SolmerePier), Exterior(SolmerePier)),
            (Board, Exterior(Deck)),
            (AdvancePhase, Exterior(Deck)),
            (AdvancePhase, Exterior(Deck)),
            (Disembark, Exterior(AethelwoodPier)),
            (WalkTo(Waystone(Aethelwood)), Exterior(Waystone(Aethelwood))),
            (WalkTo(AethelwoodPier), Exterior(AethelwoodPier)),
            (Board, Exterior(Deck)),
            (AdvancePhase, Exterior(Deck)),
            (AdvancePhase, Exterior(Deck)),
            (Disembark, Exterior(SolmerePier)),
            (WarpWaystone(Valdoria), Exterior(Waystone(Valdoria))),
            (WarpWaystone(Solmere), Exterior(Waystone(Solmere))),
            (WarpWaystone(Aethelwood), Exterior(Waystone(Aethelwood))),
        ] {
            let Some(next) = model.next_state(&state, action) else {
                panic!("rejected legal action {action:?} in {state:?}");
            };
            assert_eq!(next.now.space, expected);
            state = next;
        }
        assert_eq!(state.now.attuned, 0b111);
        assert_eq!(state.now.phase, DockedSolmere);
    }

    fn check_counterexample(fault: Fault, property: &'static str, trace: &[Action]) {
        let broken = ContinentModel { fault: Some(fault) };
        let checker = broken.checker().spawn_bfs().join();
        // Require both an independently discovered failure and this minimal witness.
        checker.assert_discovery(property, trace.to_vec());

        // The unmodified model must admit the same prefix and reject the offending request.
        let guarded = ContinentModel::default();
        let mut state = guarded.init_states()[0];
        let Some((&request, prefix)) = trace.split_last() else {
            panic!("empty counterexample");
        };
        for &action in prefix {
            let Some(after) = guarded.next_state(&state, action) else {
                panic!("guarded model rejected prefix at {action:?}");
            };
            state = after;
        }
        assert!(guarded.next_state(&state, request).is_none());
        println!("{property} counterexample {trace:?} rejected with guard enabled");
    }

    #[test]
    fn break_the_fix_interior_isolation() {
        check_counterexample(
            Fault::IgnoreInterior,
            "interior_isolation",
            &[
                WalkTo(Door([5250, 88, -250])),
                EnterShrine,
                WarpWaystone(Valdoria),
            ],
        );
    }

    #[test]
    fn break_the_fix_skiff_docked_boarding() {
        check_counterexample(
            Fault::BoardWhileSailing,
            "matching_docked_pier",
            &[WalkTo(SolmerePier), AdvancePhase, Board],
        );
    }

    #[test]
    fn break_the_fix_waystone_attunement() {
        check_counterexample(
            Fault::IgnoreAttunement,
            "waystone_attunement",
            &[WarpWaystone(Solmere)],
        );
    }
}
