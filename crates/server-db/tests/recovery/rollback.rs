//! Faults after the first mutation must leave both owners and the recovery
//! rows unchanged. All failures are confined to disposable WAL databases.
use super::*;

const BROKEN: StoreError = StoreError::StorageUnavailable;

#[tokio::test]
async fn aborted_party_receipts_leave_the_entire_party_and_the_draw_plan_recoverable() -> Result {
    let dir = Database::new()?;
    let db = dir.open()?;
    let sql = Connection::open(dir.path())?;
    sql.execute_batch(
        "CREATE TRIGGER stop_room BEFORE INSERT ON encounter_sequence
        BEGIN SELECT RAISE(ABORT,'no room'); END;",
    )?;
    assert_eq!(db.reserve_room().await, Err(BROKEN));
    sql.execute_batch("DROP TRIGGER stop_room")?;
    let row = setup(&db).await?;
    let grant = EncounterGrant {
        room_id: row.key.room_id,
        battle_id: row.key.battle_id,
        challenge_id: 0,
        challenge_status: 2,
        xp: 45,
        sunmarks: 25,
        region: RegionId::Valdoria,
        mob: 0,
    };
    let terms = DropTerms {
        mob: 0,
        version: 1,
        digest: [42; 32],
        rates: [10000; server_db::SOURCES.len()],
    };
    db.admit_battle(row.clone(), terms).await?;
    let members: Vec<_> = row
        .seats
        .iter()
        .map(|&(id, a)| (id, a, server_db::CombatCredit::default()))
        .collect();
    let settle = || db.settle_reserved_party(members.clone(), grant, None);
    for failure in ["encounter_receipts WHEN NEW.char_id=2", "party_results"] {
        sql.execute_batch(&format!(
            "CREATE TRIGGER cancel_write BEFORE INSERT ON {failure}
            BEGIN SELECT RAISE(ABORT,'no receipt'); END;"
        ))?;
        assert_eq!(settle().await, Err(BROKEN));
        sql.execute_batch("DROP TRIGGER cancel_write")?;
        assert_eq!(
            sql.query_row("SELECT COUNT(*) FROM encounter_receipts", [], |r| r
                .get::<_, u8>(0))?,
            0
        );
        assert_eq!(db.active_battles().await?[0].0, row);
        assert_eq!(db.battle_terms(row.key).await?, Some(terms));
        for &(c, a) in &row.seats {
            let h = db.character_sheet(a, c).await?;
            assert_eq!((h.kamas, h.xp), (0, 0));
        }
    }
    let paid = settle().await?;
    assert_eq!(paid.len(), 2);
    assert_eq!(settle().await?, paid);
    sql.execute("UPDATE party_results SET result=X'ff'", [])?;
    assert_eq!(settle().await, Err(BROKEN));
    for &(c, a) in &row.seats {
        let h = db.character_sheet(a, c).await?;
        assert_eq!((h.kamas, h.xp), (25, 45));
    }
    assert_eq!(db.active_battles().await?, []);
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn failed_workshop_receipt_rolls_back_materials_profession_and_output() -> Result {
    let dir = Database::new()?;
    let db = dir.open()?;
    let (a, c) = db.create_guest(5, "Mira".into(), [0; 12], None).await?;
    db.story_action(a, c, |h| {
        h.inventory.insert("mat_ley_herb".into(), 6);
        h.inventory.insert("mat_tide_pearl".into(), 2);
        Ok(())
    })
    .await?;
    let before = db.character_sheet(a, c).await?;
    let jobs = db.professions(a, c).await?;
    let sql = Connection::open(dir.path())?;
    sql.execute_batch(
        "CREATE TRIGGER lost_order BEFORE INSERT ON workshop_orders
        BEGIN SELECT RAISE(ABORT,'no order'); END;",
    )?;
    let craft = || db.craft_order(a, c, "tonic_sundew".into(), 0, Some(912));
    assert_eq!(craft().await, Err(BROKEN));
    assert_eq!(db.character_sheet(a, c).await?, before);
    assert_eq!(db.professions(a, c).await?, jobs);
    assert_eq!(
        db.order_receipt(a, c, "tonic_sundew".into(), 0, 912)
            .await?,
        None
    );
    sql.execute_batch("DROP TRIGGER lost_order")?;
    let first = craft().await?;
    assert_eq!(craft().await?, first);
    sql.execute("UPDATE workshop_orders SET receipt=X'FF'", [])?;
    assert_eq!(craft().await, Err(BROKEN));
    assert_eq!(db.character_sheet(a, c).await?, first.0);
    sql.execute("INSERT INTO tx_receipts VALUES(?,'lost',0,X'ff')", [c.0])?;
    let damaged = db.character_sheet(a, c).await?;
    assert_eq!(damaged.processed_txs, ["lost"]);
    assert_eq!(
        db.craft_charm(a, c, "unknown".into(), "lost".into()).await,
        Err(BROKEN)
    );
    assert_eq!(db.character_sheet(a, c).await?, damaged);
    assert_eq!(damaged.inventory, first.0.inventory);
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn unreadable_roster_fields_are_not_treated_as_an_empty_account() -> Result {
    let dir = Database::new()?;
    let db = dir.open()?;
    let (a, c) = db.create_guest(5, "Mira".into(), [0; 12], None).await?;
    let before = db.get_account(a).await?;
    let sql = Connection::open(dir.path())?;
    sql.execute_batch("PRAGMA foreign_keys=OFF")?;
    for (corrupt, repair) in [
        (
            "UPDATE accounts SET session_epoch='corrupt'",
            "UPDATE accounts SET session_epoch=0",
        ),
        (
            "UPDATE account_active_chars SET char_id=-1",
            "UPDATE account_active_chars SET char_id=1",
        ),
        (
            "UPDATE characters SET name=X'FF'",
            "UPDATE characters SET name='Mira'",
        ),
        (
            "INSERT INTO character_charms VALUES(1,X'FF',10)",
            "DELETE FROM character_charms WHERE position=10",
        ),
    ] {
        sql.execute(corrupt, [])?;
        assert_eq!(db.get_account(a).await, Err(BROKEN), "{corrupt}");
        assert!(db.delete_character(a, c, "Mira".into()).await.is_err());
        sql.execute(repair, [])?;
        assert_eq!(db.get_account(a).await?, before);
    }
    db.close().await?;
    Ok(())
}
