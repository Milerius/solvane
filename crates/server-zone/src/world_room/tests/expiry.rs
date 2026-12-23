use super::*;
use crate::{auth_http::tests::TestDir, delivery};
use proto::{Access, TacticalIntent as Cmd};
use server_db::DbReactor;
use sim_core::{BELFRY_DUNGEON, BattlePhase};
type TestResult = Result<(), Box<dyn std::error::Error>>;

#[tokio::test(start_paused = true)]
async fn ending_a_lease_during_an_unpublished_disconnect_closes_the_overlay_once_or_evicts()
-> TestResult {
    let _clock = hold_clock_for_writer();
    for full in [false, true] {
        let db = DbReactor::in_memory()?;
        let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
        let mut reader = guest(&mut room, 1, ClassId::RIFTWEAVER).await;
        send(&mut room, 1, Intent::ChallengeMob(0)).await;
        let frame = update(&mut reader);
        if full {
            let (out, rx) = delivery::channel(1);
            assert!(out.try_send(Reply::Pong { client_ms: 1 }).is_ok());
            room.sessions.get_mut(&1).ok_or("lost session")?.out = out;
            reader = rx;
        }
        // Simulate the schedule despawning the avatar before the network
        // observer has dequeued Leave. No snapshot may contain a ghost.
        sim_core::remove_free_player(&mut room.world, CharId(1));
        step_free_world(&mut room.world, 29_900);
        room.tick(None);
        assert!(room.journal.key(frame.battle_id).is_none());
        if full {
            assert!(!room.sessions.contains_key(&1));
            assert!(*reader.close.borrow());
        } else {
            assert_eq!(reader.try_recv()?, Reply::BattleUpdate(None));
            assert_eq!(room.sessions[&1].battle_id, None);
            room.tick(None);
            assert!(reader.try_recv().is_err());
        }
        room.flush_battles(false).await?;
        assert_eq!(db.active_battles().await?, []);
        db.close().await?;
    }
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn a_displaced_member_with_a_lost_reader_cannot_hold_another_players_reservation()
-> TestResult {
    let _clock = hold_clock_for_writer();
    let db = DbReactor::in_memory()?;
    let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
    let mut host = guest(&mut room, 1, ClassId::RIFTWEAVER).await;
    let mut peer = guest(&mut room, 2, ClassId::BRIARHEX).await;
    send(&mut room, 1, Intent::ChallengeMob(0)).await;
    let key = update(&mut host).battle_id;
    send(&mut room, 2, Intent::JoinBattle(0)).await;
    update(&mut host);
    update(&mut peer);
    drop(peer);
    send(&mut room, 2, Intent::CombatRetreat).await;
    assert_eq!(update(&mut host).battle_id, key);
    assert!(!room.sessions.contains_key(&2));
    assert!(
        room.world
            .resource::<CombatRoom>()
            .battle(CharId(2))
            .is_none()
    );
    room.drain().await?;
    assert_eq!(
        db.active_battles().await?[0].0.seats,
        [(CharId(1), AccountId(1))]
    );
    db.close().await?;
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn offline_expiry_retries_a_failed_retirement_without_resurrecting_the_encounter()
-> TestResult {
    let _clock = hold_clock_for_writer();
    let dir = TestDir::create()?;
    let db = dir.db()?;
    let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
    let mut reader = guest(&mut room, 1, ClassId::RIFTWEAVER).await;
    send(&mut room, 1, Intent::ChallengeMob(0)).await;
    let key = update(&mut reader).battle_id;
    let receipt = room.journal.key(key).ok_or("no reservation")?;
    room.leave(1);
    step_free_world(&mut room.world, 29_900);
    assert!(
        room.world
            .resource::<CombatRoom>()
            .battle(CharId(1))
            .is_some()
    );
    room.tick(None);
    room.expire_turns().await;
    assert!(room.journal.key(key).is_none());
    assert!(room.disconnected.is_empty());
    assert!(
        room.world
            .resource::<CombatRoom>()
            .battle(CharId(1))
            .is_none()
    );
    let sql = dir.connection()?;
    sql.execute_batch(
        "CREATE TRIGGER stop_delete BEFORE DELETE ON active_battles
        BEGIN SELECT RAISE(ABORT,'test full'); END;",
    )?;
    assert!(room.flush_battles(false).await.is_err());
    assert!(db.battle_terms(receipt).await?.is_some());
    sql.execute_batch("DROP TRIGGER stop_delete")?;
    room.flush_battles(false).await?;
    assert_eq!(db.battle_terms(receipt).await?, None);
    db.close().await?;
    let db = dir.db()?;
    assert_eq!(db.active_battles().await?, []);
    let mut fresh = FreeWorldActor::new(Accounts::new(db.clone()));
    fresh.recover_battles().await?;
    assert!(
        persistence::rejoin(&mut fresh, AccountId(1))
            .await
            .2
            .is_none()
    );
    db.close().await?;
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn timed_ready_requires_a_real_commit_and_expiring_unpaid_descent_never_spends_a_key()
-> TestResult {
    let _clock = hold_clock_for_writer();
    let dir = TestDir::create()?;
    let db = dir.db()?;
    let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
    let mut reader = guest(&mut room, 1, ClassId::RIFTWEAVER).await;
    send(&mut room, 1, Intent::ChallengeMob(0)).await;
    let original = update(&mut reader);
    let admitted = db.active_battles().await?;
    step_free_world(&mut room.world, 30_000);
    dir.fail_inserts("active_battle_seats")?;
    room.expire_turns().await;
    assert_eq!(db.active_battles().await?, admitted);
    assert!(reader.try_recv().is_err());
    dir.restore_writes()?;
    room.expire_turns().await;
    let active = update(&mut reader);
    assert_eq!(active.battle_id, original.battle_id);
    assert_eq!(active.phase, BattlePhase::Active);
    send(&mut room, 1, Intent::CombatRetreat).await;
    assert_eq!(reader.try_recv(), Ok(Reply::BattleUpdate(None)));
    lobby::gate_access(&db, 1, 1).await?;
    let id = CharId(1);
    sim_core::restore_position(
        &mut room.world,
        id,
        SpaceId::Exterior,
        sim_core::BELFRY_GATE_POS,
        0,
        3,
    )
    .ok_or("no gate")?;
    send(
        &mut room,
        1,
        Intent::Descend {
            mob: BELFRY_DUNGEON,
            tier: 1,
        },
    )
    .await;
    let descent = update(&mut reader).battle_id;
    assert!(room.journal.key(descent).is_some());
    step_free_world(&mut room.world, 30_000);
    room.expire_turns().await;
    assert_eq!(reader.try_recv(), Ok(Reply::BattleUpdate(None)));
    assert!(room.journal.key(descent).is_none());
    assert_eq!(db.active_battles().await?, []);
    assert!(db.saved_descent(AccountId(1), id).await?.is_none());
    assert_eq!(
        db.character_sheet(AccountId(1), id).await?.inventory["key_bell_belfry"],
        1
    );
    db.close().await?;
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn displaced_socket_late_frames_and_unassigned_watchers_have_no_authority() -> TestResult {
    let _clock = hold_clock_for_writer();
    let db = DbReactor::in_memory()?;
    let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
    let mut first = guest(&mut room, 1, ClassId::GALEBLADE).await;
    send(&mut room, 1, Intent::ChallengeMob(0)).await;
    let key = update(&mut first).battle_id;
    let (mut second, _, placement) = persistence::rejoin(&mut room, AccountId(1)).await;
    assert_eq!(placement.ok_or("lost placement")?.battle_id, key);
    assert!(*first.close.borrow());
    let late = proto::WorldClientEnvelope {
        version: WORLD_PROTOCOL_VERSION,
        seq: 7,
        intent: Intent::CombatRetreat,
    };
    room.request(1, late).await;
    assert!(second.try_recv().is_err());
    assert!(room.sessions.contains_key(&5));
    let (tx, mut pending) = delivery::channel(1);
    room.connect(7, tx, None);
    let watch = Cmd::Watch(Some((0, key)));
    for socket in [1, 7] {
        assert!(room.tactical(socket, CharId(77), watch).await.is_err());
    }
    let peers = sim_core::snapshot_free_world(&mut room.world);
    let index = super::super::visibility::Views::new(
        &peers,
        &room.sessions,
        room.world.resource::<CombatRoom>(),
    );
    assert_eq!(index.snapshot_for_viewer(CharId(77)), []);
    send(&mut room, 5, Intent::CombatReady).await;
    assert_eq!(update(&mut second).battle_id, key);
    assert!(pending.try_recv().is_err());
    send(&mut room, 7, Intent::Ping { client_ms: 1 }).await;
    send(&mut room, 7, Intent::Ping { client_ms: 2 }).await;
    assert!(*pending.close.borrow());
    assert!(!room.sessions.contains_key(&7));
    assert!(super::super::combat::battle_action(&Intent::Ping { client_ms: 0 }).is_err());
    db.close().await?;
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn lost_readers_are_evicted_on_delayed_round_host_update_and_lease_close() -> TestResult {
    let _clock = hold_clock_for_writer();
    let db = DbReactor::in_memory()?;
    let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
    let mut host = guest(&mut room, 1, ClassId::RIFTWEAVER).await;
    let mut peer = guest(&mut room, 2, ClassId::BRIARHEX).await;
    let mut late = guest(&mut room, 3, ClassId::BRIARHEX).await;
    send(&mut room, 1, Intent::ChallengeMob(0)).await;
    let key = update(&mut host).battle_id;
    send(
        &mut room,
        1,
        Intent::Tactics(Cmd::Policy(key, Access::Open, true)),
    )
    .await;
    update(&mut host);
    for (socket, reader) in [(2, &mut peer), (3, &mut late)] {
        send(
            &mut room,
            socket,
            Intent::Tactics(Cmd::Watch(Some((0, key)))),
        )
        .await;
        assert_eq!(reader.try_recv(), Ok(Reply::WatchUpdate(None)));
    }
    send(&mut room, 1, Intent::CombatReady).await;
    update(&mut host);
    let current = room
        .world
        .resource::<CombatRoom>()
        .battle(CharId(1))
        .ok_or("missing battle")?
        .clone();
    room.publish_round(&current);
    assert!(late.try_recv().is_err());
    drop(peer);
    send(&mut room, 1, Intent::CombatEndTurn).await;
    update(&mut host);
    assert!(matches!(late.try_recv(), Ok(Reply::WatchUpdate(Some(_)))));
    assert!(!room.sessions.contains_key(&2));
    drop(late);
    room.close_lobby(key);
    assert!(!room.sessions.contains_key(&3));
    drop(host);
    send(&mut room, 1, Intent::CombatEndTurn).await;
    assert!(room.sessions.is_empty());
    assert_eq!(room.disconnected[&CharId(1)].0, AccountId(1));
    assert_eq!(db.active_battles().await?.len(), 1);
    db.close().await?;
    Ok(())
}
