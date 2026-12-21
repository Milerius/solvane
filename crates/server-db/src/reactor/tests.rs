mod faults;
use super::*;
use tokio::task::JoinSet;

#[tokio::test]
async fn shutdown_fences_idle_clones_but_drains_already_queued_writes()
-> Result<(), Box<dyn std::error::Error>> {
    let db = DbReactor::in_memory()?;
    let (owner, _) = db.create_guest(5, "Mira".into(), [0; 12], None).await?;
    let mut events = db.revocations();
    let (arrived, ready) = oneshot::channel();
    let (release, gate) = oneshot::channel();
    let worker = db.clone();
    let held = tokio::spawn(async move {
        worker
            .read(move |_| {
                let _ = arrived.send(());
                gate.blocking_recv().unwrap();
                Ok(())
            })
            .await
    });
    ready.await?;
    let idle = db.clone();
    let queued = idle.revoke_sessions(owner);
    tokio::pin!(queued);
    tokio::select! {
        biased;
        _ = &mut queued => panic!("write passed the held writer"),
        () = std::future::ready(()) => {}
    }
    let closing = tokio::spawn(db.close());
    while !idle.0.capacity.is_closed() {
        tokio::task::yield_now().await;
    }
    assert_eq!(
        idle.session_epoch(owner).await,
        Err(StoreError::StorageUnavailable)
    );
    assert!(!closing.is_finished());
    let _ = release.send(());
    held.await??;
    closing.await??;
    assert_eq!(queued.await?, 1);
    assert_eq!(events.try_recv()?, (owner, 1));
    assert!(idle.clone().close().await.is_err());
    Ok(())
}

#[tokio::test]
async fn failed_commit_never_acknowledges_tentative_changes()
-> Result<(), Box<dyn std::error::Error>> {
    let db = DbReactor::in_memory()?;
    let (owner, id) = db.create_guest(5, "Mira".into(), [0; 12], None).await?;
    // A deferred foreign key violation succeeds until the outer COMMIT.
    let result = db
        .write(move |conn| {
            conn.execute_batch("PRAGMA defer_foreign_keys=ON;")?;
            conn.execute("UPDATE characters SET kamas=100 WHERE char_id=?", [id.0])?;
            conn.execute(
                "INSERT INTO character_inventory(char_id,item_id,quantity)
            VALUES(-1,'mat_ley_herb',1)",
                [],
            )?;
            Ok(())
        })
        .await;
    assert_eq!(result, Err(StoreError::StorageUnavailable));
    assert_eq!(db.character_sheet(owner, id).await?.kamas, 0);
    let saved = db
        .record_harvest(owner, id, "mat_ley_herb".into(), 1)
        .await?;
    assert_eq!(saved.inventory["mat_ley_herb"], 1);
    Ok(())
}

#[tokio::test]
async fn failed_outer_commit_does_not_publish_revocation() -> Result<(), Box<dyn std::error::Error>>
{
    let db = DbReactor::in_memory()?;
    let (owner, _) = db.create_guest(5, "Mira".into(), [0; 12], None).await?;
    let mut events = db.revocations();
    let aborted = db
        .identity_write(move |conn| {
            let epoch = crate::identities::revoke(conn, owner)?;
            conn.execute_batch(
                "PRAGMA defer_foreign_keys=ON;
            INSERT INTO character_inventory(char_id,item_id,quantity) VALUES(-1,'mat_ley_herb',1);",
            )?;
            Ok((epoch, Some((owner, epoch))))
        })
        .await;
    assert_eq!(aborted, Err(StoreError::StorageUnavailable));
    assert_eq!(db.session_epoch(owner).await?, 0);
    assert!(events.try_recv().is_err());
    assert_eq!(db.revoke_sessions(owner).await?, 1);
    assert_eq!(events.try_recv()?, (owner, 1));
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn one_bad_craft_isolated_from_nineteen_writes_in_one_batch()
-> Result<(), Box<dyn std::error::Error>> {
    let db = DbReactor::in_memory()?;
    let (a, c) = db.create_guest(1, "Mira".into(), [0; 12], None).await?;
    let before = db.metrics();
    let (arrived, ready) = oneshot::channel();
    let (release, gate) = oneshot::channel();
    let worker = db.clone();
    let held = tokio::spawn(async move {
        worker
            .read(move |_| {
                let _ = arrived.send(());
                gate.blocking_recv().unwrap();
                Ok(())
            })
            .await
    });
    ready.await?;
    let mut jobs = JoinSet::new();
    for n in 0..20 {
        let client = db.clone();
        jobs.spawn(async move {
            if n == 9 {
                let result = client
                    .craft_charm(a, c, "sun_charm".into(), "bad".into())
                    .await;
                assert_eq!(result, Err(StoreError::InsufficientFunds));
            } else {
                client
                    .record_harvest(a, c, "mat_ley_herb".into(), 1)
                    .await
                    .unwrap();
            }
        });
    }
    while db.0.capacity.available_permits() != CAPACITY - 20 {
        tokio::task::yield_now().await;
    }
    release.send(()).unwrap();
    held.await??;
    jobs.join_all().await;
    let after = db.metrics();
    assert_eq!(after.total_batches - before.total_batches, 2);
    assert_eq!(after.total_commands - before.total_commands, 21);
    let sheet = db.character_sheet(a, c).await?;
    assert_eq!(sheet.inventory["mat_ley_herb"], 19);
    assert_eq!(sheet.milestones["harvest_total"], 19);
    assert_eq!(sheet.processed_txs, Vec::<String>::new());
    Ok(())
}
