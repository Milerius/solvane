//! Two paid Successes open one rung. Every order of claims, Claim All, retries
//! and title choices is replayed through the SQLite writer.
use auth::StoreError;
use server_db::{ClaimOrder, DbReactor, PrestigeSlot};
use stateright::{Checker, Model, Property};
use std::collections::HashSet;

/// Crypt pays 20 points, the Belfry 35. Their sum opens the 50 rung.
const KEYS: [&str; 3] = ["crypt", "belfry", "ladder_50"];
const POINTS: [u32; 3] = [20, 35, 0];
const MARKS: [u64; 3] = [20, 35, 150];
/// Titles come from the Belfry and from the rung.
const TITLES: [(&str, usize); 2] = [("chimebreaker", 1), ("road_sleeper", 2)];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
struct Chest {
    paid: [u8; 3],
    worn: Option<usize>,
}

impl Chest {
    fn points(&self) -> u32 {
        (0..3)
            .filter(|i| self.paid[*i] > 0)
            .map(|i| POINTS[i])
            .sum()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Claim(usize),
    ClaimAll,
    Wear(Option<usize>),
}

#[derive(PartialEq, Eq)]
enum Policy {
    Live,
    Repay,
    EarlyRung,
    WearUnpaid,
}

impl Policy {
    fn pay(&self, s: &mut Chest, i: usize) {
        let open = i < 2 || s.points() >= 50 || *self == Self::EarlyRung;
        if open && (s.paid[i] == 0 || *self == Self::Repay) {
            s.paid[i] = (s.paid[i] + 1).min(2);
        }
    }
}

impl Model for Policy {
    type State = Chest;
    type Action = Action;

    fn init_states(&self) -> Vec<Chest> {
        vec![Chest::default()]
    }

    fn actions(&self, _: &Chest, out: &mut Vec<Action>) {
        out.extend((0..3).map(Action::Claim));
        out.extend([Action::ClaimAll, Action::Wear(None)]);
        out.extend((0..2).map(|i| Action::Wear(Some(i))));
    }

    fn next_state(&self, s: &Chest, action: Action) -> Option<Chest> {
        let mut next = *s;
        match action {
            Action::Claim(i) => self.pay(&mut next, i),
            Action::ClaimAll => (0..3).for_each(|i| self.pay(&mut next, i)),
            Action::Wear(choice) => {
                if choice.is_none_or(|t| s.paid[TITLES[t].1] > 0) || *self == Self::WearUnpaid {
                    next.worn = choice;
                }
            }
        }
        Some(next)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![
            Property::always("single payout", |_, s: &Chest| {
                s.paid.iter().all(|n| *n <= 1)
            }),
            Property::always("rung needs its points", |_, s: &Chest| {
                s.paid[2] == 0 || s.points() >= 50
            }),
            Property::always("paid before wear", |_, s: &Chest| {
                s.worn.is_none_or(|t| s.paid[TITLES[t].1] > 0)
            }),
        ]
    }
}

#[test]
fn every_chest_guard_has_a_counterexample_when_removed() {
    let checked = Policy::Live.checker().spawn_bfs().join();
    checked.assert_properties();
    assert_eq!(checked.unique_state_count(), 9);
    for (fault, invariant) in [
        (Policy::Repay, "single payout"),
        (Policy::EarlyRung, "rung needs its points"),
        (Policy::WearUnpaid, "paid before wear"),
    ] {
        let run = fault.checker().spawn_bfs().join();
        assert!(run.discovery(invariant).is_some(), "{invariant}");
    }
}

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

async fn replay(trace: &[Action]) -> Result<Chest> {
    let db = DbReactor::in_memory()?;
    let (a, c) = db.create_guest(1, "Mira".into(), [0; 12], None).await?;
    for key in ["dawnbreak_crypt_clear", "belfry_cleared"] {
        db.record_milestone(a, c, key.into(), 1).await?;
    }
    let mut s = Chest::default();
    for &action in trace {
        let next = Policy::Live
            .next_state(&s, action)
            .ok_or("missing transition")?;
        let fresh = |i: &usize| next.paid[*i] > s.paid[*i];
        match action {
            Action::Claim(_) | Action::ClaimAll => {
                let order = match action {
                    Action::Claim(i) => ClaimOrder::One(KEYS[i].into()),
                    _ => ClaimOrder::All,
                };
                let result = db.claim_successes(a, c, order).await;
                if action == Action::Claim(2) && s.points() < 50 {
                    assert_eq!(result.err(), Some(StoreError::InvalidTransaction));
                } else {
                    let r = result?;
                    let marks: u64 = (0..3).filter(fresh).map(|i| MARKS[i]).sum();
                    assert_eq!(r.newly_claimed.len(), (0..3).filter(fresh).count());
                    assert_eq!(r.granted.sunmarks, marks);
                    assert_eq!(r.granted.xp, r.granted.points * 2);
                }
            }
            Action::Wear(choice) => {
                let id = choice.map(|t| TITLES[t].0);
                let result = db
                    .equip_prestige(a, c, PrestigeSlot::Title, id.map(Into::into))
                    .await;
                if next.worn == choice {
                    assert_eq!(result?.active_title_id, id);
                } else {
                    assert_eq!(result.err(), Some(StoreError::InvalidTransaction));
                }
            }
        }
        s = next;
    }
    let state = db.prestige(a, c).await?;
    assert_eq!(state.points, s.points());
    assert_eq!(state.active_title_id, s.worn.map(|t| TITLES[t].0));
    let sheet = db.character_sheet(a, c).await?;
    let marks: u64 = (0..3).filter(|i| s.paid[*i] > 0).map(|i| MARKS[i]).sum();
    // XP past a level threshold moves into the level, so count both.
    let xp = (1..sheet.level).map(|l| u32::from(l) * 100).sum::<u32>() + sheet.xp;
    assert_eq!((sheet.kamas, xp), (marks, s.points() * 2));
    db.close().await?;
    Ok(s)
}

#[tokio::test]
async fn every_chest_transition_matches_sqlite() -> Result {
    let mut seen = HashSet::from([Chest::default()]);
    let mut pending = vec![(Chest::default(), Vec::new())];
    let mut edges = 0;
    while let Some((state, trace)) = pending.pop() {
        let mut actions = vec![];
        Policy::Live.actions(&state, &mut actions);
        for action in actions {
            let mut path = trace.clone();
            path.push(action);
            let next = Policy::Live
                .next_state(&state, action)
                .ok_or("missing transition")?;
            assert_eq!(replay(&path).await?, next);
            edges += 1;
            if seen.insert(next) {
                pending.push((next, path));
            }
        }
    }
    assert_eq!((seen.len(), edges), (9, 63));
    Ok(())
}
