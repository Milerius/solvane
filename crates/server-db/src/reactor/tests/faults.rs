//! Faults below the SQL command boundary must never acknowledge a revoked token.
use super::*;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

#[tokio::test]
async fn mixed_batch_orders_epoch_reads_and_publishes_nothing_on_commit_failure() -> Result {
    for abort in [false, true] {
        let db = DbReactor::in_memory()?;
        let (owner, _) = db.create_guest(5, "Mira".into(), [0; 12], None).await?;
        let old = db.for_session(owner, 0);
        let mut events = db.revocations();
        let metrics = db.metrics();

        // Hold the writer so all five operations enter one drain in FIFO order.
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
        let before = old.session_epoch(owner);
        let revoke = db.identity_write(move |conn| {
            let epoch = crate::identities::revoke(conn, owner)?;
            if abort {
                conn.execute_batch(
                    "PRAGMA defer_foreign_keys=ON;
                     INSERT INTO character_inventory(char_id,item_id,quantity)
                     VALUES(-1,'mat_ley_herb',1);",
                )?;
            }
            Ok((epoch, Some((owner, epoch))))
        });
        let read = old.session_epoch(owner);
        let write = old.revoke_sessions(owner);
        let after = db.session_epoch(owner);
        tokio::pin!(before, revoke, read, write, after);
        tokio::select! {
            biased;
            _ = &mut before => panic!("early read"),
            _ = &mut revoke => panic!("early revoke"),
            _ = &mut read => panic!("early guarded read"),
            _ = &mut write => panic!("early guarded write"),
            _ = &mut after => panic!("early epoch"),
            () = std::future::ready(()) => {}
        }
        assert_eq!(db.0.capacity.available_permits(), CAPACITY - 5);
        assert_eq!(
            events.try_recv(),
            Err(broadcast::error::TryRecvError::Empty)
        );
        release.send(()).unwrap();
        held.await??;
        let replies = [
            before.await,
            revoke.await,
            read.await,
            write.await,
            after.await,
        ];
        assert_eq!(db.metrics().total_batches - metrics.total_batches, 2);
        assert_eq!(db.metrics().total_commands - metrics.total_commands, 6);
        if abort {
            assert!(
                replies
                    .iter()
                    .all(|r| *r == Err(StoreError::StorageUnavailable))
            );
            assert_eq!(db.session_epoch(owner).await?, 0);
        } else {
            let denied = Err(StoreError::UnknownAccount);
            assert_eq!(replies, [Ok(0), Ok(1), denied, denied, Ok(1)]);
            assert_eq!(events.try_recv()?, (owner, 1));
        }
        assert_eq!(
            events.try_recv(),
            Err(broadcast::error::TryRecvError::Empty)
        );
        db.clone().close().await?;
    }
    Ok(())
}

#[tokio::test]
async fn poisoned_writer_fails_closed_for_admission_and_shutdown() -> Result {
    let db = DbReactor::in_memory()?;
    let handle = db.clone();
    let crash = thread::spawn(move || {
        let _held = handle.0.writer.lock().unwrap();
        panic!("simulated admission failure");
    });
    assert!(crash.join().is_err());
    assert_eq!(
        db.revoke_sessions(AccountId(1)).await,
        Err(StoreError::StorageUnavailable)
    );
    assert_eq!(
        db.clone().close().await.unwrap_err().to_string(),
        "reactor unavailable"
    );
    // Only the fixture clears poison, so it can join the real writer.
    db.0.writer.clear_poison();
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn a_disconnected_worker_cannot_accept_or_report_a_successful_barrier() {
    let (sender, receiver) = mpsc::sync_channel(1);
    let (done, stopped) = oneshot::channel();
    drop(receiver);
    drop(done);
    let db = DbReactor(
        Arc::new(Handle {
            writer: Mutex::new(Some(Writer { sender, stopped })),
            capacity: Arc::new(Semaphore::new(1)),
            counters: Arc::default(),
            revocations: broadcast::channel(1).0,
        }),
        None,
        None,
    );
    let mut events = db.revocations();
    assert_eq!(
        db.revoke_sessions(AccountId(2)).await,
        Err(StoreError::StorageUnavailable)
    );
    assert_eq!(db.0.capacity.available_permits(), 1);
    assert_eq!(
        events.try_recv(),
        Err(broadcast::error::TryRecvError::Empty)
    );
    assert!(db.close().await.is_err());
}

#[test]
fn existing_unfinished_transaction_poisoning_a_batch_stops_the_worker() -> Result {
    let mut db = Connection::open_in_memory()?;
    db.execute_batch("CREATE TABLE state (i INTEGER); BEGIN; INSERT INTO state VALUES(1);")?;
    let (tx, rx) = mpsc::sync_channel(1);
    tx.send(DbCommand {
        write: true,
        execute: Box::new(|_| panic!("ran command inside failed outer transaction")),
    })?;
    drop(tx);
    let metrics = Counters::default();
    run(&mut db, &rx, &metrics);
    assert_eq!(metrics.commands.load(Relaxed), 0);
    assert_eq!(metrics.batches.load(Relaxed), 0);
    db.execute_batch("ROLLBACK")?;
    assert_eq!(
        db.query_row("SELECT COUNT(*) FROM state", [], |row| row.get::<_, u32>(0))?,
        0
    );
    Ok(())
}

#[tokio::test]
async fn malformed_credentials_and_io_errors_never_downgrade_to_guest_login() -> Result {
    let db = DbReactor::in_memory()?;
    let lost = db
        .read::<()>(|_| Err(io::Error::other("offline").into()))
        .await;
    assert_eq!(lost, Err(StoreError::StorageUnavailable));
    let domain = StoreError::UnknownAccount;
    assert_eq!(DbError::from(domain).to_string(), domain.to_string());
    let (owner, hero) = db.create_guest(5, "Mira".into(), [0; 12], None).await?;
    let before = db.get_account(owner).await?;
    let invalid = db
        .create_character_in_realm(
            owner,
            7,
            auth::DEFAULT_REALM_ID.into(),
            "NoGear".into(),
            [0; 12],
            Some([255; 4]),
        )
        .await;
    assert_eq!(invalid, Err(StoreError::InvalidAppearance));
    assert_eq!(db.get_account(owner).await?, before);
    assert_eq!(db.active_character(owner).await?.id, hero);
    db.write(|sql| {
        sql.execute_batch(
            "CREATE TEMP VIEW accounts AS SELECT -1 AS account_id, 'mira' AS username_key,
            NULL AS email_key, 'x' AS password_hash, 0 AS session_epoch",
        )?;
        Ok(())
    })
    .await?;
    let invalid = db
        .authenticate_session("Mira".into(), "ignored".into())
        .await;
    assert_eq!(invalid, Err(StoreError::StorageUnavailable));
    db.close().await?;
    Ok(())
}
