use super::*;
use proto::{Access, Deployment, TacticalIntent as Cmd};

fn engage(reservation: u64, generation: u32, revision: u32) -> Intent {
    Intent::Tactics(Cmd::Engage {
        mob: 0,
        generation,
        reservation,
        revision,
    })
}

#[tokio::test]
async fn stale_generation_consent_and_invite_rejections_are_side_effect_free() {
    let mut room = FreeWorldActor::new(Accounts::new(server_db::DbReactor::in_memory().unwrap()));
    let mut host = guest(&mut room, 1, ClassId::RIFTWEAVER).await;
    let mut guest = guest(&mut room, 2, ClassId::GALEBLADE).await;
    send(&mut room, 1, engage(0, 1, 0)).await;
    assert!(matches!(host.try_recv(), Ok(Reply::Rejected { .. })));
    send(&mut room, 1, engage(0, 0, 0)).await;
    let b = update(&mut host);
    let key = b.battle_id;
    send(
        &mut room,
        1,
        Intent::Tactics(Cmd::Policy(key, Access::Invite, false)),
    )
    .await;
    assert_eq!(update(&mut host).access, 2);
    send(&mut room, 2, engage(key.0, 0, 0)).await;
    assert!(matches!(guest.try_recv(), Ok(Reply::Rejected { .. })));
    send(&mut room, 1, Intent::Tactics(Cmd::Invite(key, CharId(2)))).await;
    update(&mut host);
    send(&mut room, 2, engage(key.0, 0, 0)).await;
    let joined = update(&mut host);
    assert_eq!(update(&mut guest).revision, joined.revision);
    assert_ne!(joined.revision, b.revision);
    let ready = Intent::Tactics(Cmd::Deploy(key, b.revision, Deployment::Ready));
    send(&mut room, 1, ready).await;
    assert!(matches!(host.try_recv(), Ok(Reply::Rejected { .. })));
    send(
        &mut room,
        2,
        Intent::Tactics(Cmd::Policy(key, Access::Open, true)),
    )
    .await;
    assert!(matches!(guest.try_recv(), Ok(Reply::Rejected { .. })));
    send(&mut room, 1, Intent::CombatRetreat).await;
    assert_eq!(update(&mut guest).ready_mask, 0);
    send(
        &mut room,
        2,
        Intent::Tactics(Cmd::Policy(key, Access::Closed, false)),
    )
    .await;
    let new_host = update(&mut guest);
    assert_eq!(new_host.access, 3);
    assert_eq!(new_host.units[0].actor_id, joined.units[1].actor_id);
    assert!(!room.world.resource::<CombatRoom>().mobs()[0].joinable);
}

#[tokio::test]
async fn watcher_sees_only_a_delayed_round_until_revoked_and_companion_has_no_receipt_seat() {
    let mut room = FreeWorldActor::new(Accounts::new(server_db::DbReactor::in_memory().unwrap()));
    let mut host = guest(&mut room, 1, ClassId::RIFTWEAVER).await;
    let mut watcher = guest(&mut room, 2, ClassId::GALEBLADE).await;
    send(&mut room, 1, engage(0, 0, 0)).await;
    let key = update(&mut host).battle_id;
    let watch = Intent::Tactics(Cmd::Watch(Some((0, key))));
    send(&mut room, 2, watch.clone()).await;
    assert!(matches!(watcher.try_recv(), Ok(Reply::Rejected { .. })));
    send(
        &mut room,
        1,
        Intent::Tactics(Cmd::Policy(key, Access::Open, true)),
    )
    .await;
    update(&mut host);
    send(&mut room, 2, watch).await;
    assert_eq!(watcher.try_recv(), Ok(Reply::WatchUpdate(None)));
    send(
        &mut room,
        1,
        Intent::Tactics(Cmd::Companion(key, Some(ClassId::RIFTWEAVER))),
    )
    .await;
    let b = update(&mut host);
    assert_eq!(b.ready_mask, 2);
    assert!(b.units[1].owner.is_none());
    send(&mut room, 1, Intent::CombatReady).await;
    let first = update(&mut host);
    assert_eq!(first.turn, 1);
    assert!(watcher.try_recv().is_err());
    send(&mut room, 2, Intent::CombatEndTurn).await;
    assert!(matches!(watcher.try_recv(), Ok(Reply::Rejected { .. })));
    send(&mut room, 1, Intent::CombatEndTurn).await;
    assert_eq!(update(&mut host).turn, 2);
    let Ok(Reply::WatchUpdate(Some(public))) = watcher.try_recv() else {
        panic!("missing delayed round")
    };
    assert_eq!(public.turn, 1);
    assert_eq!(public.actors[1].3, first.units[1].pos);
    let b = room
        .world
        .resource::<CombatRoom>()
        .battle(CharId(1))
        .unwrap();
    assert_eq!(b.participants().collect::<Vec<_>>(), [CharId(1)]);
    send(
        &mut room,
        1,
        Intent::Tactics(Cmd::Policy(key, Access::Open, false)),
    )
    .await;
    assert_eq!(watcher.try_recv(), Ok(Reply::WatchUpdate(None)));
    send(&mut room, 1, Intent::CombatEndTurn).await;
    assert!(watcher.try_recv().is_err());
}

#[tokio::test]
async fn maximum_combat_event_batch_fits_one_frame_and_invalid_boards_fail_closed() {
    let mut room = FreeWorldActor::new(Accounts::new(server_db::DbReactor::in_memory().unwrap()));
    let mut readers = vec![];
    for socket in 1..=4 {
        readers.push(guest(&mut room, socket, ClassId::RIFTWEAVER).await);
        let pos = room.world.resource::<CombatRoom>().mobs()[4].pos;
        sim_core::restore_position(
            &mut room.world,
            CharId(socket),
            SpaceId::Exterior,
            pos,
            0,
            1,
        )
        .unwrap();
        send(
            &mut room,
            socket,
            if socket == 1 {
                Intent::ChallengeMob(4)
            } else {
                Intent::JoinBattle(4)
            },
        )
        .await;
        for r in &mut readers {
            update(r);
        }
    }
    let b = room
        .world
        .resource::<CombatRoom>()
        .battle(CharId(1))
        .unwrap();
    let mut frame = BattleSnapshot::from(b);
    assert_eq!(frame.units.len(), 8);
    frame.events = vec![
        proto::CombatLogEvent::Damaged {
            unit: 7,
            amount: u32::MAX,
            backstab: false,
            flank: true
        };
        256
    ];
    frame.outcome = Some(proto::BattleReward {
        xp_gained: u32::MAX,
        kamas_gained: u64::MAX,
        region_seal: kernel::RegionId::Aethelwood,
        progression: proto::ProgressionSnapshot {
            level: u16::MAX,
            xp: u32::MAX,
            kamas: u64::MAX,
            seals: [u16::MAX; 3],
        },
    });
    // A generated arena and a full shared clock fit beside every event.
    assert!(frame.board_id.0 > 7);
    frame.turn_ticks = 450;
    let encode = |b| encode_world_server(&Reply::BattleUpdate(Some(b)));
    let bytes = encode(frame.clone()).unwrap();
    assert!(bytes.len() <= 4096);
    assert_eq!(
        proto::decode_world_server(&bytes).unwrap(),
        Reply::BattleUpdate(Some(frame.clone()))
    );
    frame.events.push(proto::CombatLogEvent::Defeated(7));
    assert!(encode(frame.clone()).is_err());
    assert_eq!(
        super::super::combat::check_turn(frame.clone()),
        Err("combat_unavailable")
    );
    frame.events.clear();
    frame.walkable_mask[4] |= 1 << 13;
    assert!(encode(frame.clone()).is_err());
    frame.walkable_mask[4] &= 8191;
    let pads = frame.placement_slots;
    frame.placement_slots[1] = pads[0];
    assert!(encode(frame.clone()).is_err());
    frame.placement_slots = pads;
    assert!(encode(frame.clone()).is_ok());
    frame.units[0].pos = frame.units[1].pos;
    assert!(encode(frame).is_err());
}

#[tokio::test(start_paused = true)]
async fn stamped_deployment_and_realm_guards_survive_the_commit_boundary()
-> Result<(), Box<dyn std::error::Error>> {
    let _clock = hold_clock_for_writer();
    let db = server_db::DbReactor::in_memory()?;
    let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
    let mut host = guest(&mut room, 1, ClassId::RIFTWEAVER).await;
    let mut ally = guest(&mut room, 2, ClassId::GALEBLADE).await;
    send(&mut room, 1, Intent::ChallengeMob(0)).await;
    let key = update(&mut host).battle_id;
    let realm = room.sessions[&2].realm_id;
    room.sessions.get_mut(&2).ok_or("ally")?.realm_id = "other";
    send(&mut room, 2, Intent::JoinBattle(0)).await;
    assert!(matches!(ally.try_recv(), Ok(Reply::Rejected { .. })));
    room.sessions.get_mut(&2).ok_or("ally")?.realm_id = realm;
    send(&mut room, 2, Intent::JoinBattle(0)).await;
    let joined = update(&mut host);
    update(&mut ally);
    let deploy = |op| Intent::Tactics(Cmd::Deploy(key, joined.revision, op));
    for (op, mask) in [(Deployment::Ready, 1), (Deployment::Unready, 0)] {
        send(&mut room, 1, deploy(op)).await;
        assert_eq!(update(&mut host).ready_mask, mask);
        assert_eq!(update(&mut ally).ready_mask, mask);
    }
    let tile = joined
        .placement_slots
        .into_iter()
        .find(|pos| joined.units.iter().all(|u| u.pos != *pos))
        .ok_or("no blue pad")?;
    send(&mut room, 1, deploy(Deployment::Place(tile))).await;
    assert_eq!(update(&mut host).units[0].pos, tile);
    assert_eq!(update(&mut ally).units[0].pos, tile);
    let durable = db.active_battles().await?;
    for action in [
        Cmd::Watch(Some((0, key))),
        Cmd::StrikeBell(key, 0, 0),
        Cmd::LootTrack(key, true),
        Cmd::Deploy(key, joined.revision, Deployment::Place(tile)),
    ] {
        send(&mut room, 1, Intent::Tactics(action)).await;
        assert!(matches!(host.try_recv(), Ok(Reply::Rejected { .. })));
        assert!(ally.try_recv().is_err());
    }
    assert_eq!(db.active_battles().await?, durable);
    room.drain().await?;
    let mut fresh = FreeWorldActor::new(Accounts::new(db.clone()));
    fresh.recover_battles().await?;
    let b = fresh
        .world
        .resource::<CombatRoom>()
        .battle(CharId(1))
        .ok_or("lost party")?;
    assert_eq!(b.units()[0].pos, tile);
    assert_eq!(b.participants().count(), 2);
    db.close().await?;
    Ok(())
}

pub(super) async fn gate_access(
    db: &server_db::DbReactor,
    id: u64,
    keys: u32,
) -> Result<(), StoreError> {
    db.story_action(AccountId(id), CharId(id), move |h| {
        h.level = 9;
        for flag in [
            "quest_done:Q1.3",
            "quest_done:Q2.2",
            "quest_done:Q2.4",
            "belfry_cleared",
            "quest_done:Q3.1",
        ] {
            h.milestones.insert(flag.into(), 1);
        }
        if keys > 0 {
            h.inventory.insert("key_bell_belfry".into(), keys);
        }
        Ok(())
    })
    .await?;
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn both_dungeon_seats_and_drop_terms_transfer_only_after_final_readiness()
-> Result<(), Box<dyn std::error::Error>> {
    let _clock = hold_clock_for_writer();
    let db = server_db::DbReactor::in_memory()?;
    let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
    let mut host = guest(&mut room, 1, ClassId::RIFTWEAVER).await;
    let mut ally = guest(&mut room, 2, ClassId::GALEBLADE).await;
    for id in 1..=2 {
        gate_access(&db, id, u32::from(id == 1)).await?;
        sim_core::restore_position(
            &mut room.world,
            CharId(id),
            SpaceId::Exterior,
            sim_core::BELFRY_GATE_POS,
            0,
            3,
        )
        .ok_or("restore at belfry gate")?;
    }
    send(&mut room, 2, Intent::JoinDungeon(CharId(99))).await;
    assert!(matches!(ally.try_recv(), Ok(Reply::Rejected { .. })));
    send(
        &mut room,
        1,
        Intent::Descend {
            mob: sim_core::BELFRY_DUNGEON,
            tier: 1,
        },
    )
    .await;
    let key = update(&mut host).battle_id;
    send(&mut room, 2, Intent::JoinDungeon(CharId(1))).await;
    assert!(matches!(ally.try_recv(), Ok(Reply::Rejected{reason,..}) if reason=="item_not_owned"));
    gate_access(&db, 2, 1).await?;
    send(&mut room, 2, Intent::JoinDungeon(CharId(1))).await;
    update(&mut host);
    update(&mut ally);
    send(&mut room, 1, Intent::Tactics(Cmd::LootTrack(key, true))).await;
    update(&mut host);
    update(&mut ally);
    send(&mut room, 1, Intent::CombatReady).await;
    assert_eq!(update(&mut host).ready_mask, 1);
    assert_eq!(update(&mut ally).ready_mask, 1);
    let (row, _) = db.active_battles().await?.pop().ok_or("unpaid placement")?;
    let terms = db.battle_terms(row.key).await?.ok_or("no terms")?;
    assert_eq!(row.seats.len(), 2);
    assert_eq!(
        db.character_sheet(AccountId(1), CharId(1)).await?.inventory["key_bell_belfry"],
        1
    );
    send(&mut room, 2, Intent::CombatReady).await;
    for reader in [&mut host, &mut ally] {
        assert!(matches!(reader.try_recv(), Ok(Reply::Dungeon(Some(_)))));
    }
    assert_eq!(db.active_battles().await?, []);
    let run = room
        .world
        .resource::<CombatRoom>()
        .battle(CharId(1))
        .ok_or("no run")?
        .dungeon()
        .run;
    assert_eq!(db.dungeon_terms(run).await?, Some(terms));
    for id in 1..=2 {
        let sheet = db.character_sheet(AccountId(id), CharId(id)).await?;
        assert_eq!(
            sheet
                .inventory
                .get("key_bell_belfry")
                .copied()
                .unwrap_or_default(),
            0
        );
        assert!(
            db.active_dungeon(AccountId(id), CharId(id))
                .await?
                .is_some()
        );
    }
    room.drain().await?;
    db.close().await?;
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn json_checkpoints_keep_the_seed_and_accept_saves_without_one()
-> Result<(), Box<dyn std::error::Error>> {
    use sim_core::EncounterCheckpoint;
    let mut room = FreeWorldActor::new(Accounts::new(server_db::DbReactor::in_memory()?));
    let mut host = guest(&mut room, 1, ClassId::AEGISWARDEN).await;
    send(&mut room, 1, Intent::ChallengeMob(0)).await;
    update(&mut host);
    let b = room
        .world
        .resource::<CombatRoom>()
        .battle(CharId(1))
        .ok_or("battle")?;
    let saved = serde_json::to_string(&EncounterCheckpoint::capture(&room.world, b))?;
    let mut fresh = sim_core::spawn_valdoria_world();
    serde_json::from_str::<EncounterCheckpoint>(&saved)?.restore(&mut fresh)?;
    assert_eq!(
        fresh.resource::<CombatRoom>().battle(CharId(1)),
        Some(b),
        "the 64-bit seed survives JSON"
    );

    let mut data: serde_json::Value = serde_json::from_str(&saved)?;
    let arena = data["battle"]["arena"].as_object_mut().ok_or("arena")?;
    let genesis = arena.remove("genesis").ok_or("missing seed")?;
    assert_eq!(genesis["version"], 1);
    // Saves from protocol 13 have no such field. It must still decode, and the
    // room must then refuse generated terrain that has lost its seed.
    let old: EncounterCheckpoint = serde_json::from_value(data)?;
    let mut fresh = sim_core::spawn_valdoria_world();
    assert_eq!(old.restore(&mut fresh), Err("combat_unavailable"));
    Ok(())
}
