//! A wipe and a rest both change the durable state of the same paid visit.
use super::*;

const KEY: &str = "key_bell_belfry";
const TONIC: &str = "tonic_sundew";
const GATE: WorldPos = sim_core::BELFRY_GATE_POS;

#[tokio::test(start_paused = true)]
async fn reconnect_cannot_assert_a_journey_or_a_workshop_lesson_without_evidence() -> Result {
    let _clock = hold_clock_for_writer();
    let mut j = Journey::start().await?;
    let db = j.room.accounts.db.clone();
    let before = db.character_sheet(OWNER, HERO).await?;
    assert_eq!(j.room.story_step(1, HERO, 0).await, Err("bad_frame"));
    j.place(sim_core::SHRINE_SPAWN_POS, SpaceId::ShrineInterior);
    assert_eq!(j.room.story_step(1, HERO, 1).await, Err("travel_too_far"));
    let (x_mm, z_mm) = sim_core::continent_map::story::SPAN_NORTH;
    let y_mm = sim_core::FreeWorldMap::sample_height_mm(SpaceId::Exterior, x_mm, z_mm);
    j.place(WorldPos { x_mm, y_mm, z_mm }, SpaceId::Exterior);
    assert_eq!(j.room.story_step(1, HERO, 12).await, Err("quest_objective"));
    let stand = sim_core::zone_descriptor(SpaceId::Dawnbreak).workshops[0];
    j.place(stand.pos, SpaceId::Dawnbreak);
    assert_eq!(
        j.room.workshop(Some(OWNER), HERO, 0).await,
        Err("item_not_owned")
    );
    for (mob, key) in [
        (17, "dawnbreak_meadow_practice"),
        (18, "dawnbreak_bridge_practice"),
        (sim_core::SILENT_CRYPT, "dawnbreak_crypt_clear"),
    ] {
        assert_eq!(crate::world_room::sanctuary::credit_key(mob), Some(key));
    }
    let body = json!({"char_id":1,"quest_id":"Q3.1","answer":"knock"});
    request(&j.app, COMPLETE, &j.headers, &body, 409).await?;
    assert_eq!(db.character_sheet(OWNER, HERO).await?, before);
    j.room.drain().await?;
    db.close().await?;
    Ok(())
}

fn floor(reader: &mut Reader) -> Result<sim_core::RoomView> {
    let Reply::Dungeon(Some(view)) = reader.try_recv()? else {
        return Err("missing room".into());
    };
    Ok(view)
}

async fn admit() -> Result<(Journey, sim_core::RoomView)> {
    let mut j = Journey::start().await?;
    let db = j.room.accounts.db.clone();
    lobby::gate_access(&db, 1, 2).await?;
    db.story_action(OWNER, HERO, |hero| {
        hero.inventory.insert(TONIC.into(), 2);
        Ok(())
    })
    .await?;
    j.place(GATE, SpaceId::Exterior);
    send(
        &mut j.room,
        1,
        Intent::Descend {
            mob: sim_core::BELFRY_DUNGEON,
            tier: 1,
        },
    )
    .await;
    assert_eq!(update(&mut j.reader).resonance_tier, 1);
    // Admission on a stale gate position must roll back before spending a key.
    j.place(sim_core::SPAWN_POS, SpaceId::Exterior);
    send(&mut j.room, 1, Intent::CombatReady).await;
    assert!(matches!(j.reader.try_recv()?,Reply::Rejected{reason,..} if reason=="combat_too_far"));
    assert_eq!(db.character_sheet(OWNER, HERO).await?.inventory[KEY], 2);
    j.place(GATE, SpaceId::Exterior);
    send(&mut j.room, 1, Intent::CombatReady).await;
    let v = floor(&mut j.reader)?;
    assert_eq!(db.character_sheet(OWNER, HERO).await?.inventory[KEY], 1);
    Ok((j, v))
}

async fn reopen(j: &mut Journey) -> Result<sim_core::RoomView> {
    let db = j.room.accounts.db.clone();
    j.room.drain().await?;
    j.room = FreeWorldActor::new(Accounts::new(db));
    j.room.recover_battles().await?;
    j.reader = connect(&mut j.room).await;
    floor(&mut j.reader)
}

async fn finish_room(
    j: &mut Journey,
    v: sim_core::RoomView,
    win: bool,
) -> Result<sim_core::RoomView> {
    j.engage(v).await?;
    update(&mut j.reader);
    send(&mut j.room, 1, Intent::CombatReady).await;
    // Spend one exposed turn before attacking so the real rest path has
    // missing HP. Defeat uses the same server AI with an idle hero.
    update(&mut j.reader);
    send(&mut j.room, 1, Intent::CombatEndTurn).await;
    for _ in 0..100 {
        match j.reader.try_recv()? {
            Reply::Dungeon(Some(view)) => return Ok(view),
            Reply::BattleUpdate(Some(frame)) => {
                let next = if win {
                    walk::turn(&frame)?
                } else {
                    Intent::CombatEndTurn
                };
                send(&mut j.room, 1, next).await;
            }
            other => return Err(format!("unexpected encounter event {other:?}").into()),
        }
    }
    Err("room did not resolve".into())
}

#[tokio::test(start_paused = true)]
async fn defeated_party_returns_to_the_same_paid_room_after_drain() -> Result {
    let _clock = hold_clock_for_writer();
    let (mut j, v) = Box::pin(admit()).await?;
    let run = v.run;
    let retry = finish_room(&mut j, v, false).await?;
    assert_eq!((retry.run, retry.flags & 7), (run, 1));
    let view = reopen(&mut j).await?;
    assert_eq!(view, retry);
    let b = j
        .room
        .world
        .resource::<CombatRoom>()
        .battle(HERO)
        .ok_or("lost seat")?;
    assert_eq!((b.dungeon().attempt, b.dungeon().run), (2, run));
    let db = j.room.accounts.db.clone();
    assert_eq!(db.character_sheet(OWNER, HERO).await?.inventory[KEY], 1);
    assert!(db.last_chest(OWNER, HERO).await?.is_none());
    j.engage(view).await?;
    assert_eq!(update(&mut j.reader).dungeon_room, 1);
    j.room.drain().await?;
    db.close().await?;
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn resting_consumes_one_tonic_and_preserves_its_mask_after_drain() -> Result {
    let _clock = hold_clock_for_writer();
    let (mut j, v) = Box::pin(admit()).await?;
    let clear = finish_room(&mut j, v, true).await?;
    assert_eq!(clear.flags & 7, 5);
    let (_, _, hp, max) = clear.players[0];
    assert!(hp < max);
    send(&mut j.room, 1, Intent::UseTonic(1)).await;
    let healed = floor(&mut j.reader)?;
    assert_eq!(healed.players[0].2, (hp + 36).min(max));
    assert_eq!(healed.revision, clear.revision + 1);
    let saved = reopen(&mut j).await?;
    assert_eq!(healed, saved);
    send(&mut j.room, 1, Intent::UseTonic(1)).await;
    assert!(matches!(j.reader.try_recv()?, Reply::Rejected { .. }));
    let db = j.room.accounts.db.clone();
    let inventory = db.character_sheet(OWNER, HERO).await?.inventory;
    assert_eq!((inventory[KEY], inventory[TONIC]), (1, 1));
    assert_eq!(
        db.saved_descent(OWNER, HERO)
            .await?
            .ok_or("lost save")?
            .revision,
        saved.revision
    );
    j.room.drain().await?;
    db.close().await?;
    Ok(())
}
