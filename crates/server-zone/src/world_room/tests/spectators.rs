//! Connection IDs are ephemeral. Invitations survive the placement while
//! spectator access is checked again for every delivered round.
use super::*;
use proto::{Access, TacticalIntent as Command};
use sim_core::ActiveBattle;
type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

fn battle(room: &FreeWorldActor) -> Result<&ActiveBattle> {
    room.world
        .resource::<CombatRoom>()
        .battle(CharId(1))
        .ok_or_else(|| "no battle".into())
}

#[tokio::test(start_paused = true)]
async fn invitations_commit_before_publication_survive_recovery_and_expire_at_lock() -> Result {
    let _clock = hold_clock_for_writer();
    let dir = crate::auth_http::tests::TestDir::create()?;
    let db = dir.db()?;
    let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
    let mut host = guest(&mut room, 1, ClassId::RIFTWEAVER).await;
    send(&mut room, 1, Intent::ChallengeMob(0)).await;
    let key = update(&mut host).battle_id;
    send(
        &mut room,
        1,
        Intent::Tactics(Command::Policy(key, Access::Invite, false)),
    )
    .await;
    update(&mut host);
    let invite = |n| Intent::Tactics(Command::Invite(key, CharId(n)));
    dir.fail_inserts("active_battle_seats")?;
    send(&mut room, 1, invite(2)).await;
    assert!(matches!(host.try_recv(), Ok(Reply::Rejected { .. })));
    assert!(!battle(&room)?.invited(CharId(2)));
    dir.restore_writes()?;
    for id in [5, 4, 3, 2, 6, 9, 7, 8, 2] {
        send(&mut room, 1, invite(id)).await;
        update(&mut host);
    }
    for id in [0, 1, 10, u64::MAX] {
        send(&mut room, 1, invite(id)).await;
        assert!(matches!(host.try_recv(), Ok(Reply::Rejected { .. })));
    }
    room.drain().await?;
    drop(room);
    db.close().await?;
    let db = dir.db()?;
    let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
    room.recover_battles().await?;
    let (mut host, _, resumed) = persistence::rejoin(&mut room, AccountId(1)).await;
    assert_eq!(resumed.ok_or("placement not recovered")?.battle_id, key);
    for id in 2..=9 {
        FreeWorldActor::check_invite(CharId(id), battle(&room)?)?;
    }
    assert!(FreeWorldActor::check_invite(CharId(10), battle(&room)?).is_err());
    let mut invited = guest(&mut room, 2, ClassId::GALEBLADE).await;
    send(&mut room, 2, Intent::JoinBattle(0)).await;
    assert_eq!(update(&mut invited).battle_id, key);
    update(&mut host);
    for socket in [5, 2] {
        send(&mut room, socket, Intent::CombatReady).await;
        update(&mut host);
        update(&mut invited);
    }
    assert!(!battle(&room)?.invited(CharId(2)));
    assert_eq!(battle(&room)?.phase(), sim_core::BattlePhase::Active);
    db.close().await?;
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn delayed_round_rechecks_realm_proximity_and_capacity_then_closes_all_views() -> Result {
    let _clock = hold_clock_for_writer();
    let db = server_db::DbReactor::in_memory()?;
    let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
    let mut host = guest(&mut room, 1, ClassId::RIFTWEAVER).await;
    let mut watchers = vec![];
    for socket in 2..=10 {
        watchers.push(guest(&mut room, socket, ClassId::AEGISWARDEN).await);
    }
    send(&mut room, 1, Intent::ChallengeMob(0)).await;
    let key = update(&mut host).battle_id;
    send(
        &mut room,
        1,
        Intent::Tactics(Command::Policy(key, Access::Open, true)),
    )
    .await;
    update(&mut host);
    for socket in 2..=10 {
        send(
            &mut room,
            socket,
            Intent::Tactics(Command::Watch(Some((0, key)))),
        )
        .await;
    }
    for reader in &mut watchers[..8] {
        assert_eq!(reader.try_recv(), Ok(Reply::WatchUpdate(None)));
    }
    assert!(matches!(watchers[8].try_recv(), Ok(Reply::Rejected { .. })));
    send(&mut room, 1, Intent::CombatReady).await;
    update(&mut host);
    room.sessions.get_mut(&2).ok_or("lost spectator")?.realm_id = "kaelis";
    let (_, mut pose) = room
        .world
        .query::<(&ActorIdentity, &mut WorldTransform)>()
        .iter_mut(&mut room.world)
        .find(|(actor, _)| actor.char_id == CharId(3))
        .ok_or("no position")?;
    pose.pos.x_mm += 40_000;
    sim_core::remove_free_player(&mut room.world, CharId(4));
    send(&mut room, 1, Intent::CombatEndTurn).await;
    update(&mut host);
    for reader in &mut watchers[..3] {
        assert_eq!(reader.try_recv(), Ok(Reply::WatchUpdate(None)));
    }
    for reader in &mut watchers[3..8] {
        assert!(matches!(reader.try_recv(), Ok(Reply::WatchUpdate(Some(_)))));
    }
    room.close_lobby(key);
    for reader in &mut watchers[..3] {
        assert!(reader.try_recv().is_err());
    }
    for reader in &mut watchers[3..8] {
        assert_eq!(reader.try_recv(), Ok(Reply::WatchUpdate(None)));
    }
    db.close().await?;
    Ok(())
}
