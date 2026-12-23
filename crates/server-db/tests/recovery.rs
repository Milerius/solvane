//! Real SQLite migrations, commit fences and deterministic party recovery.
#[path = "recovery/guards.rs"]
mod guards;
#[path = "recovery/migration.rs"]
mod migration;
#[path = "recovery/rollback.rs"]
mod rollback;
mod support;
use auth::StoreError;
use kernel::{AccountId, CharId, MatchId, RegionId};
use rusqlite::Connection;
use server_db::{BattleKey, BattleWrite, DbReactor, DropTerms, EncounterGrant};
use support::Database;
type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

#[tokio::test]
async fn final_wal_barrier_preserves_a_pinned_reader_and_replays_committed_changes() -> Result {
    let files = Database::new()?;
    let db = files.open()?;
    let (a, c) = db.create_guest(5, "Mira".into(), [0; 12], None).await?;
    let reader = Connection::open(files.path())?;
    reader.execute_batch("BEGIN")?;
    let epoch = || {
        reader.query_row("SELECT session_epoch FROM accounts", [], |r| {
            r.get::<_, u64>(0)
        })
    };
    assert_eq!(epoch()?, 0);
    db.record_harvest(a, c, "mat_ley_herb".into(), 1).await?;
    assert_eq!(db.revoke_sessions(a).await?, 1);
    db.close().await?;
    assert_eq!(epoch()?, 0);
    let db = files.open()?;
    assert_eq!(db.session_epoch(a).await?, 1);
    assert_eq!(db.character_sheet(a, c).await?.inventory["mat_ley_herb"], 1);
    reader.execute_batch("COMMIT")?;
    assert_eq!(epoch()?, 1);
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn legacy_database_migrates_identities_once_and_preserves_sessions_and_the_roster() -> Result
{
    let dir = Database::new()?;
    let db = dir.open()?;
    let (a, c) = db.create_guest(5, "Mira".into(), [0; 12], None).await?;
    db.revoke_sessions(a).await?;
    db.close().await?;
    let legacy = Connection::open(dir.path())?;
    legacy.execute_batch(
        "DROP TABLE account_identities;
        DROP TABLE active_battle_seats; DROP TABLE active_battles;
        UPDATE accounts SET google_sub='existing-sub' WHERE account_id=1;",
    )?;
    drop(legacy);
    for _ in 0..3 {
        let db = dir.open()?;
        let rows = db.identities(a).await?;
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].provider, "google");
        assert_eq!(rows[0].provider_subject, "existing-sub");
        assert_eq!(rows[0].linked_at_ms, 0);
        assert_eq!(db.session_epoch(a).await?, 1);
        assert_eq!(db.active_character(a).await?.id, c);
        assert_eq!(db.active_battles().await?, []);
        db.close().await?;
    }
    let sql = Connection::open(dir.path())?;
    let insert = |provider: &str, subject: &str, address: Option<&str>| {
        sql.execute("INSERT INTO account_identities(account_id,provider,provider_subject,wallet_address,linked_at_ms)
            VALUES(1,?,?,?,1)",rusqlite::params![provider,subject,address])
    };
    assert!(insert("google", "existing-sub", None).is_err());
    assert!(insert("missing", "sub", None).is_err());
    assert!(insert("privy", "did:privy:1", Some("0xdead")).is_err());
    let wallet = Some("0x1234567890123456789012345678901234567890");
    assert_eq!(insert("privy", "did:privy:1", wallet)?, 1);
    assert!(insert("privy", "did:privy:2", wallet).is_err());
    assert!(insert("google", "other", wallet).is_err());
    Ok(())
}

#[tokio::test]
async fn in_flight_session_cannot_write_after_revocation_or_upgrade() -> Result {
    let db = DbReactor::in_memory()?;
    let (a, c) = db.create_guest(1, "Mira".into(), [0; 12], None).await?;
    let mut notices = db.revocations();
    let old = db.for_session(a, 0);
    assert_eq!(old.session_epoch(a).await?, 0);
    db.upgrade_guest(a, "Mira".into(), None, "new-pass-001".into(), [23; 16])
        .await?;
    assert_eq!(notices.try_recv()?, (a, 1));
    assert_eq!(
        old.record_harvest(a, c, "mat_ley_herb".into(), 1).await,
        Err(StoreError::UnknownAccount)
    );
    assert_eq!(old.session_epoch(a).await, Err(StoreError::UnknownAccount));
    assert_eq!(
        db.authenticate_session("Mira".into(), "new-pass-001".into())
            .await?,
        (a, 1)
    );
    let active = db.for_session(a, 1);
    assert_eq!(active.revoke_sessions(a).await?, 2);
    assert_eq!(notices.try_recv()?, (a, 2));
    assert_eq!(
        active.revoke_sessions(a).await,
        Err(StoreError::UnknownAccount)
    );
    assert_eq!(
        db.reset_password(a, 1, "new-pass-001".into(), "next-pass-002".into(), [9; 16])
            .await,
        Err(StoreError::UnknownAccount)
    );
    assert_eq!(db.session_epoch(a).await?, 2);
    assert!(notices.try_recv().is_err());
    Ok(())
}

async fn setup(db: &DbReactor) -> Result<BattleWrite> {
    let (a, c) = db.create_guest(1, "Mira".into(), [0; 12], None).await?;
    let (b, d) = db.create_guest(2, "Aster".into(), [0; 12], None).await?;
    let key = BattleKey {
        room_id: db.reserve_room().await?,
        battle_id: MatchId(2),
    };
    Ok(BattleWrite {
        key,
        seats: vec![(c, a), (d, b)],
        checkpoint: "turn-1".into(),
    })
}

#[tokio::test]
async fn seat_conflicts_bad_checkpoints_and_partial_joins_rollback_the_entire_batch() -> Result {
    let dir = Database::new()?;
    let db = dir.open()?;
    let saved = setup(&db).await?;
    db.checkpoint_battles(vec![saved.clone()], vec![]).await?;
    for case in 0..9 {
        let mut bad = saved.clone();
        bad.checkpoint = "bad".into();
        match case {
            0 => bad.seats.clear(),
            1 => bad.seats[0].1 = AccountId(909),
            2 => bad.seats[1] = bad.seats[0],
            3 => bad.seats[1].0 = CharId(999),
            4 => bad.key.room_id = 0,
            5 => bad.key.battle_id = MatchId(0),
            6 => bad.checkpoint.clear(),
            7 => bad.checkpoint = "x".repeat(262_145),
            _ => bad.seats.resize(5, bad.seats[0]),
        }
        let mut earlier = saved.clone();
        earlier.checkpoint = "tentative".into();
        assert_eq!(
            db.checkpoint_battles(vec![earlier, bad], vec![]).await,
            Err(StoreError::InvalidTransaction)
        );
        assert_eq!(db.active_battles().await?[0].0, saved);
    }
    let mut rival = saved.clone();
    rival.key.battle_id = MatchId(6);
    assert_eq!(
        db.checkpoint_battles(vec![rival], vec![]).await,
        Err(StoreError::InvalidTransaction)
    );
    let admission = db
        .start_reserved_dungeon(Some(saved.key), vec![saved.seats[0]], |_, _| {
            Err::<(_, ()), _>(StoreError::UnknownCharacter)
        })
        .await;
    assert_eq!(admission, Err(StoreError::InvalidTransaction));
    let admission = db
        .start_reserved_dungeon(Some(saved.key), saved.seats.clone(), |_, _| {
            Err::<(_, ()), _>(StoreError::UnknownCharacter)
        })
        .await;
    assert_eq!(admission, Err(StoreError::UnknownCharacter));
    db.close().await?;
    let db = dir.open()?;
    assert_eq!(db.active_battles().await?[0].0, saved);
    db.checkpoint_battles(vec![], vec![saved.key]).await?;
    assert_eq!(db.active_battles().await?, []);
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn a_foreign_realm_seat_cannot_be_persisted_or_recovered() -> Result {
    let files = Database::new()?;
    let db = files.open()?;
    let row = setup(&db).await?;
    let conn = Connection::open(files.path())?;
    // A selected character has a composite (account, realm, character) foreign key.
    conn.execute(
        "DELETE FROM account_active_chars WHERE char_id=?",
        [row.seats[1].0.0],
    )?;
    let change = |realm: &str| {
        conn.execute(
            "UPDATE characters SET realm_id=?1 WHERE char_id=?2",
            rusqlite::params![realm, row.seats[1].0.0],
        )
    };
    assert_eq!(change("vespera")?, 1);
    assert_eq!(
        db.checkpoint_battles(vec![row.clone()], vec![]).await,
        Err(StoreError::InvalidTransaction)
    );
    assert_eq!(db.active_battles().await?, []);
    assert_eq!(change(auth::DEFAULT_REALM_ID)?, 1);
    db.checkpoint_battles(vec![row.clone()], vec![]).await?;
    assert_eq!(change("kaelis")?, 1);
    assert_eq!(
        db.active_battles().await,
        Err(StoreError::InvalidTransaction)
    );
    assert_eq!(change(auth::DEFAULT_REALM_ID)?, 1);
    assert_eq!(db.active_battles().await?[0].0, row);
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn victory_and_retirement_share_the_receipt_commit_and_paid_saves_cannot_return() -> Result {
    let db = DbReactor::in_memory()?;
    let row = setup(&db).await?;
    db.checkpoint_battles(vec![row.clone()], vec![]).await?;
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
    let mut corrupt = row.seats.clone();
    corrupt[1].1 = AccountId(999);
    assert!(db.settle_encounter(corrupt, grant).await.is_err());
    assert_eq!(db.active_battles().await?[0].0, row);
    let payout = db.settle_encounter(row.seats.clone(), grant).await?;
    assert_eq!(db.active_battles().await?, []);
    assert_eq!(db.settle_encounter(row.seats.clone(), grant).await?, payout);
    assert_eq!(
        db.checkpoint_battles(vec![row], vec![]).await,
        Err(StoreError::InvalidTransaction)
    );
    for h in payout {
        assert_eq!((h.kamas, h.xp), (25, 45));
    }
    Ok(())
}

#[tokio::test]
async fn malformed_persisted_epochs_and_profiles_never_authorize_or_emit_fences() -> Result {
    let files = Database::new()?;
    let db = files.open()?;
    let (a, _) = db.create_guest(5, "Mira".into(), [0; 12], None).await?;
    let mut notices = db.revocations();
    assert_eq!(
        db.session_epoch(AccountId(999)).await,
        Err(StoreError::UnknownAccount)
    );
    assert_eq!(
        db.session_epochs([a, AccountId(999)].into()).await?,
        [(a, 0)].into()
    );
    let conn = Connection::open(files.path())?;
    conn.execute("UPDATE accounts SET session_epoch='corrupt'", [])?;
    assert!(db.session_epoch(a).await.is_err());
    assert!(db.session_epochs([a].into()).await.is_err());
    assert!(db.revoke_sessions(a).await.is_err());
    conn.execute("UPDATE accounts SET session_epoch=-1", [])?;
    assert_eq!(db.session_epoch(a).await?, u64::MAX);
    assert_eq!(db.revoke_sessions(a).await, Err(StoreError::IdExhausted));
    assert!(notices.try_recv().is_err());
    conn.execute(
        "INSERT INTO account_identities(account_id,provider,provider_subject,linked_at_ms)
        VALUES(?1,'google','account','corrupt')",
        [a.0],
    )?;
    assert!(db.identities(a).await.is_err());
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn corrupted_content_heads_and_private_rolls_never_fall_back_to_current_terms() -> Result {
    let files = Database::new()?;
    let db = files.open()?;
    let row = setup(&db).await?;
    let terms = DropTerms {
        mob: 0,
        version: 1,
        digest: auth::crypto::sha256(b"test"),
        rates: [10_000; server_db::SOURCES.len()],
    };
    db.record_content(1, terms.digest, b"test".to_vec()).await?;
    db.admit_battle(row.clone(), terms).await?;
    let conn = Connection::open(files.path())?;
    conn.execute("UPDATE battle_drop_plans SET plan='{}'", [])?;
    assert!(db.battle_terms(row.key).await.is_err());
    conn.execute("UPDATE battle_drop_plans SET plan=x'ff'", [])?;
    assert!(db.battle_terms(row.key).await.is_err());
    conn.execute("UPDATE content_archives SET canonical='invalid'", [])?;
    assert!(db.content_archive(1, terms.digest).await.is_err());
    conn.execute_batch("PRAGMA foreign_keys=OFF; UPDATE content_versions SET digest=x'01';")?;
    assert_eq!(db.content_head().await, Err(StoreError::StorageUnavailable));
    conn.execute("UPDATE content_versions SET digest='invalid'", [])?;
    assert!(db.content_head().await.is_err());
    db.close().await?;
    Ok(())
}

async fn pinned_draw(files: &Database) -> Result<(BattleWrite, DropTerms, String)> {
    let db = files.open()?;
    let mut row = setup(&db).await?;
    let key = row.key;
    let mut terms = DropTerms {
        mob: 0,
        version: 5,
        digest: [42; 32],
        rates: [10_000; server_db::SOURCES.len()],
    };
    terms.rates[4] = 230;
    assert!(
        db.admit_battle(
            row.clone(),
            DropTerms {
                version: 0,
                ..terms
            }
        )
        .await
        .is_err()
    );
    assert_eq!(db.active_battles().await?, []);
    db.admit_battle(row.clone(), terms).await?;
    let plan = serde_json::json!({"terms":terms, "seed": ([9; 32])}).to_string();
    let conn = Connection::open(files.path())?;
    assert_eq!(
        conn.execute("UPDATE battle_drop_plans SET plan=?", [&plan])?,
        1
    );
    assert_eq!(
        db.battle_terms(key).await,
        Err(StoreError::StorageUnavailable)
    );
    conn.execute(
        "UPDATE active_battles SET plan_digest=?",
        [auth::crypto::sha256(plan.as_bytes())],
    )?;
    row.seats.reverse();
    row.checkpoint = "turn-2".into();
    assert!(
        db.admit_battle(
            row.clone(),
            DropTerms {
                version: 6,
                ..terms
            }
        )
        .await
        .is_err()
    );
    assert_eq!(db.active_battles().await?[0].0.checkpoint, "turn-1");
    db.checkpoint_battles(vec![row.clone()], vec![]).await?;
    db.close().await?;
    Ok((row, terms, plan))
}

#[tokio::test]
async fn personal_rolls_survive_reordering_failed_claims_restart_and_retries() -> Result {
    let files = Database::new()?;
    let (row, terms, plan) = pinned_draw(&files).await?;
    let key = row.key;
    let conn = Connection::open(files.path())?;
    conn.execute_batch("ALTER TABLE active_battles DROP COLUMN plan_digest;")?;
    let db = files.open()?;
    assert_eq!(db.battle_terms(key).await?, Some(terms));
    let grant = EncounterGrant {
        room_id: key.room_id,
        battle_id: key.battle_id,
        challenge_id: 0,
        challenge_status: 2,
        xp: 45,
        sunmarks: 25,
        region: RegionId::Valdoria,
        mob: 0,
    };
    assert_eq!(
        db.settle_encounter(row.seats.clone(), EncounterGrant { mob: 1, ..grant })
            .await,
        Err(StoreError::InvalidTransaction)
    );
    assert_eq!(
        db.settle_encounter(vec![row.seats[0]], grant).await,
        Err(StoreError::InvalidTransaction)
    );
    let original: String =
        conn.query_row("SELECT plan FROM battle_drop_plans", [], |r| r.get(0))?;
    assert_eq!(original, plan);
    conn.execute("DELETE FROM battle_drop_plans", [])?;
    assert_eq!(
        db.settle_encounter(row.seats.clone(), grant).await,
        Err(StoreError::StorageUnavailable)
    );
    conn.execute(
        "INSERT INTO battle_drop_plans SELECT room_id,battle_id,? FROM active_battles",
        [&plan],
    )?;
    let payout = db.settle_encounter(row.seats.clone(), grant).await?;
    assert_eq!(db.settle_encounter(row.seats.clone(), grant).await?, payout);
    assert_eq!(db.battle_terms(key).await?, None);
    for (c, a) in row.seats {
        let hero = db.character_sheet(a, c).await?;
        assert_eq!(
            hero.inventory.get("mat_tally_brass").copied(),
            (c == CharId(1)).then_some(1)
        );
    }
    db.close().await?;
    Ok(())
}
