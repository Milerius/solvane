//! The writer CAS (server-db/travel.rs) precedes publication under the
//! directory lock (`world_room/cluster/handoff/reservation.rs`).
use super::*;
use kernel::WorldPos;
use server_db::{DbReactor, TravelOrder};
use stateright::{Checker, Model, Property};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "Independent model flags must represent invalid two-owner and zero-owner states to detect broken fences"
)]
struct State {
    revoked: bool,
    pending: bool,
    committed: bool,
    source: bool,
    target: bool,
    attempts: u8,
    receipts: u8,
    stale_wrote: bool,
    command: bool,
    terminated: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Reserve,
    Abort,
    Accept,
    Publish,
    Replay,
    Queue,
    Write,
    Fence,
    Restart,
    Drain,
}
use Step::{Abort, Accept, Drain, Fence, Publish, Queue, Replay, Reserve, Restart, Write};

#[derive(PartialEq, Eq)]
enum Guard {
    Live,
    Duplicate,
    Unfenced,
    ReplayDebit,
    OldSocket,
}

impl Model for Guard {
    type State = State;
    type Action = Step;
    fn init_states(&self) -> Vec<State> {
        vec![State {
            source: true,
            ..State::default()
        }]
    }
    fn actions(&self, _: &State, out: &mut Vec<Step>) {
        out.extend([
            Reserve, Abort, Accept, Publish, Replay, Queue, Write, Fence, Restart, Drain,
        ]);
    }
    fn next_state(&self, s: &State, action: Step) -> Option<State> {
        if s.terminated {
            return None;
        }
        let mut next = *s;
        match action {
            Reserve if s.source && !s.pending && !s.revoked && s.attempts < 2 => {
                next.attempts += 1;
                next.pending = true;
            }
            Abort if s.pending && !s.committed => next.pending = false,
            Accept if s.pending && !s.committed && (!s.revoked || *self == Self::Unfenced) => {
                next.stale_wrote |= s.revoked;
                next.receipts += 1;
                next.committed = true;
                next.source = *self == Self::Duplicate;
            }
            Publish if s.pending && s.committed => {
                next.target = true;
                next.pending = false;
            }
            Replay if s.committed && s.receipts < 2 && *self == Self::ReplayDebit => {
                next.receipts += 1;
            }
            Replay if s.committed => {}
            Queue if s.source && !s.revoked && !s.command => next.command = true,
            Write if s.command => {
                next.command = false;
                if *self == Self::OldSocket && s.committed && !s.revoked {
                    next.stale_wrote = true;
                }
            }
            Fence if !s.revoked => next.revoked = true,
            Restart => {
                next.source = !s.committed;
                next.target = s.committed;
                next.pending = false;
                next.command = false;
            }
            Drain if !s.pending => next.terminated = true,
            _ => return None,
        }
        Some(next)
    }
    fn properties(&self) -> Vec<Property<Self>> {
        vec![
            Property::always("one owner", |_, s: &State| {
                s.source != s.committed && s.target == (s.committed && !s.pending)
            }),
            Property::always("no stale write", |_, s: &State| !s.stale_wrote),
            Property::always("one receipt", |_, s: &State| {
                s.receipts == u8::from(s.committed)
            }),
            Property::sometimes("retry and drain", |_, s: &State| {
                s.attempts == 2 && s.target && s.terminated
            }),
        ]
    }
}

#[test]
fn shard_handoff_model_checks_crash_retry_drain_and_broken_fences() {
    let checker = Guard::Live.checker().spawn_bfs().join();
    checker.assert_properties();
    println!(
        "Shard CAS and publication model exhausted {} states",
        checker.unique_state_count()
    );
    assert!(checker.unique_state_count() >= 32);
    for (guard, name) in [
        (Guard::Duplicate, "one owner"),
        (Guard::Unfenced, "no stale write"),
        (Guard::ReplayDebit, "one receipt"),
        (Guard::OldSocket, "no stale write"),
    ] {
        assert!(guard.checker().spawn_bfs().join().discovery(name).is_some());
    }
}

type Test = Result<(), Box<dyn std::error::Error>>;

async fn replay(steps: &[Step]) -> Test {
    let db = DbReactor::in_memory()?;
    let (a, c) = db.create_guest(5, "Cora".into(), [0; 12], None).await?;
    let initial = db.claim_shard(a, c, 0, 1, 1).await?;
    let mut routes = ZoneShardRouter::default();
    let source = ShardKey::field("orelia", Zone::Valdoria, 0);
    let target = ShardKey::field("orelia", Zone::Solmere, 0);
    let req = TravelOrder {
        source: initial,
        combat: None,
        position: SavedPosition {
            space: SpaceId::Exterior,
            pos: WorldPos {
                x_mm: 1000,
                y_mm: 30,
                z_mm: 7000,
            },
            yaw_mrad: -12,
            attuned: 3,
            mounted: false,
        },
        visits: 2,
    };
    routes.bind(c, source, 11);
    let mut state = Guard::Live.init_states()[0];
    let mut queued = None;
    for &step in steps {
        let next = Guard::Live.next_state(&state, step).ok_or("invalid step")?;
        match step {
            Accept | Replay => {
                let commit = db.handoff(req, 2).await?;
                assert_eq!(commit, db.travel_receipt(initial).await?);
                routes.release(c, 11);
            }
            Publish | Restart => {
                let current = db.shard_lease(c).await?.ok_or("no lease")?;
                if current.shard == 2 {
                    let receipt = ShardHandoffReceipt::committed(
                        source,
                        initial,
                        db.travel_receipt(initial).await?,
                    )
                    .ok_or("no receipt")?;
                    assert_eq!(receipt.fence, current);
                    routes.bind(c, receipt.target, 12);
                } else {
                    routes.bind(c, source, 11);
                }
            }
            Fence => {
                db.revoke_sessions(a).await?;
                assert!(db.handoff(req, 2).await.is_err());
            }
            Queue => queued = Some(db.for_shard(initial)),
            Write => {
                let pending = queued.take().ok_or("missing command")?;
                assert_eq!(
                    pending
                        .story_action(a, c, |hero| {
                            hero.kamas += 1;
                            Ok(())
                        })
                        .await
                        .is_ok(),
                    !state.revoked && !state.committed
                );
            }
            Reserve | Abort | Drain => {}
        }
        assert_eq!(routes.load(source), usize::from(next.source));
        assert_eq!(routes.load(target), usize::from(next.target));
        assert_eq!(db.travel_receipt(initial).await.is_ok(), next.committed);
        state = next;
    }
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn model_traces_replay_against_shard_router_and_writer() -> Test {
    replay(&[
        Reserve, Abort, Reserve, Queue, Accept, Write, Restart, Replay, Drain,
    ])
    .await?;
    replay(&[Reserve, Accept, Replay, Publish, Fence, Drain]).await?;
    replay(&[Queue, Reserve, Fence, Abort, Write, Restart, Drain]).await?;
    Ok(())
}

#[test]
fn shard_encoding_is_disjoint_and_old_socket_release_is_a_noop() {
    for zone in Zone::ALL {
        for copy in [0, 1, 123, u16::MAX] {
            let field = Shard::Field(zone, copy);
            assert_eq!(field.code().and_then(Shard::decode), Some(field));
        }
    }
    for run in [1, 288, 9_223_372_036_854_775_807] {
        let dungeon = Shard::Dungeon(run);
        assert_eq!(dungeon.code().and_then(Shard::decode), Some(dungeon));
    }
    assert!(Shard::decode(i64::MIN).is_none());
    assert!(Shard::Dungeon(0).code().is_none());
    assert!(Shard::decode(262_144).is_none());
    let mut router = ZoneShardRouter::default();
    let key = ShardKey::field("orelia", Zone::Valdoria, 0);
    let id = CharId(123);
    router.bind(id, key, 1);
    router.bind(id, key, 2);
    router.release(id, 1);
    assert_eq!(router.seat(id), Some((key, 2)));
    assert_eq!(router.load(key), 1);
}
