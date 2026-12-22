use super::*;
use sim_core::{BattlePhase, CombatLease};

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[tokio::test(start_paused = true)]
async fn roster_dyes_survive_future_class_fallback_and_invalid_refreshes() -> TestResult {
    let _clock = hold_clock_for_writer();
    let db = server_db::DbReactor::in_memory()?;
    let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
    let (tx, _reader) = crate::delivery::channel(16);
    room.connect(1, tx, None);
    assert_eq!(
        room.join(1, "Bad\nName", ClassId::AEGISWARDEN, [0; 12], None)
            .await,
        Err("invalid_name")
    );
    assert!(room.sessions[&1].owner.is_none());
    let look = kernel::dye_catalog::default_appearance(ClassId(5)).to_bytes();
    let (owner, id) = db.create_guest(1, "Reed".into(), look, None).await?;
    assert_eq!(owner, AccountId(1));
    let (_reader, hero, _) = rejoin(&mut room, owner).await;
    assert_eq!(hero.class, ClassId::AEGISWARDEN);
    assert_eq!(hero.appearance[1..], look[1..]);
    assert_eq!(
        db.active_character(owner).await?.appearance.to_bytes(),
        look
    );
    let before = room.world.resource::<sim_core::HarvestLedger>().clone();
    room.refresh_satchel(owner, CharId(u64::MAX)).await;
    room.refresh_satchel(AccountId(2), id).await;
    assert_eq!(room.world.resource::<sim_core::HarvestLedger>(), &before);
    db.close().await?;
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn a_lost_owner_binding_blocks_settlement_and_keeps_the_escrow() -> TestResult {
    let _clock = hold_clock_for_writer();
    let db = server_db::DbReactor::in_memory()?;
    let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
    let mut reader = guest(&mut room, 1, ClassId::AEGISWARDEN).await;
    let id = CharId(1);
    send(&mut room, 1, Intent::ChallengeMob(0)).await;
    update(&mut reader);
    let saved = db.active_battles().await?;
    let hero = db.character_sheet(AccountId(1), id).await?;
    let staged = room
        .world
        .resource::<CombatRoom>()
        .battle(id)
        .ok_or("battle")?
        .clone();
    room.leave(1);
    room.disconnected.remove(&id).ok_or("lost seat")?;
    let loot = sim_core::BattleLoot {
        xp_gained: 100,
        kamas_gained: 50,
        region_seal: kernel::RegionId::Valdoria,
    };
    assert_eq!(
        room.award_party(id, &staged, loot).await,
        Err("invalid_session")
    );
    assert_eq!(db.active_battles().await?, saved);
    assert_eq!(db.character_sheet(AccountId(1), id).await?, hero);
    db.close().await?;
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn retry_keeps_the_latest_pose_and_both_regions_discovered_during_a_failed_write()
-> TestResult {
    let _clock = hold_clock_for_writer();
    let dir = crate::auth_http::tests::TestDir::create()?;
    let db = dir.db()?;
    let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
    let mut reader = guest(&mut room, 1, ClassId::AEGISWARDEN).await;
    let id = CharId(1);
    for (region, point) in &sim_core::WAYSTONES[..2] {
        let hero = sim_core::restore_position(&mut room.world, id, SpaceId::Exterior, *point, 0, 3)
            .ok_or("waystone")?;
        assert_eq!(hero.region, *region);
        if *region == kernel::RegionId::Valdoria {
            room.checkpoint_socket(1);
        }
    }
    dir.fail_inserts("character_positions")?;
    let lock = dir.connection()?;
    lock.execute_batch("BEGIN IMMEDIATE")?;
    // The writer cannot return until the next live snapshot confirms that the
    // room has observed the second waystone and staged the new coordinates.
    tokio::time::advance(Duration::from_millis(u64::from(TICK_MS) + 1)).await;
    let ((), frame) = tokio::join!(room.flush_positions(), async {
        let frame = reader.recv().await;
        lock.execute_batch("ROLLBACK")?;
        Ok::<_, rusqlite::Error>(frame)
    });
    assert!(matches!(frame?, Some(Reply::Snapshot { .. })));
    assert!(db.position(AccountId(1), id).await?.is_none());
    dir.restore_writes()?;
    room.flush_positions().await;
    let saved = db.position(AccountId(1), id).await?.ok_or("retry lost")?;
    assert_eq!(saved.pos, sim_core::WAYSTONES[1].1);
    let hero = db.character_sheet(AccountId(1), id).await?;
    assert_eq!(hero.milestones["_success:visits"], (1 << 7) | (1 << 8));
    db.close().await?;
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn periodic_failure_retries_once_due_and_shutdown_bypasses_the_delay() -> TestResult {
    let _clock = hold_clock_for_writer();
    let dir = crate::auth_http::tests::TestDir::create()?;
    let db = dir.db()?;
    let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
    let mut reader = guest(&mut room, 1, ClassId::AEGISWARDEN).await;
    send(&mut room, 1, Intent::ChallengeMob(0)).await;
    update(&mut reader);
    for (tick, draining) in [(100, false), (200, true)] {
        let before = db.active_battles().await?;
        step_free_world(&mut room.world, 750);
        room.journal.tick(tick, &[]);
        dir.fail_inserts("active_battle_seats")?;
        room.periodic_checkpoint().await;
        dir.restore_writes()?;
        for _ in 0..50 {
            room.periodic_checkpoint().await;
        }
        assert_eq!(db.active_battles().await?, before);
        if draining {
            room.drain().await?;
        } else {
            tokio::time::advance(Duration::from_secs(1)).await;
            room.periodic_checkpoint().await;
        }
        let after = db.active_battles().await?;
        assert_eq!(after.len(), 1);
        assert_ne!(after, before);
    }
    db.close().await?;
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn staged_admission_needs_the_current_signed_in_owner_and_matching_reward_snapshot()
-> TestResult {
    let _clock = hold_clock_for_writer();
    let db = server_db::DbReactor::in_memory()?;
    let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
    let _reader = guest(&mut room, 1, ClassId::RIFTWEAVER).await;
    let id = CharId(1);
    room.combat_sheet(1, id).await?;
    let staged = sim_core::stage_battle(&mut room.world, id, 0, 3.into(), false)?;
    let selected = room.journal.selected.take().ok_or("missing source")?;
    assert!(room.save_encounter(&staged).await.is_err());
    let mut wrong = selected;
    wrong.0[0] ^= 1;
    room.journal.selected = Some(wrong);
    assert!(room.save_encounter(&staged).await.is_err());
    room.journal.selected = Some(selected);
    room.leave(1);
    assert!(room.save_encounter(&staged).await.is_err());
    assert_eq!(db.active_battles().await?, []);
    assert!(room.world.resource::<CombatRoom>().battle(id).is_none());
    db.close().await?;
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn failed_admission_or_ready_never_publishes_and_drain_retains_dirty_positions() -> TestResult
{
    let _clock = hold_clock_for_writer();
    let dir = crate::auth_http::tests::TestDir::create()?;
    let db = dir.db()?;
    let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
    let mut reader = guest(&mut room, 1, ClassId::AEGISWARDEN).await;
    let hero = CharId(1);
    dir.fail_inserts("battle_drop_plans")?;
    send(&mut room, 1, Intent::ChallengeMob(0)).await;
    assert!(matches!(reader.try_recv(), Ok(Reply::Rejected { .. })));
    assert_eq!(db.active_battles().await?, []);
    assert!(room.world.resource::<CombatRoom>().battle(hero).is_none());
    assert!(!room.world.resource::<CombatRoom>().mobs()[0].in_combat);
    dir.restore_writes()?;
    send(&mut room, 1, Intent::ChallengeMob(0)).await;
    let placement = update(&mut reader);
    assert_eq!(placement.phase, BattlePhase::Placement);
    let committed = db.active_battles().await?;
    assert_eq!(committed.len(), 1);
    dir.fail_inserts("active_battle_seats")?;
    send(&mut room, 1, Intent::CombatReady).await;
    assert!(matches!(reader.try_recv(), Ok(Reply::Rejected { .. })));
    let active = room
        .world
        .resource::<CombatRoom>()
        .battle(hero)
        .ok_or("lost placement")?;
    assert_eq!(active.phase(), BattlePhase::Placement);
    assert_eq!(db.active_battles().await?, committed);
    assert!(room.flush_battles(true).await.is_err());
    dir.restore_writes()?;
    send(&mut room, 1, Intent::CombatReady).await;
    assert_eq!(update(&mut reader).phase, BattlePhase::Active);
    let pose = sim_core::player_state(&mut room.world, hero).ok_or("lost hero")?;
    dir.fail_inserts("character_positions")?;
    assert_eq!(room.drain().await, Err("positions_not_committed"));
    assert_eq!(room.sessions.len(), 0);
    assert_ne!(db.active_battles().await?, committed);
    dir.restore_writes()?;
    room.flush_positions().await;
    let saved = db
        .position(AccountId(1), hero)
        .await?
        .ok_or("no position")?;
    assert_eq!((saved.space, saved.pos), (pose.space, pose.pos));
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn invalid_schema_mismatched_seats_and_orphan_drop_terms_block_recovery() -> TestResult {
    let db = server_db::DbReactor::in_memory()?;
    let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
    let mut reader = guest(&mut room, 1, ClassId::AEGISWARDEN).await;
    send(&mut room, 1, Intent::ChallengeMob(0)).await;
    let placement = update(&mut reader);
    let (row, _) = db.active_battles().await?.pop().ok_or("no checkpoint")?;
    let (a, c) = db.create_guest(2, "Sage".into(), [0; 12], None).await?;
    drop(room);
    for case in 0..5 {
        let mut bad = row.clone();
        let mut checkpoint: serde_json::Value = serde_json::from_str(&bad.checkpoint)?;
        match case {
            0 => checkpoint[0] = 77.into(),
            1 => checkpoint[1]["battle"]["battle_id"] = 88.into(),
            2 => bad.seats = vec![(c, a)],
            3 => checkpoint[1]["battle"]["rules"]["version"] = 53.into(),
            _ => checkpoint = serde_json::Value::Null,
        }
        bad.checkpoint = serde_json::to_string(&checkpoint)?;
        db.checkpoint_battles(vec![bad], vec![]).await?;
        let mut fresh = FreeWorldActor::new(Accounts::new(db.clone()));
        assert!(fresh.recover_battles().await.is_err());
        assert_eq!(fresh.world.resource::<CombatRoom>().battles().count(), 0);
    }
    db.checkpoint_battles(vec![row.clone()], vec![row.key])
        .await?;
    let mut fresh = FreeWorldActor::new(Accounts::new(db.clone()));
    assert_eq!(fresh.recover_battles().await, Err("combat_unavailable"));
    assert_eq!(fresh.world.resource::<CombatRoom>().battles().count(), 0);
    db.checkpoint_battles(vec![], vec![row.key]).await?;
    let content = fresh.accounts.content.current();
    db.admit_battle(
        row,
        server_db::DropTerms {
            mob: 0,
            version: content.rules.version(),
            digest: content.rules.digest(),
            rates: content.rates,
        },
    )
    .await?;
    fresh.recover_battles().await?;
    assert_eq!(rejoin(&mut fresh, AccountId(1)).await.2, Some(placement));
    db.close().await?;
    Ok(())
}

pub(super) async fn rejoin(
    room: &mut FreeWorldActor,
    owner: AccountId,
) -> (Reader, WorldPeerState, Option<BattleSnapshot>) {
    let (out, mut reader) = crate::delivery::channel(64);
    room.connect(5, out, Some(owner));
    send(
        room,
        5,
        Intent::Join {
            name: "Rejoin".into(),
            class: ClassId::AEGISWARDEN,
            appearance: [0; 12],
            equipment: None,
            locale: Locale::En,
        },
    )
    .await;
    let Reply::Welcome {
        players, battle, ..
    } = reader.try_recv().unwrap()
    else {
        panic!("no welcome")
    };
    (reader, players[0].clone(), battle)
}

#[tokio::test]
async fn exact_pose_survives_disconnect_and_room_replacement() {
    let db = server_db::DbReactor::in_memory().unwrap();
    let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
    let _reader = guest(&mut room, 1, ClassId::GALEBLADE).await;
    let pos = room.world.resource::<CombatRoom>().mobs()[2].pos;
    let yaw = 1571;
    let expected =
        sim_core::restore_position(&mut room.world, CharId(1), SpaceId::Exterior, pos, yaw, 3)
            .unwrap();
    room.leave(1);
    room.flush_positions().await;
    drop(room);
    let mut fresh = FreeWorldActor::new(Accounts::new(db));
    let (_, actual, battle) = rejoin(&mut fresh, AccountId(1)).await;
    assert_eq!(
        (actual.space, actual.pos, actual.yaw_mrad),
        (expected.space, pos, yaw)
    );
    assert_eq!(actual.attuned_mask, 3);
    assert!(battle.is_none());
}

#[tokio::test(start_paused = true)]
async fn four_seats_recover_exact_live_turn_then_pass_only_the_offline_hero() {
    let _clock = hold_clock_for_writer();
    let mut room = FreeWorldActor::new(Accounts::new(server_db::DbReactor::in_memory().unwrap()));
    let mut readers = vec![];
    for socket in 1..=4 {
        readers.push(guest(&mut room, socket, ClassId::RIFTWEAVER).await);
        send(
            &mut room,
            socket,
            if socket == 1 {
                Intent::ChallengeMob(0)
            } else {
                Intent::JoinBattle(0)
            },
        )
        .await;
        for r in &mut readers {
            update(r);
        }
    }
    for socket in 1..=4 {
        send(&mut room, socket, Intent::CombatReady).await;
        for r in &mut readers {
            assert_eq!(update(r).ready_mask, (1 << socket) - 1);
        }
    }
    // Every reservation draws its own arena, so ask it for a legal step.
    let battle = room.world.resource::<CombatRoom>().battle(CharId(1));
    let moves = sim_core::BattlePreview::for_view(battle.unwrap(), None);
    let (gx, gz) = (0..169)
        .map(|n| CellCoord::new(n % 13, n / 13))
        .find(|&p| moves.mark(p) == sim_core::TileMark::MoveReachable)
        .map(coords)
        .unwrap();
    send(&mut room, 1, Intent::CombatMove { gx, gz }).await;
    let mut frame = update(&mut readers[0]);
    frame.events.clear();
    assert_eq!(frame.phase, BattlePhase::Active);
    assert_eq!(frame.timeline, [0, 4, 1, 5, 2, 6, 3]);
    room.leave(1);
    let (_reader, _, resumed) = rejoin(&mut room, AccountId(1)).await;
    assert_eq!(resumed, Some(frame.clone()));
    assert_eq!(
        room.world
            .query::<(&ActorIdentity, &CombatLease)>()
            .iter(&room.world)
            .find(|(a, _)| a.char_id == CharId(1))
            .unwrap()
            .1
            .battle_id,
        Some(frame.battle_id)
    );
    room.leave(5);
    step_free_world(&mut room.world, 20000);
    room.expire_turns().await;
    let (_, _, resumed) = rejoin(&mut room, AccountId(1)).await;
    let b = resumed.unwrap();
    assert_eq!(b.active_unit, 1);
    assert!(!b.hero_turn);
    assert_eq!(b.turn, 1);
}

#[tokio::test]
async fn six_orders_match_authoritative_sheet_lock_and_dodge() {
    for class in ClassId::PLAYABLE {
        let mut room =
            FreeWorldActor::new(Accounts::new(server_db::DbReactor::in_memory().unwrap()));
        let mut reader = guest(&mut room, 1, class).await;
        send(&mut room, 1, Intent::ChallengeMob(0)).await;
        let u = update(&mut reader).units[0];
        let s = room
            .accounts
            .db
            .character_sheet(AccountId(1), CharId(1))
            .await
            .unwrap()
            .stats;
        assert_eq!(u.class, Some(class));
        assert_eq!((u.lock, u.dodge), (s.lock, s.dodge));
    }
}

#[tokio::test]
async fn campaign_crossings_require_the_chronicle_and_persist_the_landing() {
    let db = server_db::DbReactor::in_memory().unwrap();
    let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
    let (a, c) = db
        .create_guest(1, "Mira".into(), [0; 12], Some([0; 4]))
        .await
        .unwrap();
    let (mut reader, _, _) = rejoin(&mut room, a).await;
    let jetty = sim_core::dawnbreak_map::JETTY;
    sim_core::restore_position(&mut room.world, c, SpaceId::Dawnbreak, jetty, 0, 1).unwrap();
    let board = Intent::TravelDawnbreak { to_mainland: true };
    send(&mut room, 5, board.clone()).await;
    assert!(
        matches!(reader.try_recv(),Ok(Reply::Rejected{reason,..}) if reason=="quest_objective")
    );
    db.record_milestone(a, c, "quest_done:Q0.4".into(), 1)
        .await
        .unwrap();
    send(&mut room, 5, board).await;
    room.flush_positions().await;
    let pose = db.position(a, c).await.unwrap().unwrap();
    assert_eq!(pose.space, SpaceId::Exterior);
    assert_eq!(pose.pos, sim_core::SPAWN_POS);
    sim_core::restore_position(&mut room.world, c, pose.space, pose.pos, 0, 7).unwrap();
    let warp = Intent::WarpWaystone(kernel::RegionId::Solmere);
    send(&mut room, 5, warp.clone()).await;
    assert!(
        matches!(reader.try_recv(),Ok(Reply::Rejected{reason,..}) if reason=="waystone_locked")
    );
    db.record_milestone(a, c, "quest_done:Q1.3".into(), 1)
        .await
        .unwrap();
    send(&mut room, 5, warp).await;
    room.flush_positions().await;
    let moved = db.position(a, c).await.unwrap().unwrap();
    assert_eq!(
        sim_core::FreeWorldMap::region_at_mm(moved.pos.x_mm, moved.pos.z_mm),
        kernel::RegionId::Solmere
    );
}
