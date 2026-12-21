//! Two unlocked titles, arbitrary ordering of claims, retries, equips and
//! clears. Replay each reachable state/action pair through the SQLite writer.
use auth::StoreError;
use server_db::DbReactor;
use stateright::{Checker, Model, Property};
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
struct Ledger {
    payments: [u8; 2],
    active: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Claim(usize),
    Select(Option<usize>),
}

#[derive(PartialEq, Eq)]
enum Policy {
    Live,
    SkipClaimCheck,
    Repay,
}

impl Model for Policy {
    type State = Ledger;
    type Action = Action;

    fn init_states(&self) -> Vec<Ledger> {
        vec![Ledger::default()]
    }

    fn actions(&self, _: &Ledger, out: &mut Vec<Action>) {
        for i in 0..2 {
            out.extend([Action::Claim(i), Action::Select(Some(i))]);
        }
        out.push(Action::Select(None));
    }

    fn next_state(&self, s: &Ledger, action: Action) -> Option<Ledger> {
        let mut next = *s;
        match action {
            Action::Claim(i) => {
                if s.payments[i] == 0 || *self == Self::Repay {
                    next.payments[i] = (s.payments[i] + 1).min(2);
                }
            }
            Action::Select(choice) => {
                if choice.is_none_or(|i| s.payments[i] > 0) || *self == Self::SkipClaimCheck {
                    next.active = choice;
                }
            }
        }
        Some(next)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![
            Property::always("paid before equip", |_, s: &Ledger| {
                s.active.is_none_or(|i| s.payments[i] > 0)
            }),
            Property::always("single payout", |_, s: &Ledger| {
                s.payments.iter().all(|n| *n <= 1)
            }),
        ]
    }
}

#[test]
fn title_and_payment_guards_have_counterexamples_when_removed() {
    let checked = Policy::Live.checker().spawn_bfs().join();
    checked.assert_properties();
    assert_eq!(checked.unique_state_count(), 8);
    for (fault, invariant) in [
        (Policy::SkipClaimCheck, "paid before equip"),
        (Policy::Repay, "single payout"),
    ] {
        assert!(
            fault
                .checker()
                .spawn_bfs()
                .join()
                .discovery(invariant)
                .is_some()
        );
    }
}

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

async fn replay(trace: &[Action]) -> Result<Ledger> {
    let db = DbReactor::in_memory()?;
    let (a, c) = db.create_guest(1, "Mira".into(), [0; 12], None).await?;
    for key in ["dawnbreak_board_skiff", "_success:backstab"] {
        db.record_milestone(a, c, key.into(), 1).await?;
    }
    let names = ["Skyfarer", "Shadowstep"];
    let mut s = Ledger::default();
    for &action in trace {
        match action {
            Action::Claim(i) => {
                let key = ["skiff", "backstab"][i];
                let (_, first) = db.claim_achievement(a, c, key.into()).await?;
                assert_eq!(first, s.payments[i] == 0);
            }
            Action::Select(choice) => {
                let title = choice.map(|i| names[i].to_owned());
                let result = db.set_active_title(a, c, title.clone()).await;
                if choice.is_some_and(|i| s.payments[i] == 0) {
                    assert_eq!(result, Err(StoreError::InvalidTransaction));
                } else {
                    assert_eq!(result?, title);
                }
            }
        }
        s = Policy::Live
            .next_state(&s, action)
            .ok_or("missing transition")?;
    }
    let build = db.build(a, c).await?;
    let points = 10 * u32::from(s.payments[0]) + 15 * u32::from(s.payments[1]);
    assert_eq!(build.sheet.kamas, u64::from(points));
    assert_eq!(build.sheet.xp, points * 2);
    assert_eq!(build.active_title.as_deref(), s.active.map(|i| names[i]));
    db.close().await?;
    Ok(s)
}

#[tokio::test]
async fn every_claim_and_equip_transition_matches_sqlite() -> Result {
    let mut seen = HashSet::from([Ledger::default()]);
    let mut pending = vec![(Ledger::default(), Vec::new())];
    let mut edges = 0;
    while let Some((state, trace)) = pending.pop() {
        let mut actions = vec![];
        Policy::Live.actions(&state, &mut actions);
        for action in actions {
            let mut path = trace.clone();
            path.push(action);
            let next = replay(&path).await?;
            if seen.insert(next) {
                pending.push((next, path));
            }
            edges += 1;
        }
    }
    assert_eq!((seen.len(), edges), (8, 40));
    Ok(())
}
