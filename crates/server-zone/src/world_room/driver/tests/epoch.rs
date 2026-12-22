//! One account, one pre-join socket, one in-flight write and one epoch bump.
//! Distinguish the SQLite commit from delivery of the postcommit notice.
use super::*;
use stateright::{Checker, Model, Property};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
struct State {
    epoch: u64,
    upgrade: Option<u64>,
    socket: Option<u64>,
    queued: Option<u64>,
    last_write: Option<(u64, u64)>,
    notice: bool,
    drained: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Begin,
    Admit,
    Queue,
    Commit,
    Revoke,
    Deliver,
    Drain,
}
use Step::{Admit, Begin, Commit, Deliver, Drain, Queue, Revoke};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Fence {
    Enabled,
    SkipAdmissionCheck,
    SkipWriterCheck,
    IgnoreNotice,
}

impl Model for Fence {
    type State = State;
    type Action = Step;

    fn init_states(&self) -> Vec<State> {
        vec![State::default()]
    }

    fn actions(&self, _: &State, out: &mut Vec<Step>) {
        out.extend([Begin, Admit, Queue, Commit, Revoke, Deliver, Drain]);
    }

    fn next_state(&self, s: &State, step: Step) -> Option<State> {
        let mut next = *s;
        match step {
            Begin if !s.drained && s.upgrade.is_none() && s.socket.is_none() => {
                next.upgrade = Some(s.epoch);
            }
            Admit => {
                let proof = next.upgrade.take()?;
                if !s.drained && (proof == s.epoch || *self == Self::SkipAdmissionCheck) {
                    next.socket = Some(proof);
                }
            }
            Queue if s.queued.is_none() => next.queued = Some(s.socket?),
            Commit => {
                let proof = next.queued.take()?;
                if proof == s.epoch || *self == Self::SkipWriterCheck {
                    next.last_write = Some((proof, s.epoch));
                }
            }
            Revoke if !s.drained && s.epoch == 0 => {
                next.epoch = 1;
                next.notice = true;
            }
            Deliver if s.notice => {
                next.notice = false;
                if *self != Self::IgnoreNotice && s.socket.is_some_and(|e| e < s.epoch) {
                    next.socket = None;
                }
            }
            Drain if !s.drained => {
                next.drained = true;
                next.socket = None;
            }
            _ => return None,
        }
        Some(next)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![
            Property::always("socket_fenced", |_, s: &State| {
                s.notice || s.socket.is_none_or(|epoch| epoch == s.epoch)
            }),
            Property::always("write_fenced", |_, s: &State| {
                s.last_write
                    .is_none_or(|(proof, at_commit)| proof == at_commit)
            }),
            Property::always("no_admission_during_drain", |_, s: &State| {
                !s.drained || s.socket.is_none()
            }),
            Property::sometimes("rejoined_and_saved", |_, s: &State| {
                !s.notice && s.socket == Some(1) && s.last_write == Some((1, 1))
            }),
        ]
    }
}

#[test]
fn epoch_model_exhausts_admission_revocation_commit_and_drain_interleavings() {
    let checked = Fence::Enabled.checker().spawn_bfs().join();
    checked.assert_properties();
    println!(
        "epoch model: {} unique states",
        checked.unique_state_count()
    );
    assert!(checked.unique_state_count() > 32);
}

#[test]
fn removing_any_fence_has_a_reachable_counterexample() {
    for (fault, invariant) in [
        (Fence::IgnoreNotice, "socket_fenced"),
        (Fence::SkipAdmissionCheck, "socket_fenced"),
        (Fence::SkipWriterCheck, "write_fenced"),
    ] {
        let broken = fault.checker().spawn_bfs().join();
        assert!(broken.discovery(invariant).is_some());
    }
}

async fn replay(steps: &[Step]) -> TestResult {
    let db = server_db::DbReactor::in_memory()?;
    let (a, c) = db.create_guest(1, "Mira".into(), [0; 12], None).await?;
    let mut room = Box::new(FreeWorldActor::new(Accounts::new(db.clone())));
    let mut events = db.revocations();
    let mut model = State::default();
    let mut inboxes = vec![];
    let mut queued = None;
    let mut upgrade = None;
    let mut last_write = None;
    for &step in steps {
        model = Fence::Enabled
            .next_state(&model, step)
            .ok_or("invalid replay")?;
        match step {
            Begin => {
                upgrade = Some(SessionClaims {
                    account_id: a,
                    session_epoch: db.session_epoch(a).await?,
                    expires_at_secs: u64::MAX,
                });
            }
            Admit => {
                let (out, rx) = delivery::channel(2);
                room.admit(7, out, upgrade.take()).await;
                inboxes.push(rx);
            }
            Queue => queued = Some(room.sessions[&7].epoch),
            Commit => {
                let epoch = queued.take().ok_or("no edit")?;
                let result = db
                    .for_session(a, epoch)
                    .record_milestone(a, c, "test_marker".into(), 1)
                    .await;
                match result {
                    Ok(_) => last_write = Some((epoch, db.session_epoch(a).await?)),
                    Err(auth::StoreError::UnknownAccount) => assert_ne!(epoch, model.epoch),
                    Err(other) => return Err(other.into()),
                }
            }
            Revoke => {
                db.revoke_sessions(a).await?;
            }
            Deliver => {
                let (owner, epoch) = events.try_recv()?;
                let _ = room.handle(Event::RevokeAccount(owner, epoch)).await;
            }
            Drain => room.drain().await?,
        }
        assert_eq!(db.session_epoch(a).await?, model.epoch);
        assert_eq!(room.sessions.get(&7).map(|s| s.epoch), model.socket);
        assert_eq!(last_write, model.last_write);
    }
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn epoch_model_traces_replay_against_the_real_actor_and_sqlite_writer() -> TestResult {
    replay(&[Begin, Revoke, Deliver, Admit, Begin, Admit, Queue, Commit]).await?;
    replay(&[Begin, Admit, Queue, Revoke, Commit, Deliver, Drain]).await?;
    replay(&[
        Begin, Admit, Queue, Commit, Revoke, Deliver, Begin, Drain, Admit,
    ])
    .await?;
    replay(&[Revoke, Begin, Admit, Deliver, Queue, Commit, Drain]).await?;
    Ok(())
}
