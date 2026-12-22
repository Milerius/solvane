use super::*;

#[tokio::test]
async fn uncommitted_battles_and_duplicate_owners_have_no_live_payout_path() -> Result {
    let files = Database::new()?;
    let db = files.open()?;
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
    let seats = row
        .seats
        .iter()
        .map(|&(id, a)| (id, a, server_db::CombatCredit::default()))
        .collect::<Vec<_>>();
    assert_eq!(
        db.settle_reserved_party(seats.clone(), grant, None).await,
        Err(StoreError::InvalidTransaction)
    );
    db.checkpoint_battles(vec![row.clone()], vec![]).await?;
    for invalid in [vec![], vec![seats[0]; 2], vec![seats[0]; 5]] {
        assert_eq!(
            db.settle_party(invalid, grant, None).await,
            Err(StoreError::InvalidTransaction)
        );
    }
    for bad in [
        EncounterGrant {
            challenge_status: 3,
            ..grant
        },
        EncounterGrant {
            challenge_id: 6,
            ..grant
        },
    ] {
        assert_eq!(
            db.settle_party(seats.clone(), bad, None).await,
            Err(StoreError::InvalidTransaction)
        );
    }
    let sql = Connection::open(files.path())?;
    sql.execute_batch(
        "DELETE FROM account_active_chars WHERE char_id=2;
        UPDATE characters SET account_id=1,request_id=42 WHERE char_id=2;",
    )?;
    assert_eq!(
        db.active_battles().await,
        Err(StoreError::InvalidTransaction)
    );
    sql.execute("UPDATE characters SET account_id=2 WHERE char_id=2", [])?;
    sql.execute_batch("INSERT INTO encounter_receipts VALUES(2,1,2,0,2,45,25)")?;
    assert_eq!(
        db.settle_party(seats, grant, None).await,
        Err(StoreError::InvalidTransaction)
    );
    assert_eq!(db.character_sheet(AccountId(1), CharId(1)).await?.xp, 0);
    assert_eq!(db.active_battles().await?[0].0, row);
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn checkpoint_reads_reject_unknown_spaces_and_foreign_accounts_after_a_restart() -> Result {
    let files = Database::new()?;
    let db = files.open()?;
    let (a, c) = db.create_guest(5, "Mira".into(), [0; 12], None).await?;
    let pose = server_db::SavedPosition {
        space: kernel::SpaceId::ShrineInterior,
        pos: kernel::WorldPos {
            x_mm: 500,
            y_mm: 30,
            z_mm: -50,
        },
        yaw_mrad: 1157,
        attuned: 3,
        mounted: false,
    };
    db.save_positions(vec![(a, c, pose, 0)]).await?;
    db.close().await?;
    let db = files.open()?;
    assert_eq!(db.position(AccountId(99), c).await?, None);
    assert_eq!(db.position(a, c).await?, Some(pose));
    Connection::open(files.path())?.execute("UPDATE character_positions SET space_id=255", [])?;
    assert_eq!(db.position(a, c).await, Err(StoreError::StorageUnavailable));
    db.close().await?;
    Ok(())
}
