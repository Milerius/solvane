//! A paid visit outlives each individual connection, even between fights.
use super::*;
use server_db::DbReactor;
use sim_core::{BELFRY_DUNGEON, RoomView};

type Test<T = ()> = Result<T, Box<dyn std::error::Error>>;

fn view(reader: &mut Reader) -> Test<RoomView> {
    match reader.try_recv()? {
        Reply::Dungeon(Some(view)) => Ok(view),
        other => Err(format!("expected floor state, received {other:?}").into()),
    }
}

async fn admit(db: &DbReactor) -> Test<(FreeWorldActor, Reader, Reader, RoomView)> {
    let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
    let mut one = guest(&mut room, 1, ClassId::RIFTWEAVER).await;
    let mut two = guest(&mut room, 2, ClassId::GALEBLADE).await;
    for id in 1..=2 {
        lobby::gate_access(db, id, 1).await?;
        sim_core::restore_position(
            &mut room.world,
            CharId(id),
            SpaceId::Exterior,
            sim_core::BELFRY_GATE_POS,
            0,
            3,
        )
        .ok_or("gate")?;
    }
    send(
        &mut room,
        1,
        Intent::Descend {
            mob: BELFRY_DUNGEON,
            tier: 1,
        },
    )
    .await;
    update(&mut one);
    send(&mut room, 2, Intent::JoinDungeon(CharId(1))).await;
    for seat in [1, 2] {
        update(&mut one);
        update(&mut two);
        send(&mut room, seat, Intent::CombatReady).await;
    }
    let floor = view(&mut one)?;
    assert_eq!(floor.run, view(&mut two)?.run);
    Ok((room, one, two, floor))
}

#[tokio::test(start_paused = true)]
async fn queued_steering_cannot_move_a_character_in_a_later_paid_run() -> Test {
    let _clock = hold_clock_for_writer();
    let db = DbReactor::in_memory()?;
    let (mut room, mut one, mut two, first) = admit(&db).await?;
    let id = CharId(1);
    send(&mut room, 1, Intent::Steer { dir_x: 1, dir_z: 0 }).await;
    let stale = room.walks.remove(&id).ok_or("no steering")?;
    send(&mut room, 1, Intent::CombatRetreat).await;
    view(&mut one)?;
    view(&mut two)?;
    send(&mut room, 2, Intent::CombatRetreat).await;
    assert_eq!(one.try_recv()?, Reply::BattleUpdate(None));
    lobby::gate_access(&db, 1, 1).await?;
    send(
        &mut room,
        1,
        Intent::Descend {
            mob: BELFRY_DUNGEON,
            tier: 1,
        },
    )
    .await;
    update(&mut one);
    send(&mut room, 1, Intent::CombatReady).await;
    let second = view(&mut one)?;
    assert_ne!(first.run, second.run);
    room.walks.insert(id, stale);
    room.advance_walks().await;
    assert!(!room.walks.contains_key(&id));
    assert!(one.try_recv().is_err());
    let battle = room
        .world
        .resource::<CombatRoom>()
        .battle(id)
        .ok_or("lost floor")?;
    assert_eq!(battle.room_view(id), Some(second));
    room.drain().await?;
    db.close().await?;
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn full_dungeon_channel_releases_socket_and_blocks_engagement_until_the_seat_returns() -> Test
{
    let _clock = hold_clock_for_writer();
    let db = DbReactor::in_memory()?;
    let (mut room, mut host, _ally, floor) = admit(&db).await?;
    let guests = [AccountId(1), AccountId(2)];
    let (out, mut stalled) = crate::delivery::channel(1);
    let ping = Reply::Pong { client_ms: 4 };
    assert!(out.try_send(ping.clone()).is_ok());
    room.sessions.get_mut(&2).ok_or("missing ally")?.out = out;
    room.resume_walk(2);
    assert!(!room.sessions.contains_key(&2));
    assert_eq!(stalled.try_recv()?, ping);
    assert!(stalled.is_closed());
    let owner = room.member(CharId(2)).ok_or("lost seat")?;
    assert_eq!(owner.0, guests[1]);
    send(
        &mut room,
        1,
        Intent::EngagePack {
            run: floor.run,
            revision: floor.revision,
        },
    )
    .await;
    assert!(
        matches!(host.try_recv(),Ok(Reply::Rejected{reason,..}) if reason=="combat_unavailable")
    );
    let (mut ally, _, b) = persistence::rejoin(&mut room, guests[1]).await;
    assert!(b.is_none());
    assert_eq!(view(&mut ally)?.run, floor.run);
    assert!(room.disconnected.is_empty());
    send(&mut room, 1, Intent::CombatRetreat).await;
    let vote = view(&mut host)?;
    assert_eq!(view(&mut ally)?.revision, vote.revision);
    assert_eq!(vote.revision, floor.revision + 1);
    send(&mut room, 1, Intent::CombatRetreat).await;
    assert!(matches!(host.try_recv(), Ok(Reply::Rejected { .. })));
    room.drain().await?;
    let mut restored = FreeWorldActor::new(Accounts::new(db.clone()));
    let (mut ally, _, _) = persistence::rejoin(&mut restored, guests[1]).await;
    assert_eq!(view(&mut ally)?.revision, vote.revision);
    send(&mut restored, 5, Intent::CombatRetreat).await;
    assert_eq!(ally.try_recv()?, Reply::BattleUpdate(None));
    restored.expire_turns().await;
    assert!(restored.disconnected.is_empty());
    for a in guests {
        assert!(db.saved_descent(a, CharId(a.0)).await?.is_none());
    }
    restored.drain().await?;
    db.close().await?;
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn disconnect_clears_steering_and_exterior_actors_never_appear_on_the_floor() -> Test {
    let _clock = hold_clock_for_writer();
    let db = DbReactor::in_memory()?;
    let (mut room, mut one, _two, floor) = admit(&db).await?;
    let _outside = guest(&mut room, 3, ClassId::RIFTWEAVER).await;
    let mut peers = sim_core::snapshot_free_world(&mut room.world);
    assert_eq!(peers.len(), 3);
    FreeWorldActor::private_peers(
        room.world.resource::<CombatRoom>(),
        &room.walks,
        CharId(1),
        &mut peers,
    );
    assert_eq!(peers.len(), 2);
    assert!(
        peers
            .iter()
            .all(|p| p.space == floor.space && p.char_id != CharId(3))
    );
    send(&mut room, 1, Intent::Steer { dir_x: 1, dir_z: 0 }).await;
    send(&mut room, 2, Intent::CombatRetreat).await;
    let vote = view(&mut one)?;
    assert_eq!((floor.run, floor.space), (vote.run, vote.space));
    room.advance_walks().await;
    assert_eq!(view(&mut one)?.players[0].1.x, floor.players[0].1.x + 1);
    room.leave(1);
    assert!(room.walks.is_empty());
    room.drain().await?;
    db.close().await?;
    Ok(())
}
