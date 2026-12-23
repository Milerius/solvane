//! Recover paid runs through a real WAL reopen, including pre-content saves.
use super::*;
use crate::auth_http::tests::TestDir;
use server_db::{DbReactor, RunEvent};
use sim_core::{ActiveBattle, BELFRY_DUNGEON};
type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

async fn paid(dir: &TestDir) -> Result<serde_json::Value> {
    let db = dir.db()?;
    let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
    let mut reader = guest(&mut room, 1, ClassId::RIFTWEAVER).await;
    lobby::gate_access(&db, 1, 1).await?;
    sim_core::restore_position(
        &mut room.world,
        CharId(1),
        SpaceId::Exterior,
        sim_core::BELFRY_GATE_POS,
        0,
        3,
    )
    .ok_or("restore at belfry gate")?;
    send(
        &mut room,
        1,
        Intent::Descend {
            mob: BELFRY_DUNGEON,
            tier: 1,
        },
    )
    .await;
    update(&mut reader);
    send(&mut room, 1, Intent::CombatReady).await;
    assert!(matches!(reader.try_recv(), Ok(Reply::Dungeon(Some(_)))));
    room.drain().await?;
    let data = db
        .active_dungeon(AccountId(1), CharId(1))
        .await?
        .ok_or("not admitted")?;
    db.close().await?;
    Ok(serde_json::from_str(&data)?)
}

async fn resumed(db: &DbReactor) -> Result<ActiveBattle> {
    let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
    let (_reader, _, _) = persistence::rejoin(&mut room, AccountId(1)).await;
    let b = room
        .world
        .resource::<CombatRoom>()
        .battle(CharId(1))
        .ok_or("lost descent")?;
    assert!(b.walking());
    assert_eq!(b.dungeon().tier, 1);
    Ok(b.clone())
}

fn replace(dir: &TestDir, data: &serde_json::Value) -> Result {
    assert_eq!(
        dir.connection()?.execute(
            "UPDATE dungeon_runs SET checkpoint=?",
            [serde_json::to_string(data)?],
        )?,
        1
    );
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn current_and_v12_v13_paid_runs_survive_a_second_checkpoint_and_reopen() -> Result {
    let _clock = hold_clock_for_writer();
    for schema in [SAVE_SCHEMA, 12, 13] {
        let dir = TestDir::create()?;
        let mut data = paid(&dir).await?;
        if schema != SAVE_SCHEMA {
            data[0] = schema.into();
            data[1]
                .as_object_mut()
                .ok_or("invalid save")?
                .remove("rules");
            assert_eq!(
                dir.connection()?
                    .execute("DELETE FROM dungeon_drop_plans", [])?,
                1
            );
            dir.connection()?
                .execute("UPDATE dungeon_runs SET plan_digest=NULL", [])?;
            dir.connection()?
                .execute("DELETE FROM dungeon_progress", [])?;
            replace(&dir, &data)?;
        }
        let db = dir.db()?;
        let mut battle = resumed(&db).await?;
        let run = battle.dungeon().run;
        let version = u64::from(schema == SAVE_SCHEMA);
        assert_eq!(battle.content_version(), version);
        let write = super::super::dungeon::checkpoint(&mut battle, run, RunEvent::Advance)?;
        db.save_dungeon(write).await?;
        db.close().await?;
        let db = dir.db()?;
        let again = resumed(&db).await?;
        assert_eq!(again.dungeon(), battle.dungeon());
        assert_eq!(again.content_version(), version);
        assert_eq!(db.dungeon_terms(run).await?.is_some(), version != 0);
        let sheet = db.character_sheet(AccountId(1), CharId(1)).await?;
        assert_eq!(
            sheet
                .inventory
                .get("key_bell_belfry")
                .copied()
                .unwrap_or_default(),
            0
        );
        db.close().await?;
    }
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn a_paid_run_rejects_an_extra_seat_without_consuming_the_original_seat() -> Result {
    let _clock = hold_clock_for_writer();
    let dir = TestDir::create()?;
    let original = paid(&dir).await?;
    let db = dir.db()?;
    let (other, foreign) = db.create_guest(5, "Dawn".into(), [0; 12], None).await?;
    let conn = dir.connection()?;
    conn.execute(
        "INSERT INTO dungeon_seats(run_id,char_id) SELECT run_id,? FROM dungeon_runs",
        [foreign.0],
    )?;
    for owner in [other, AccountId(1)] {
        let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
        let (tx, _reader) = crate::delivery::channel(16);
        room.connect(7, tx, Some(owner));
        assert_eq!(
            room.join(7, "Mage", ClassId::AEGISWARDEN, [0; 12], None)
                .await,
            Err("combat_unavailable")
        );
        assert!(
            room.world
                .resource::<CombatRoom>()
                .battles()
                .next()
                .is_none()
        );
        assert!(room.disconnected.is_empty());
        assert!(room.sessions[&7].character.is_none());
    }
    assert_eq!(
        conn.execute("DELETE FROM dungeon_seats WHERE char_id=?", [foreign.0])?,
        1
    );
    let mut battle = resumed(&db).await?;
    assert!(matches!(
        super::super::dungeon::checkpoint(&mut battle, 0, RunEvent::Advance),
        Err(auth::StoreError::InvalidTransaction)
    ));
    let current = db
        .active_dungeon(AccountId(1), CharId(1))
        .await?
        .ok_or("lost seat")?;
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&current)?,
        original
    );
    db.close().await?;
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn paid_checkpoint_must_match_the_actual_run_seats_and_drop_plan() -> Result {
    let _clock = hold_clock_for_writer();
    let dir = TestDir::create()?;
    let data = paid(&dir).await?;
    let db = dir.db()?;
    for case in 0..10 {
        let mut bad = data.clone();
        match case {
            0 => bad[1]["dungeon"]["run"] = 42.into(),
            1 => bad[1]["dungeon"]["revision"] = 15.into(),
            2 => bad[1]["dungeon"]["tier"] = 2.into(),
            3 => bad[1]["units"][0]["owner"] = 87.into(),
            4 => bad[1]["units"][0]["owner"] = BOT_ID_START.into(),
            5 => bad[0] = 12.into(),
            6 => {
                bad[0] = 13.into();
                bad[1].as_object_mut().ok_or("save")?.remove("rules");
            }
            7 => bad[1]["rules"]["version"] = 88.into(),
            8 => bad = serde_json::Value::Null,
            _ => {
                assert_eq!(
                    dir.connection()?
                        .execute("DELETE FROM dungeon_drop_plans", [])?,
                    1
                );
            }
        }
        replace(&dir, &bad)?;
        let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
        let (out, _reader) = crate::delivery::channel(16);
        room.connect(7, out, Some(AccountId(1)));
        assert!(
            room.join(7, "Mage", ClassId::AEGISWARDEN, [0; 12], None)
                .await
                .is_err(),
            "case {case}"
        );
        assert_eq!(room.world.resource::<CombatRoom>().battles().count(), 0);
    }
    db.close().await?;
    Ok(())
}

fn view(reader: &mut Reader) -> Result<sim_core::RoomView> {
    match reader.try_recv()? {
        Reply::Dungeon(Some(v)) => Ok(v),
        other => Err(format!("expected floor update, got {other:?}").into()),
    }
}

#[tokio::test(start_paused = true)]
async fn paid_wall_collision_steering_and_periodic_positions_survive_an_exact_drain() -> Result {
    let _clock = hold_clock_for_writer();
    let dir = TestDir::create()?;
    let _ = paid(&dir).await?;
    let db = dir.db()?;
    let a = AccountId(1);
    let id = CharId(1);
    let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
    let (mut reader, _, _) = persistence::rejoin(&mut room, a).await;
    let original = view(&mut reader)?;
    let command = db.active_dungeon(a, id).await?;
    let steer = |dir_x, dir_z| Intent::Steer { dir_x, dir_z };
    send(&mut room, 5, steer(0, 1)).await;
    room.advance_walks().await;
    assert!(
        matches!(reader.try_recv(),Ok(Reply::Rejected{seq:0,reason}) if reason=="invalid_cell")
    );
    for action in [
        Intent::CombatReady,
        Intent::UseTonic(1),
        Intent::EngagePack {
            run: original.run,
            revision: original.revision + 1,
        },
    ] {
        send(&mut room, 5, action).await;
        assert!(matches!(reader.try_recv(), Ok(Reply::Rejected { .. })));
    }
    send(&mut room, 5, steer(1, 0)).await;
    room.advance_walks().await;
    let side = view(&mut reader)?;
    assert_eq!(side.players[0].1.x, original.players[0].1.x + 1);
    send(&mut room, 5, steer(0, 0)).await;
    room.advance_walks().await;
    assert!(!room.walks.contains_key(&id));
    room.journal.tick(100, &[]);
    dir.fail_inserts("dungeon_progress")?;
    assert!(room.flush_battles(false).await.is_err());
    dir.restore_writes()?;
    room.flush_battles(false).await?;
    let restored = resumed(&db).await?;
    assert_eq!(restored.room_view(id), Some(side.clone()));
    send(&mut room, 5, steer(0, -1)).await;
    room.advance_walks().await;
    let final_view = view(&mut reader)?;
    assert_eq!(final_view.players[0].1.y, side.players[0].1.y - 1);
    room.drain().await?;
    assert_eq!(db.active_dungeon(a, id).await?, command);
    db.close().await?;
    let db = dir.db()?;
    let mut again = FreeWorldActor::new(Accounts::new(db.clone()));
    let (mut reader, _, _) = persistence::rejoin(&mut again, a).await;
    assert_eq!(view(&mut reader)?, final_view);
    assert!(!again.walks.contains_key(&id));
    send(&mut again, 5, Intent::CombatRetreat).await;
    assert_eq!(reader.try_recv()?, Reply::BattleUpdate(None));
    assert!(db.saved_descent(a, id).await?.is_none());
    let n: i64 =
        dir.connection()?
            .query_row("SELECT count(*) FROM dungeon_progress", [], |row| {
                row.get(0)
            })?;
    assert_eq!(n, 0);
    db.close().await?;
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn a_mutable_floor_save_can_neither_cross_a_locked_door_nor_overwrite_a_command() -> Result {
    let _clock = hold_clock_for_writer();
    let dir = TestDir::create()?;
    let _ = paid(&dir).await?;
    let db = dir.db()?;
    let conn = dir.connection()?;
    let raw: String = conn.query_row("SELECT progress FROM dungeon_progress", [], |r| r.get(0))?;
    let saved: serde_json::Value = serde_json::from_str(&raw)?;
    for case in 0..11 {
        let mut bad = saved.clone();
        match case {
            0 => bad[0] = 255.into(),
            1 => bad[1]["run"] = 99.into(),
            2 => bad[1]["revision"] = 999.into(),
            3 => bad[1]["placement_ms"] = 31_000.into(),
            4 => bad[1]["cells"] = serde_json::Value::Null,
            5 => bad[1]["cells"][0] = serde_json::json!({"x": 1, "y": -7}),
            6 => bad[1]["cells"][0] = serde_json::json!({"x": -4, "y": 4}),
            7 => bad[1]["cells"][0] = serde_json::json!({"x": 7, "y": 5}),
            8 => bad[1]["cells"] = serde_json::json!([4, 107, 109, 95]),
            9 => bad[1]["cells"] = serde_json::json!([41, 107, 109, 95]),
            _ => bad[1]["hp"] = 1000.into(),
        }
        conn.execute("UPDATE dungeon_progress SET progress=?", [bad.to_string()])?;
        let mut room = FreeWorldActor::new(Accounts::new(db.clone()));
        let (tx, _reader) = crate::delivery::channel(16);
        room.connect(7, tx, Some(AccountId(1)));
        assert!(
            room.join(7, "Mage", ClassId::AEGISWARDEN, [0; 12], None)
                .await
                .is_err(),
            "case {case}"
        );
        assert_eq!(room.world.resource::<CombatRoom>().battles().count(), 0);
    }
    conn.execute("UPDATE dungeon_progress SET progress=?", [raw])?;
    let previous = resumed(&db).await?;
    for case in 0..4 {
        let mut floor = server_db::DescentWrite {
            run: previous.dungeon().run,
            revision: previous.dungeon().revision,
            progress: "{}".into(),
        };
        match case {
            0 => floor.revision += 1,
            1 => floor.run += 1,
            2 => floor.progress.clear(),
            _ => floor.progress = "x".repeat(4097),
        }
        assert_eq!(
            db.checkpoint_world(vec![], vec![], vec![floor]).await,
            Err(StoreError::InvalidTransaction)
        );
    }
    assert_eq!(resumed(&db).await?, previous);
    db.close().await?;
    Ok(())
}

// These are the geometry fields written by 39d8613. Leave the authenticated
// run, members and content pin from the actual admission in this database.
fn previous_nave(battle: &mut serde_json::Value) -> Result {
    let source: serde_json::Value = serde_json::from_str(include_str!("resume/nave_39d8613.json"))?;
    for key in ["arena", "placement_slots", "red_slots", "walk"] {
        battle[key] = source[key].clone();
    }
    battle["pack"]["board_id"] = 7.into();
    battle["units"][0]["pos"] = source["placement_slots"][0].clone();
    for index in 0..2 {
        battle["units"][index + 1]["pos"] = source["red_slots"][index].clone();
    }
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn previous_nave_reopens_on_the_same_tile_and_preserves_paid_admission() -> Result {
    let _clock = hold_clock_for_writer();
    let dir = TestDir::create()?;
    let mut command = paid(&dir).await?;
    previous_nave(&mut command[1])?;
    replace(&dir, &command)?;
    let conn = dir.connection()?;
    let raw: String = conn.query_row("SELECT progress FROM dungeon_progress", [], |r| r.get(0))?;
    let mut saved: serde_json::Value = serde_json::from_str(&raw)?;
    saved[1]["cells"] = serde_json::json!([95, 107, 109, 95]);
    conn.execute(
        "UPDATE dungeon_progress SET progress=?",
        [saved.to_string()],
    )?;
    let db = dir.db()?;
    let mut b = resumed(&db).await?;
    let run = b.dungeon().run;
    let v = b.room_view(CharId(1)).ok_or("lost seat")?;
    assert_eq!(v.players[0].1, CellCoord::new(0, 3));
    assert_eq!(b.pack().board_id, kernel::BoardId(14));
    assert_eq!(v.unlocked, 0);
    let next = super::super::dungeon::checkpoint(&mut b, run, RunEvent::Advance)?;
    db.save_dungeon(next).await?;
    db.close().await?;
    let db = dir.db()?;
    let again = resumed(&db).await?;
    assert_eq!(again.room_view(CharId(1)), b.room_view(CharId(1)));
    assert_eq!(again.dungeon(), b.dungeon());
    assert_eq!(again.content_version(), 1);
    db.close().await?;
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn old_cells_are_checked_before_projection_to_the_wider_floor() -> Result {
    let _clock = hold_clock_for_writer();
    let dir = TestDir::create()?;
    let mut command = paid(&dir).await?;
    previous_nave(&mut command[1])?;
    for case in 0..6 {
        let mut bad = command[1].clone();
        match case {
            0 => bad["walk"]["cells"][0] = 4.into(),
            1 => bad["walk"]["cells"][0] = 41.into(),
            2 => bad["walk"]["cells"][0] = 201.into(),
            3 => bad["walk"]["progress"]["crossed"] = 1.into(),
            4 => bad["arena"]["origin"]["x_mm"] = 0.into(),
            _ => bad["arena"]["mask"][0] = 8191.into(),
        }
        let checkpoint: sim_core::DescentCheckpoint = serde_json::from_value(bad)?;
        assert_eq!(
            checkpoint.into_battle(),
            Err("combat_unavailable"),
            "case {case}"
        );
    }
    Ok(())
}
