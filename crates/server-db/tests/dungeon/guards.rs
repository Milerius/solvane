use super::*;
use rusqlite::Connection;

const INVALID: StoreError = StoreError::InvalidTransaction;

#[tokio::test]
async fn unable_to_stage_an_unknown_owner_or_allocate_a_run_does_not_spend_keys() -> Result {
    let files = Database::new()?;
    let db = files.open()?;
    let seat = qualified(&db, "Mira").await?;
    let before = db.character_sheet(seat.1, seat.0).await?;
    let enter = move |run, _| {
        Ok((
            write(run, 1, BELFRY_DUNGEON, 1, RunEvent::Enter(vec![seat])),
            run,
        ))
    };
    assert_eq!(
        db.start_dungeon(vec![(seat.0, AccountId(909))], enter)
            .await,
        Err(StoreError::UnknownAccount)
    );
    let sql = Connection::open(files.path())?;
    sql.execute(
        "INSERT INTO dungeon_runs(run_id,mob,tier,revision,checkpoint,event,result)
        VALUES(?,14,0,1,'terminal','abandon',2)",
        [i64::MAX],
    )?;
    assert_eq!(
        db.start_dungeon(vec![seat], enter).await,
        Err(StoreError::StorageUnavailable)
    );
    assert_eq!(db.character_sheet(seat.1, seat.0).await?, before);
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn damaged_party_member_or_failed_second_receipt_prevents_partial_dungeon_settlement()
-> Result {
    let files = Database::new()?;
    let db = files.open()?;
    let (c, a) = qualified(&db, "Mira").await?;
    let (d, b) = qualified(&db, "Nia").await?;
    let [first, other] = server_db::rare_pool(false);
    db.story_action(a, c, move |h| {
        h.inventory.insert(first.into(), 1);
        h.inventory.remove(other);
        Ok(())
    })
    .await?;
    let seats = vec![(c, a), (d, b)];
    db.save_dungeon(write(1, 1, BELFRY_DUNGEON, 1, RunEvent::Enter(seats)))
        .await?;
    let clear = || {
        db.save_dungeon(write(
            1,
            2,
            BELFRY_DUNGEON,
            1,
            RunEvent::Clear {
                rear: vec![c],
                challenge: true,
                loot: false,
            },
        ))
    };
    let before = db.character_sheet(a, c).await?;
    let sql = Connection::open(files.path())?;
    sql.execute_batch(
        "PRAGMA foreign_keys=OFF; UPDATE dungeon_seats SET active=0 WHERE char_id=2",
    )?;
    assert_eq!(clear().await, Err(INVALID));
    sql.execute_batch("UPDATE dungeon_seats SET active=1,char_id=999 WHERE char_id=2")?;
    assert!(db.saved_descent(a, c).await.is_err());
    assert_eq!(clear().await, Err(StoreError::StorageUnavailable));
    assert_eq!(
        db.save_dungeon(write(
            1,
            2,
            BELFRY_DUNGEON,
            1,
            RunEvent::Drink(CharId(999), 1)
        ))
        .await,
        Err(StoreError::StorageUnavailable)
    );
    sql.execute_batch(
        "UPDATE dungeon_seats SET char_id=2 WHERE char_id=999;
        CREATE TRIGGER lost_receipt BEFORE UPDATE OF receipt ON dungeon_seats WHEN NEW.char_id=2
        BEGIN SELECT RAISE(ABORT,'no receipt'); END;",
    )?;
    assert_eq!(clear().await, Err(StoreError::StorageUnavailable));
    assert_eq!(db.character_sheet(a, c).await?, before);
    assert_eq!(db.last_chest(a, c).await?, None);
    assert_eq!(db.last_chest(b, d).await?, None);
    sql.execute_batch("DROP TRIGGER lost_receipt; UPDATE dungeon_runs SET checkpoint=X'ff'")?;
    assert!(db.active_dungeon(a, c).await.is_err());
    assert_eq!(clear().await, Err(StoreError::StorageUnavailable));
    sql.execute("UPDATE dungeon_runs SET checkpoint='board-1'", [])?;
    clear().await?;
    let paid = db.character_sheet(a, c).await?;
    assert_eq!((paid.inventory[first], paid.inventory[other]), (1, 1));
    clear().await?;
    assert_eq!(db.character_sheet(a, c).await?, paid);
    sql.execute("UPDATE dungeon_seats SET receipt=X'ff'", [])?;
    assert_eq!(
        db.last_chest(a, c).await,
        Err(StoreError::StorageUnavailable)
    );
    assert_eq!(db.character_sheet(a, c).await?, paid);
    for bad in [0, 4, 255] {
        assert_eq!(server_db::reward_percent(bad), None);
    }
    db.close().await?;
    Ok(())
}

async fn qualified(
    db: &DbReactor,
    name: &str,
) -> std::result::Result<(CharId, AccountId), StoreError> {
    let seat = replay_hero(db, name).await?;
    db.story_action(seat.1, seat.0, |h| {
        h.inventory.insert("key_bell_belfry".into(), 1);
        Ok(())
    })
    .await?;
    Ok(seat)
}

#[tokio::test]
async fn malformed_entries_and_mixed_realms_rollback_the_full_receipt() -> Result {
    let files = Database::new()?;
    let db = files.open()?;
    let seat = qualified(&db, "Mira").await?;
    let other = qualified(&db, "Nia").await?;
    let sql = Connection::open(files.path())?;
    sql.execute(
        "DELETE FROM account_active_chars WHERE char_id=?",
        [other.0.0],
    )?;
    sql.execute(
        "UPDATE characters SET realm_id='kaelis' WHERE char_id=?",
        [other.0.0],
    )?;
    let first = db.character_sheet(seat.1, seat.0).await?;
    for case in 0..15 {
        let mut bad = write(1, 1, BELFRY_DUNGEON, 1, RunEvent::Enter(vec![seat]));
        match case {
            0 => bad.revision = 2,
            1 => bad.run = 0,
            2 => bad.tier = 4,
            3 => bad.room = 0,
            4 => bad.room = 2,
            5 => bad.room = 4,
            6 => bad.event = RunEvent::Enter(Vec::new()),
            7 => bad.event = RunEvent::Enter(vec![seat; 5]),
            8 => bad.event = RunEvent::Enter(vec![seat, (other.0, seat.1)]),
            9 => bad.event = RunEvent::Enter(vec![seat, other]),
            10 => bad.event = RunEvent::Advance,
            11 => bad.event = RunEvent::Abandon,
            12 => bad.checkpoint.clear(),
            13 => bad.checkpoint = "a".repeat(262_145),
            _ => bad.mob = 251,
        }
        assert_eq!(db.save_dungeon(bad).await, Err(INVALID), "case {case}");
        assert_eq!(db.active_dungeon(seat.1, seat.0).await?, None);
        assert_eq!(db.character_sheet(seat.1, seat.0).await?, first);
    }
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn stage_cannot_allocate_another_run_replace_members_or_skip_a_revision() -> Result {
    let db = DbReactor::in_memory()?;
    let seat = qualified(&db, "Mira").await?;
    let start = |id, members| write(id, 1, BELFRY_DUNGEON, 1, RunEvent::Enter(members));
    for case in 0..3 {
        let result = db
            .start_dungeon(vec![seat], move |run, _| {
                let change = match case {
                    0 => start(run + 1, vec![seat]),
                    1 => start(run, vec![]),
                    _ => write(run, 1, BELFRY_DUNGEON, 1, RunEvent::Advance),
                };
                Ok((change, run))
            })
            .await;
        assert_eq!(result, Err(INVALID));
    }
    let run = db
        .start_dungeon(vec![seat], move |run, _| Ok((start(run, vec![seat]), run)))
        .await?;
    assert_eq!(run, 1);
    for case in 0..9 {
        let mut bad = write(run, 2, BELFRY_DUNGEON, 1, RunEvent::Advance);
        match case {
            0 => bad.mob = SILENT_CRYPT,
            1 => bad.tier = 0,
            2 => bad.revision = 1,
            3 => bad.revision = 3,
            4 => bad.event = RunEvent::Enter(vec![seat]),
            5 => bad.event = RunEvent::Victory,
            6 => bad.event = RunEvent::Drink(seat.0, 255),
            7 => bad.event = RunEvent::Drink(CharId(777), kernel::dungeon::TONICS[0].0),
            _ => bad.checkpoint.clear(),
        }
        assert_eq!(db.save_dungeon(bad).await, Err(INVALID), "case {case}");
        assert_eq!(
            db.active_dungeon(seat.1, seat.0).await?.as_deref(),
            Some("board-1")
        );
    }
    db.save_dungeon(write(run, 2, BELFRY_DUNGEON, 1, RunEvent::Abandon))
        .await?;
    assert_eq!(
        db.save_dungeon(write(run, 3, BELFRY_DUNGEON, 1, RunEvent::Victory))
            .await,
        Err(INVALID)
    );
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn parties_recover_private_ceremony_bits_until_each_member_leaves() -> Result {
    let files = Database::new()?;
    let db = files.open()?;
    let (c, a) = qualified(&db, "Mira").await?;
    let other = qualified(&db, "Nia").await?;
    let seats = vec![(c, a), other];
    db.save_dungeon(write(3, 1, BELFRY_DUNGEON, 1, RunEvent::Enter(seats)))
        .await?;
    assert!(db.visit(a, c).await?.is_none());
    assert!(db.visit_chest(a, c, 3, false).await.is_err());
    let mut victory = write(3, 2, BELFRY_DUNGEON, 1, RunEvent::Victory);
    victory.checkpoint = "[1,{\"walk\":{\"chest\":{}}}]".into();
    db.save_dungeon(victory).await?;
    let pre = db.character_sheet(a, c).await?;
    let (chest, fresh) = db.visit_chest(a, c, 3, false).await?;
    assert!(fresh);
    db.close().await?;
    let db = files.open()?;
    let saved = db.saved_descent(a, c).await?.ok_or("missing saved visit")?;
    assert!(saved.settled);
    assert_eq!(saved.seats[&c], (a, true));
    assert_eq!(saved.seats[&other.0], (other.1, false));
    let after = db.visit(a, c).await?.ok_or("missing visit")?;
    assert_eq!(after.0, saved.checkpoint);
    assert_eq!(after.1.len(), 2);
    for leave in [false, true] {
        let (again, fresh) = db.visit_chest(a, c, 3, leave).await?;
        assert!(!fresh);
        assert_eq!(again.items, chest.items);
    }
    assert!(db.visit_chest(a, c, 3, false).await.is_err());
    assert!(db.saved_descent(a, c).await?.is_none());
    let remaining = db
        .saved_descent(other.1, other.0)
        .await?
        .ok_or("missing second seat")?;
    assert_eq!(remaining.seats.len(), 1);
    assert_eq!(db.character_sheet(a, c).await?, pre);
    assert!(db.visit_chest(other.1, other.0, 3, true).await?.1);
    assert!(db.visit(other.1, other.0).await?.is_none());
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn inconsistent_run_state_cannot_resurrect_a_settled_hero() -> Result {
    let files = Database::new()?;
    let db = files.open()?;
    let (c, a) = qualified(&db, "Mira").await?;
    let other = qualified(&db, "Nia").await?;
    let seats = vec![(c, a), other];
    db.save_dungeon(write(3, 1, BELFRY_DUNGEON, 1, RunEvent::Enter(seats)))
        .await?;
    let sql = Connection::open(files.path())?;
    sql.execute(
        "DELETE FROM account_active_chars WHERE char_id=?",
        [other.0.0],
    )?;
    for (change, undo) in [
        (
            "UPDATE dungeon_runs SET result=2",
            "UPDATE dungeon_runs SET result=0",
        ),
        (
            "UPDATE dungeon_runs SET result=1",
            "UPDATE dungeon_runs SET result=0",
        ),
        (
            "INSERT INTO dungeon_visits(run_id,char_id) VALUES(3,1)",
            "DELETE FROM dungeon_visits",
        ),
        (
            "UPDATE characters SET realm_id='kaelis' WHERE char_id=2",
            "UPDATE characters SET realm_id='orelia' WHERE char_id=2",
        ),
        (
            "UPDATE characters SET account_id=1,request_id=15 WHERE char_id=2",
            "UPDATE characters SET account_id=2 WHERE char_id=2",
        ),
        (
            "UPDATE dungeon_seats SET active=0 WHERE char_id=2",
            "UPDATE dungeon_seats SET active=1 WHERE char_id=2",
        ),
    ] {
        assert_eq!(sql.execute(change, [])?, 1);
        assert!(
            matches!(
                db.saved_descent(a, c).await,
                Err(StoreError::InvalidTransaction)
            ),
            "{change}"
        );
        assert_eq!(sql.execute(undo, [])?, 1);
        assert!(db.saved_descent(a, c).await?.is_some(), "{undo}");
    }
    sql.execute("UPDATE dungeon_seats SET active=0", [])?;
    assert_eq!(
        db.save_dungeon(write(3, 2, BELFRY_DUNGEON, 1, RunEvent::Victory))
            .await,
        Err(INVALID)
    );
    assert!(db.last_chest(a, c).await?.is_none());
    db.close().await?;
    Ok(())
}
