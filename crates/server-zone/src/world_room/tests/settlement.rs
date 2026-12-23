//! One ordinary or paid encounter, a two-generation rollout and an arbitrary
//! number of power losses, aborts and retries. The writer is the commit boundary.
//! The replay below runs both paths against a real SQLite file.
use auth::StoreError;
use kernel::{AccountId, CharId, MatchId, RegionId, dungeon::BELFRY_DUNGEON};
use server_db::{
    BattleKey, BattleWrite, DbReactor, DropTerms, DungeonWrite, EncounterGrant, RunEvent,
};
use stateright::{Checker, Model, Property};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Phase {
    #[default]
    Empty,
    Placement,
    Active,
    Settled,
}
use Phase::{Active, Empty, Placement, Settled};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
struct Board {
    phase: Phase,
    pin: u64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
struct State {
    version: u64,
    visible: Option<Board>,
    prepared: Option<Board>,
    durable: Board,
    debits: u8,
    grants: u8,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Fault {
    None,
    PublishEarly,
    Repin,
    LoseCharge,
    ReplayGrant,
}

#[derive(Clone, Copy)]
struct Journal {
    paid: bool,
    fault: Fault,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Stage,
    Abort,
    Commit,
    Publish,
    Reload,
    Crash,
    Recover,
    Retry,
}
use Step::{Abort, Commit, Crash, Publish, Recover, Reload, Retry, Stage};

impl Model for Journal {
    type State = State;
    type Action = Step;

    fn init_states(&self) -> Vec<State> {
        vec![State {
            version: 1,
            visible: Some(Board::default()),
            ..Default::default()
        }]
    }

    fn actions(&self, _: &State, out: &mut Vec<Step>) {
        out.extend([Stage, Abort, Commit, Publish, Reload, Crash, Recover, Retry]);
    }

    fn next_state(&self, s: &State, step: Step) -> Option<State> {
        let mut next = *s;
        match step {
            Stage if s.visible == Some(s.durable) && s.prepared.is_none() => {
                let phase = match s.durable.phase {
                    Empty => Placement,
                    Placement => Active,
                    Active => Settled,
                    Settled => return None,
                };
                let pin = if phase == Placement {
                    s.version
                } else {
                    s.durable.pin
                };
                next.prepared = Some(Board { phase, pin });
                if self.fault == Fault::PublishEarly {
                    next.visible = next.prepared;
                }
            }
            Abort => {
                next.prepared.take()?;
            }
            Commit => {
                next.durable = next.prepared.take()?;
                if next.durable.phase == Active && self.paid && self.fault != Fault::LoseCharge {
                    next.debits += 1;
                }
                if next.durable.phase == Settled {
                    next.grants += 1;
                }
            }
            Publish if s.visible.is_some() && s.prepared.is_none() => {
                next.visible = Some(s.durable);
            }
            Reload if s.version == 1 => next.version = 2,
            Crash if s.visible.is_some() => {
                next.prepared = None;
                next.visible = None;
            }
            Recover if s.visible.is_none() => {
                let mut saved = s.durable;
                if self.fault == Fault::Repin && saved.phase != Empty {
                    saved.pin = s.version;
                }
                next.visible = Some(saved);
            }
            Retry if s.durable.phase == Settled && s.visible.is_some() => {
                if self.fault == Fault::ReplayGrant {
                    next.grants = 2;
                }
            }
            _ => return None,
        }
        Some(next)
    }

    fn properties(&self) -> Vec<Property<Self>> {
        vec![
            Property::always("publish_after_commit", |_, s: &State| {
                s.visible.is_none_or(|b| b.phase <= s.durable.phase)
            }),
            Property::always("pin_survives_restart", |_, s: &State| {
                s.visible
                    .is_none_or(|b| b.phase == Empty || b.pin == s.durable.pin)
            }),
            Property::always("admission_debit", |m, s: &State| {
                s.debits == u8::from(m.paid && s.durable.phase >= Active)
            }),
            Property::always("single_receipt", |_, s: &State| {
                s.grants == u8::from(s.durable.phase == Settled)
            }),
            Property::sometimes("past_generation_paid", |_, s: &State| {
                s.durable
                    == Board {
                        phase: Settled,
                        pin: 1,
                    }
                    && s.version == 2
            }),
        ]
    }
}

#[test]
fn placement_and_paid_transfer_exhaust_reload_crash_abort_and_retry_boundaries() {
    for paid in [false, true] {
        let checker = Journal {
            paid,
            fault: Fault::None,
        }
        .checker()
        .spawn_bfs()
        .join();
        checker.assert_properties();
        let count = checker.unique_state_count();
        println!("journal model paid={paid}: {count} unique states");
        assert!(count > 32);
    }
}

#[test]
fn removing_each_writer_guarantee_produces_a_counterexample() {
    for (fault, property) in [
        (Fault::PublishEarly, "publish_after_commit"),
        (Fault::Repin, "pin_survives_restart"),
        (Fault::LoseCharge, "admission_debit"),
        (Fault::ReplayGrant, "single_receipt"),
    ] {
        let broken = Journal { paid: true, fault }.checker().spawn_bfs().join();
        assert!(broken.discovery(property).is_some());
    }
}

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

struct Replay {
    key: BattleKey,
    seat: (CharId, AccountId),
    mob: u8,
}

impl Replay {
    async fn reserve(db: &DbReactor, paid: bool) -> Result<Self> {
        let (a, c) = db
            .create_guest(1, "Mira".into(), [0; 12], Some([0; 4]))
            .await?;
        if paid {
            db.story_action(a, c, |h| {
                h.level = 9;
                for mark in [
                    "dawnbreak_crypt_clear",
                    "belfry_cleared",
                    "quest_done:Q1.3",
                    "quest_done:Q2.2",
                    "quest_done:Q2.4",
                    "quest_done:Q3.1",
                ] {
                    h.milestones.insert(mark.into(), 1);
                }
                h.inventory.insert("key_bell_belfry".into(), 1);
                Ok(())
            })
            .await?;
        }
        let key = BattleKey {
            room_id: db.reserve_room().await?,
            battle_id: MatchId(1),
        };
        Ok(Self {
            key,
            seat: (c, a),
            mob: if paid { BELFRY_DUNGEON } else { 0 },
        })
    }

    fn row(&self, phase: Phase) -> BattleWrite {
        BattleWrite {
            key: self.key,
            seats: vec![self.seat],
            checkpoint: format!("{phase:?}"),
        }
    }

    fn terms(&self, pin: u64) -> DropTerms {
        DropTerms {
            mob: self.mob,
            version: pin,
            digest: auth::crypto::sha256(&pin.to_be_bytes()),
            rates: [10_000; server_db::SOURCES.len()],
        }
    }

    async fn commit(&self, db: &DbReactor, board: Board) -> Result {
        let row = self.row(board.phase);
        match board.phase {
            Empty => return Err("invalid stage".into()),
            Placement => db.admit_battle(row, self.terms(board.pin)).await?,
            Active if self.mob == 0 => db.checkpoint_battles(vec![row], vec![]).await?,
            Active => {
                db.start_reserved_dungeon(Some(self.key), row.seats.clone(), move |run, _| {
                    Ok((
                        DungeonWrite {
                            run,
                            revision: 1,
                            mob: BELFRY_DUNGEON,
                            tier: 1,
                            room: 1,
                            checkpoint: row.checkpoint,
                            event: RunEvent::Enter(row.seats),
                        },
                        (),
                    ))
                })
                .await?;
            }
            Settled if self.mob == 0 => {
                db.settle_encounter(
                    row.seats,
                    EncounterGrant {
                        room_id: self.key.room_id,
                        battle_id: self.key.battle_id,
                        challenge_id: 0,
                        challenge_status: 2,
                        xp: 45,
                        sunmarks: 25,
                        region: RegionId::Valdoria,
                        mob: 0,
                    },
                )
                .await?;
            }
            Settled => {
                db.save_dungeon(DungeonWrite {
                    run: 1,
                    revision: 2,
                    mob: BELFRY_DUNGEON,
                    tier: 1,
                    room: 3,
                    checkpoint: row.checkpoint,
                    event: RunEvent::Clear {
                        rear: vec![],
                        challenge: false,
                        loot: false,
                    },
                })
                .await?;
            }
        }
        Ok(())
    }

    async fn compare(&self, db: &DbReactor, state: State) -> Result {
        let (c, a) = self.seat;
        let board = state.durable;
        let paid = self.mob != 0;
        let ordinary = board.phase == Placement || (!paid && board.phase == Active);
        let rows = db.active_battles().await?;
        assert_eq!(rows.len(), usize::from(ordinary));
        if ordinary {
            assert_eq!(rows[0].0, self.row(board.phase));
        }
        assert_eq!(
            db.battle_terms(self.key).await?,
            ordinary.then(|| self.terms(board.pin))
        );
        if paid {
            assert_eq!(
                db.dungeon_terms(1).await?,
                (board.phase >= Active).then(|| self.terms(board.pin))
            );
            assert_eq!(
                db.active_dungeon(a, c).await?,
                (board.phase == Active).then(|| self.row(Active).checkpoint)
            );
        }
        let inv = db.character_sheet(a, c).await?.inventory;
        let qty = |item: &str| inv.get(item).copied().unwrap_or_default();
        assert_eq!(
            qty("key_bell_belfry"),
            u32::from(paid) - u32::from(state.debits)
        );
        assert_eq!(
            qty(if paid {
                "token_boss_relic"
            } else {
                "mat_tally_brass"
            }),
            u32::from(state.grants)
        );
        Ok(())
    }
}

#[tokio::test]
async fn journal_traces_replay_against_both_writer_paths_with_real_database_reopens() -> Result {
    for paid in [false, true] {
        let files = crate::auth_http::tests::TestDir::create()?;
        let mut db = files.db()?;
        let replay = Replay::reserve(&db, paid).await?;
        let model = Journal {
            paid,
            fault: Fault::None,
        };
        let mut state = model.init_states()[0];
        for step in [
            Stage, Abort, Stage, Reload, Commit, Crash, Recover, Stage, Commit, Publish, Crash,
            Recover, Stage, Commit, Crash, Recover, Retry,
        ] {
            state = model.next_state(&state, step).ok_or("invalid replay")?;
            match step {
                Abort => {
                    let mut bad = replay.row(Placement);
                    bad.seats.clear();
                    assert_eq!(
                        db.admit_battle(bad, replay.terms(1)).await,
                        Err(StoreError::InvalidTransaction)
                    );
                }
                Commit | Retry => replay.commit(&db, state.durable).await?,
                Crash => {
                    db.close().await?;
                    db = files.db()?;
                }
                _ => {}
            }
            replay.compare(&db, state).await?;
        }
        db.close().await?;
    }
    Ok(())
}
