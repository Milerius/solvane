//! Riding through the actor: slot 11, the toggle, forced dismounts and peers.
use super::{persistence::rejoin, *};
use kernel::mount::{Mount, Ride};
use server_db::{DbReactor, EquipmentOrder};
use sim_core::player_state;

type Test<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

async fn saddle(room: &mut FreeWorldActor, id: u64, mount: Option<Mount>) -> Test {
    let order = EquipmentOrder {
        slot: 11,
        key: mount.map(|m| m.key().into()),
        expected: None,
        request: None,
        preview: false,
    };
    room.edit_build(AccountId(id), 0, CharId(id), BuildEdit::Equip(order))
        .await?;
    Ok(())
}

fn ride(room: &mut FreeWorldActor, id: u64) -> Test<Ride> {
    Ok(player_state(&mut room.world, CharId(id))
        .ok_or("hero")?
        .ride)
}

fn denied(reader: &mut Reader) -> Test<String> {
    while let Ok(reply) = reader.try_recv() {
        if let Reply::Rejected { reason, .. } = reply {
            return Ok(reason);
        }
    }
    Err("no rejection".into())
}

// Replay what the socket would carry, including both postcard codecs.
fn peers(reader: &mut Reader) -> Test<Vec<WorldPeerState>> {
    let mut last = None;
    while let Ok(reply) = reader.try_recv() {
        if matches!(reply, Reply::Snapshot { .. }) {
            last = Some(encode_world_server(&reply)?);
        }
    }
    let Reply::Snapshot { players, .. } = proto::decode_world_server(&last.ok_or("no snapshot")?)?
    else {
        return Err("wrong frame".into());
    };
    Ok(players)
}

#[tokio::test(start_paused = true)]
async fn toggle_needs_slot_eleven_and_neighbors_see_the_live_mount() -> Test {
    let db = DbReactor::in_memory()?;
    let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
    let mut rider = guest(&mut room, 1, ClassId::GALEBLADE).await;
    let mut watcher = guest(&mut room, 2, ClassId::RIFTWEAVER).await;
    send(&mut room, 1, Intent::ToggleMount).await;
    assert_eq!(denied(&mut rider)?, "mount_unequipped");
    assert_eq!(ride(&mut room, 1)?, Ride::default());
    db.unlock_mounts(AccountId(1), CharId(1)).await?;
    for mount in Mount::ALL {
        saddle(&mut room, 1, Some(mount)).await?;
        assert_eq!(ride(&mut room, 1)?.mount, Some(mount));
        if !ride(&mut room, 1)?.mounted {
            send(&mut room, 1, Intent::ToggleMount).await;
        }
        tokio::time::advance(Duration::from_millis(100)).await;
        room.tick(None);
        let seen = peers(&mut watcher)?;
        let peer = seen.iter().find(|p| p.char_id == CharId(1)).ok_or("aoi")?;
        assert_eq!(peer.ride.active(), Some(mount));
        let own = seen.iter().find(|p| p.char_id == CharId(2)).ok_or("own")?;
        assert_eq!(own.ride, Ride::default());
    }
    // An empty slot cannot leave a rider in the air.
    saddle(&mut room, 1, None).await?;
    assert_eq!(ride(&mut room, 1)?, Ride::default());
    db.close().await?;
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn mounted_speed_is_server_owned_and_never_flags_an_honest_rider() -> Test {
    let db = DbReactor::in_memory()?;
    let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
    let _reader = guest(&mut room, 1, ClassId::GALEBLADE).await;
    saddle(&mut room, 1, Some(Mount::SunStrider)).await?;
    for (mounted, expected) in [(false, 440), (true, 616)] {
        if mounted {
            send(&mut room, 1, Intent::ToggleMount).await;
        }
        sim_core::restore_position(
            &mut room.world,
            CharId(1),
            SpaceId::Exterior,
            sim_core::SPAWN_POS,
            0,
            1,
        )
        .ok_or("spawn")?;
        let from = player_state(&mut room.world, CharId(1)).ok_or("hero")?.pos;
        // The largest steering vector the wire can carry is still a direction.
        send(
            &mut room,
            1,
            Intent::Steer {
                dir_x: 0,
                dir_z: 127,
            },
        )
        .await;
        room.tick(None);
        let to = player_state(&mut room.world, CharId(1)).ok_or("hero")?.pos;
        assert_eq!(to.z_mm - from.z_mm, expected);
        assert_eq!(room.accounts.runtime.antibot.highest(), 0);
    }
    db.close().await?;
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn combat_and_dungeon_admission_dismount_and_lock_the_saddle() -> Test {
    for dungeon in [false, true] {
        let db = DbReactor::in_memory()?;
        let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
        let id = 1;
        let mut reader = guest(&mut room, id, ClassId::GALEBLADE).await;
        let hero = CharId(id);
        let start = if dungeon {
            lobby::gate_access(&db, id, 1).await?;
            sim_core::restore_position(
                &mut room.world,
                hero,
                SpaceId::Exterior,
                sim_core::BELFRY_GATE_POS,
                0,
                3,
            )
            .ok_or("gate")?;
            Intent::Descend {
                mob: sim_core::BELFRY_DUNGEON,
                tier: 1,
            }
        } else {
            Intent::ChallengeMob(0)
        };
        saddle(&mut room, id, Some(Mount::SunStrider)).await?;
        send(&mut room, id, Intent::ToggleMount).await;
        assert!(ride(&mut room, id)?.mounted);
        send(&mut room, id, start).await;
        while reader.try_recv().is_ok() {}
        assert!(!ride(&mut room, id)?.mounted);
        send(&mut room, id, Intent::ToggleMount).await;
        assert_eq!(denied(&mut reader)?, "combat_busy");
        if dungeon {
            send(&mut room, id, Intent::CombatReady).await;
            assert!(room.world.resource::<CombatRoom>().battle(hero).is_some());
            send(&mut room, id, Intent::ToggleMount).await;
            denied(&mut reader)?;
            assert!(!ride(&mut room, id)?.mounted);
        }
        db.close().await?;
    }
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn the_shrine_dismounts_and_a_saved_ride_survives_a_new_room() -> Test {
    let db = DbReactor::in_memory()?;
    let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
    let mut reader = guest(&mut room, 1, ClassId::GALEBLADE).await;
    saddle(&mut room, 1, Some(Mount::SunStrider)).await?;
    send(&mut room, 1, Intent::ToggleMount).await;
    room.leave(1);
    room.flush_positions().await;
    drop(room);
    let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
    let (out, mut next) = crate::delivery::channel(32);
    room.connect(1, out, Some(AccountId(1)));
    let join = Intent::Join {
        name: "Mage1".into(),
        class: ClassId::GALEBLADE,
        appearance: kernel::dye_catalog::default_appearance(ClassId::GALEBLADE).to_bytes(),
        equipment: None,
        locale: Locale::En,
    };
    send(&mut room, 1, join).await;
    let Ok(Reply::Welcome { players, .. }) = next.try_recv() else {
        return Err("no welcome".into());
    };
    assert_eq!(players[0].ride.active(), Some(Mount::SunStrider));
    sim_core::restore_position(
        &mut room.world,
        CharId(1),
        SpaceId::Exterior,
        sim_core::SHRINE_ENTRANCE_POS,
        0,
        1,
    )
    .ok_or("doorstep")?;
    assert!(ride(&mut room, 1)?.mounted);
    send(&mut room, 1, Intent::ToggleShrineDoor).await;
    assert!(!ride(&mut room, 1)?.mounted);
    send(&mut room, 1, Intent::ToggleMount).await;
    assert_eq!(denied(&mut next)?, "mount_forbidden");
    assert!(reader.try_recv().is_err());
    db.close().await?;
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn neighbors_see_worn_regalia_at_join_and_after_every_change() -> Test {
    use server_db::PrestigeSlot::{Ornament, Title};
    let db = DbReactor::in_memory()?;
    let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
    let mut watcher = guest(&mut room, 1, ClassId::RIFTWEAVER).await;
    let _dressed = guest(&mut room, 2, ClassId::GALEBLADE).await;
    let (owner, id) = (AccountId(2), CharId(2));
    let mut seen = async |room: &mut FreeWorldActor| -> Test<kernel::regalia::Regalia> {
        tokio::time::advance(Duration::from_millis(100)).await;
        room.tick(None);
        let peers = peers(&mut watcher)?;
        assert!(
            peers
                .iter()
                .all(|p| p.char_id == id || p.regalia.is_empty())
        );
        Ok(peers.iter().find(|p| p.char_id == id).ok_or("aoi")?.regalia)
    };
    assert!(seen(&mut room).await?.is_empty());
    // 135 points open the ladder's first ornament.
    for key in [
        "dawnbreak_crypt_clear",
        "belfry_cleared",
        "quest_done:Q0.5",
        "quest_done:Q3.1",
        "dawnbreak_board_skiff",
        "_success:backstab",
    ] {
        db.record_milestone(owner, id, key.into(), 1).await?;
    }
    db.claim_successes(owner, id, server_db::ClaimOrder::All)
        .await?;
    db.equip_prestige(owner, id, Ornament, Some("second_leaf".into()))
        .await?;
    // Saved, but the room has not been told yet.
    assert!(seen(&mut room).await?.is_empty());
    room.refresh_regalia(AccountId(1), id).await;
    assert!(seen(&mut room).await?.is_empty(), "another account");
    room.refresh_regalia(owner, id).await;
    let framed = seen(&mut room).await?;
    assert_eq!((framed.ornament, framed.title), (1, 0));
    db.equip_prestige(owner, id, Title, Some("skyfarer".into()))
        .await?;
    room.refresh_regalia(owner, id).await;
    let titled = seen(&mut room).await?;
    assert_eq!(titled.ornament, 1);
    assert_ne!(titled.title, 0);
    // A new socket for the same hero starts dressed.
    let (_again, hero, _) = rejoin(&mut room, owner).await;
    assert_eq!(hero.regalia, titled);
    assert_eq!(seen(&mut room).await?, titled);
    db.close().await?;
    Ok(())
}
