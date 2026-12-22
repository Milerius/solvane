use super::*;
use kernel::{MatchId, SpaceId, WorldPos};
use server_db::{SavedPosition, ShardLease, TravelOrder};

fn order(source: ShardLease) -> TravelOrder {
    TravelOrder {
        source,
        position: SavedPosition {
            space: SpaceId::Exterior,
            pos: WorldPos {
                x_mm: 19013,
                y_mm: 114,
                z_mm: -22057,
            },
            yaw_mrad: -1234,
            attuned: 3,
            mounted: false,
        },
        combat: None,
        visits: 2,
    }
}

#[tokio::test]
async fn exclusive_regional_writer_releases_on_drain_and_denies_foreign_rosters() -> Result {
    let files = Database::new()?;
    let open = || DbReactor::open_authoritative(files.path(), None);
    let primary = open()?;
    primary.bind_partition(Some("orelia")).await?;
    assert!(open().is_err());
    assert!(
        primary
            .create_guest_in_realm("vespera", 42, "Sora".into(), [0; 12], None)
            .await
            .is_err()
    );
    let owner = primary
        .create_guest(42, "Cora".into(), [0; 12], None)
        .await?;
    primary.close().await?;
    let recovered = open()?;
    recovered.bind_partition(Some("orelia")).await?;
    assert_eq!(recovered.active_character(owner.0).await?.id, owner.1);
    recovered.close().await?;
    Ok(())
}

#[tokio::test]
async fn simultaneous_crossings_are_single_owner_and_replay_only_identical_terms() -> Result {
    let files = Database::new()?;
    let db = files.open()?;
    db.bind_partition(Some("orelia")).await?;
    let (a, c) = db.create_guest(5, "Cora".into(), [0; 12], None).await?;
    db.story_action(a, c, |hero| {
        hero.inventory.insert("mat_tide_pearl".into(), 71);
        hero.milestones.insert("dawnbreak_sample_mask".into(), 2);
        Ok(())
    })
    .await?;
    let initial = db.claim_shard(a, c, 0, 1, 1).await?;
    let old = db.for_shard(initial);
    let req = order(initial);
    let (left, right) = tokio::join!(db.handoff(req, 2), db.handoff(req, 3));
    assert_ne!(left.is_ok(), right.is_ok());
    let receipt = left.or(right)?;
    let dest = receipt.lease.shard;
    assert_eq!(receipt.satchel, [0, 71, 0]);
    assert_eq!(receipt.samples, 2);
    assert_eq!(receipt.lease.generation, initial.generation + 1);
    let mut stale = req.position;
    stale.pos.x_mm += 50_000;
    db.save_checkpoints(vec![server_db::PositionCheckpoint {
        owner: a,
        saved: c,
        lease: Some(initial),
        position: stale,
        visits: 9,
    }])
    .await?;
    db.save_positions(vec![(a, c, stale, 9)]).await?;
    assert_eq!(db.position(a, c).await?, Some(req.position));
    assert_eq!(
        old.story_action(a, c, |hero| {
            hero.kamas += 100;
            Ok(())
        })
        .await,
        Err(StoreError::InvalidTransaction)
    );
    assert!(
        db.handoff(TravelOrder { visits: 99, ..req }, dest)
            .await
            .is_err()
    );
    assert!(db.claim_shard(a, c, 0, 1, 1).await.is_err());
    db.close().await?;
    let db = files.open()?;
    assert!(db.bind_partition(Some("kaelis")).await.is_err());
    assert!(db.bind_partition(None).await.is_err());
    db.bind_partition(Some("orelia")).await?;
    assert_eq!(db.handoff(req, dest).await?, receipt);
    assert_eq!(db.travel_receipt(initial).await?, receipt);
    assert_eq!(db.shard_lease(c).await?, Some(receipt.lease));
    assert_eq!(
        db.active_shard_leases(vec![initial, receipt.lease]).await?,
        [c].into()
    );
    let forged = ShardLease {
        epoch: 9,
        ..initial
    };
    assert!(db.travel_receipt(forged).await.is_err());
    let next = db.claim_shard(a, c, 0, dest, dest).await?;
    assert!(
        db.active_shard_leases(vec![receipt.lease])
            .await?
            .is_empty()
    );
    assert!(db.handoff(order(receipt.lease), 1).await.is_err());
    db.revoke_sessions(a).await?;
    assert!(db.active_shard_leases(vec![next]).await?.is_empty());
    assert!(db.handoff(order(next), 1).await.is_err());
    assert!(db.claim_shard(a, c, 0, dest, dest).await.is_err());
    assert_eq!(db.claim_shard(a, c, 1, dest, dest).await?.epoch, 1);
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn a_stale_party_member_rolls_back_both_debits_and_all_changes_then_abandon_restores_home()
-> Result {
    let db = DbReactor::in_memory()?;
    let seats = [
        replay_hero(&db, "Cora").await?,
        replay_hero(&db, "Milo").await?,
    ];
    let mut orders = vec![];
    for (id, owner) in seats {
        db.story_action(owner, id, |hero| {
            hero.inventory.insert("key_bell_belfry".into(), 1);
            Ok(())
        })
        .await?;
        let source = db.claim_shard(owner, id, 0, 5, 5).await?;
        orders.push(TravelOrder {
            combat: Some(MatchId(9)),
            ..order(source)
        });
    }
    let stage = move |run, _| {
        Ok((
            write(run, 1, BELFRY_DUNGEON, 1, RunEvent::Enter(seats.to_vec())),
            run,
        ))
    };
    let mut outdated = orders.clone();
    outdated[1].source.generation += 1;
    assert!(
        db.start_sharded_dungeon(None, seats.to_vec(), outdated, stage)
            .await
            .is_err()
    );
    for req in &orders {
        let s = req.source;
        assert_eq!(db.shard_lease(s.saved).await?, Some(s));
        assert_eq!(db.position(s.owner, s.saved).await?, None);
        assert!(db.travel_receipt(s).await.is_err());
        assert_eq!(
            db.character_sheet(s.owner, s.saved).await?.inventory["key_bell_belfry"],
            1
        );
    }
    let (run, receipts) = db
        .start_sharded_dungeon(None, seats.to_vec(), orders, stage)
        .await?;
    assert_eq!(run, 1);
    assert_eq!(receipts.len(), 2);
    for r in &receipts {
        assert_eq!(r.combat, Some(MatchId(9)));
        assert_eq!(r.lease.shard, -1);
        assert_eq!(db.shard_lease(r.lease.saved).await?, Some(r.lease));
    }
    db.save_dungeon(write(run, 2, BELFRY_DUNGEON, 1, RunEvent::Abandon))
        .await?;
    for r in receipts {
        let home = db.travel_receipt(r.lease).await?;
        assert_eq!(home.lease.shard, 5);
        assert_eq!(home.combat, None);
        assert_eq!(home.position, r.position);
        assert_eq!(db.shard_lease(r.lease.saved).await?, Some(home.lease));
    }
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn failed_receipt_insert_rolls_back_pose_version_and_owner_before_a_safe_retry() -> Result {
    let files = Database::new()?;
    let db = files.open()?;
    let (a, c) = db.create_guest(5, "Tera".into(), [0; 12], None).await?;
    let initial = db.claim_shard(a, c, 0, 1, 1).await?;
    let request = order(initial);
    let sql = rusqlite::Connection::open(files.path())?;
    let revision = || {
        sql.query_row(
            "SELECT version FROM characters WHERE char_id=?",
            [c.0],
            |r| r.get::<_, u64>(0),
        )
    };
    let before = revision()?;
    // This fires at the very last write, after preparing, saving and advancing the fence.
    sql.execute_batch(
        "CREATE TRIGGER reject_receipt BEFORE INSERT ON travel_receipt
         BEGIN SELECT RAISE(ABORT,'test receipt failure'); END;",
    )?;
    assert!(db.handoff(request, 2).await.is_err());
    assert_eq!(db.shard_lease(c).await?, Some(initial));
    assert!(db.travel_receipt(initial).await.is_err());
    assert_eq!(db.position(a, c).await?, None);
    assert_eq!(revision()?, before);
    sql.execute_batch("DROP TRIGGER reject_receipt")?;
    let receipt = db.handoff(request, 2).await?;
    assert_eq!(receipt.lease.generation, initial.generation + 1);
    assert_eq!(revision()?, receipt.version);
    assert_eq!(db.handoff(request, 2).await?, receipt);
    assert_eq!(revision()?, receipt.version);
    assert_eq!(db.position(a, c).await?, Some(request.position));
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn lease_and_receipt_recovery_use_index_lookups() -> Result {
    let files = Database::new()?;
    let db = files.open()?;
    let sql = rusqlite::Connection::open(files.path())?;
    for (table, query) in [
        (
            "character_lease",
            "SELECT account_id,epoch,lease,shard,home
            FROM character_lease WHERE char_id=10 AND prepared=0",
        ),
        (
            "travel_receipt",
            "SELECT receipt FROM travel_receipt WHERE realm_id=(
                SELECT realm_id FROM characters WHERE char_id=10 AND account_id=1
            ) AND char_id=10 AND source_lease=2",
        ),
        (
            "dungeon_seats",
            "SELECT run_id FROM dungeon_seats WHERE char_id=10 AND active=1",
        ),
    ] {
        let plan = sql
            .prepare(&format!("EXPLAIN QUERY PLAN {query}"))?
            .query_map([], |row| row.get::<_, String>(3))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        assert!(
            plan.iter()
                .any(|p| p.starts_with(&format!("SEARCH {table} "))),
            "{plan:?}"
        );
        assert!(!plan.iter().any(|p| p.starts_with("SCAN ")), "{plan:?}");
        println!("{plan:?}");
    }
    db.close().await?;
    Ok(())
}
