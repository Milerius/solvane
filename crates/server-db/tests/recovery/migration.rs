//! Pre-wave files are opened by the real startup path. Failed migrations
//! must preserve the identity and roster rows a subsequent repair needs.
use super::*;

#[tokio::test]
async fn a_legacy_social_link_cannot_be_silently_assigned_to_a_different_owner() -> Result {
    let dir = Database::new()?;
    let db = dir.open()?;
    let (a, _) = db.create_guest(5, "Mira".into(), [0; 12], None).await?;
    let (b, _) = db.create_guest(6, "Dawn".into(), [0; 12], None).await?;
    db.close().await?;
    let sql = Connection::open(dir.path())?;
    sql.execute(
        "UPDATE accounts SET google_sub='overlap' WHERE account_id=?",
        [a.0],
    )?;
    sql.execute(
        "INSERT INTO account_identities(account_id,provider,provider_subject,linked_at_ms)
        VALUES(?,'google','overlap',42)",
        [b.0],
    )?;
    assert!(dir.open().is_err());
    let saved = sql.query_row(
        "SELECT account_id,linked_at_ms FROM account_identities",
        [],
        |row| Ok((row.get::<_, u64>(0)?, row.get::<_, u64>(1)?)),
    )?;
    assert_eq!(saved, (b.0, 42));
    sql.execute("UPDATE account_identities SET account_id=?", [a.0])?;
    let db = dir.open()?;
    assert_eq!(db.identities(a).await?[0].linked_at_ms, 42);
    assert_eq!(db.identities(b).await?, []);
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn invalid_schema_or_failed_deck_save_leaves_the_old_gear_and_owner_intact() -> Result {
    let dir = Database::new()?;
    let db = dir.open()?;
    let (owner, id) = db.create_guest(2, "Mira".into(), [0; 12], None).await?;
    let starter = db.build(owner, id).await?;
    db.close().await?;
    let sql = Connection::open(dir.path())?;
    for version in [3, 512] {
        sql.execute("UPDATE equipment_schema SET version=?", [version])?;
        assert!(dir.open().is_err());
    }
    sql.execute_batch("DELETE FROM equipment_schema;
        DELETE FROM character_decks;
        DELETE FROM character_builds;
        DELETE FROM equipment_legacy_access;
        DELETE FROM character_equipment;
        INSERT INTO character_equipment SELECT char_id, 0, 'weapon_practice_mallet' FROM characters;")?;
    assert!(dir.open().is_err());
    sql.execute_batch(
        "UPDATE character_equipment SET slot=1;
        CREATE TRIGGER no_deck BEFORE INSERT ON character_decks
        BEGIN SELECT RAISE(ABORT,'no deck'); END;",
    )?;
    assert!(dir.open().is_err());
    assert_eq!(
        sql.query_row("SELECT slot FROM character_equipment", [], |r| r
            .get::<_, u8>(0))?,
        1
    );
    assert_eq!(
        sql.query_row("SELECT COUNT(*) FROM equipment_schema", [], |r| r
            .get::<_, u8>(0))?,
        0
    );
    sql.execute_batch("DROP TRIGGER no_deck")?;
    for _ in 0..2 {
        let db = dir.open()?;
        let restored = db.build(owner, id).await?;
        assert_eq!(restored.deck, starter.deck);
        assert_eq!(restored.slots[2], Some("weapon_practice_mallet"));
        assert_eq!(restored.sheet.inventory, starter.sheet.inventory);
        db.close().await?;
    }
    Ok(())
}

#[tokio::test]
async fn unreadable_deck_and_failed_order_receipt_never_change_live_equipment() -> Result {
    let dir = Database::new()?;
    let db = dir.open()?;
    let (a, c) = db.create_guest(1, "Mira".into(), [0; 12], None).await?;
    let start = db.build(a, c).await?;
    let sql = Connection::open(dir.path())?;
    sql.execute(
        "INSERT OR REPLACE INTO character_decks VALUES(?,?,0)",
        rusqlite::params![c.0, serde_json::to_string(&start.deck.slots)?],
    )?;
    sql.execute(
        "UPDATE character_decks SET slots_json=json_set(slots_json,'$[1]',32)",
        [],
    )?;
    assert!(matches!(db.build(a, c).await, Err(StoreError::InvalidItem)));
    sql.execute("UPDATE character_decks SET passive_id=1024", [])?;
    assert!(matches!(
        db.build(a, c).await,
        Err(StoreError::StorageUnavailable)
    ));
    sql.execute_batch(
        "DELETE FROM character_decks;
        PRAGMA foreign_keys=OFF;
        INSERT INTO equipment_legacy_access SELECT char_id, X'FF' FROM characters;",
    )?;
    assert!(matches!(
        db.build(a, c).await,
        Err(StoreError::StorageUnavailable)
    ));
    sql.execute_batch(
        "DELETE FROM equipment_legacy_access WHERE typeof(item_id)='blob';
        CREATE TRIGGER stop_order BEFORE INSERT ON equipment_orders
        BEGIN SELECT RAISE(ABORT,'receipt unavailable'); END;",
    )?;
    let submit = || {
        db.equipment_order(
            a,
            c,
            server_db::EquipmentOrder {
                slot: 2,
                key: None,
                request: Some(10),
                expected: Some(start.version),
                preview: false,
            },
            false,
        )
    };
    assert!(matches!(
        submit().await,
        Err(StoreError::StorageUnavailable)
    ));
    assert_eq!(db.build(a, c).await?.slots, start.slots);
    assert_eq!(db.build(a, c).await?.version, start.version);
    sql.execute_batch("DROP TRIGGER stop_order")?;
    let success = submit().await?;
    assert!(success.slots[2].is_none());
    sql.execute("UPDATE equipment_orders SET receipt=X'FF'", [])?;
    assert!(matches!(
        submit().await,
        Err(StoreError::StorageUnavailable)
    ));
    assert_eq!(db.build(a, c).await?.version, success.version);
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn new_owners_never_receive_an_old_high_level_equip_exception() -> Result {
    let db = DbReactor::in_memory()?;
    let (a, c) = db.create_guest(2, "Dawn".into(), [0; 12], None).await?;
    let rare = server_db::GEAR
        .iter()
        .find(|g| g.level > 1 && g.slot_id == 0)
        .ok_or("rare helm")?;
    db.story_action(a, c, move |hero| {
        hero.inventory.insert(rare.id.into(), 1);
        Ok(())
    })
    .await?;
    let before = db.build(a, c).await?;
    assert!(matches!(
        db.equip(a, c, 0, Some(rare.id.into()), None).await,
        Err(StoreError::InvalidItem)
    ));
    assert_eq!(db.build(a, c).await?.version, before.version);
    db.close().await?;
    Ok(())
}
