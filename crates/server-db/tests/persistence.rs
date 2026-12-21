//! Disk lifecycle, roster isolation, legacy conversion and durable replies.
mod support;
use auth::{AccountStore, EquipSlot, StatKind, StoreError};
use kernel::{AccountId, CharId, RegionId};
use rusqlite::Connection;
use server_db::DbReactor;
use support::Database;

type Result = std::result::Result<(), Box<dyn std::error::Error>>;

#[tokio::test]
async fn normalized_roster_and_receipt_survive_reopen() -> Result {
    let files = Database::new()?;
    let db = files.open()?;
    let (a, c) = db
        .create_guest(u64::MAX, "Oak".into(), [0; 12], None)
        .await?;
    db.award_party(vec![(c, a)], 100, 35, RegionId::Valdoria)
        .await?;
    let receipt = db
        .craft_charm(a, c, "sun_charm".into(), "order".into())
        .await?;
    db.allocate_stat(a, c, StatKind::Vitality, 2).await?;
    db.record_harvest(a, c, "mat_ley_herb".into(), 7).await?;
    db.record_milestone(a, c, "bellkeeper_talk".into(), 1)
        .await?;
    db.equip_item(a, c, EquipSlot::Cloak, None).await?;
    db.update_character(a, c, "Oak II".into(), [0; 12], None)
        .await?;
    let away = db
        .create_character_in_realm(a, 1, "kaelis".into(), "Ash".into(), [0; 12], None)
        .await?;
    db.select_character(a, away).await?;
    let account = db.get_account(a).await?;
    let saved = db.character_sheet(a, c).await?;
    assert_eq!(
        (
            saved.inventory["mat_ley_herb"],
            saved.milestones["harvest_total"]
        ),
        (7, 7)
    );
    assert_eq!(saved.milestones["charm_forged"], 1);
    assert_eq!(saved.milestones["bellkeeper_talk"], 1);
    assert_eq!(saved.stats.allocated.vitality, 2);
    assert_ne!(saved, receipt);
    db.close().await?;
    let conn = Connection::open(files.path())?;
    let mode: String = conn.query_row("PRAGMA journal_mode", [], |row| row.get(0))?;
    assert_eq!(mode, "wal");
    assert_eq!(
        conn.query_row("SELECT COUNT(*) FROM tx_receipts", [], |r| r
            .get::<_, i64>(0))?,
        1
    );
    assert!(!conn.prepare("PRAGMA foreign_key_check")?.exists([])?);
    drop(conn);
    let db = files.open()?;
    assert_eq!(db.get_account(a).await?, account);
    assert_eq!(db.active_character(a).await?.id, away);
    assert_eq!(
        db.craft_charm(a, c, "amber_charm".into(), "order".into())
            .await?,
        receipt
    );
    assert_eq!(db.character_sheet(a, c).await?, saved);
    assert_eq!(
        db.create_character_in_realm(a, u64::MAX, "orelia".into(), "Retry".into(), [0; 12], None)
            .await?,
        c
    );
    db.delete_character(a, away, "Ash".into()).await?;
    db.close().await?;
    let db = files.open()?;
    db.select_realm(a, "kaelis".into(), true).await?;
    assert!(db.active_character(a).await?.id.0 > away.0);
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn legacy_migration_is_atomic_and_runs_once() -> Result {
    let files = Database::new()?;
    let legacy = files.path().with_file_name("accounts.json");
    let mut store = AccountStore::new();
    let a = store.create_guest()?;
    let c =
        store.create_character_with_equipment(a, u64::MAX, "Mira", [0; 12], Some([3, 3, 3, 3]))?;
    store.award_battle_reward(c, 100, u64::MAX, RegionId::Valdoria)?;
    let receipt = store.craft_recipe(a, c, "sun_charm", "old")?;
    store.save_atomic(&legacy)?;
    let mut rows: serde_json::Value = serde_json::from_slice(&std::fs::read(&legacy)?)?;
    let hero = rows[0]["characters"][0].as_object_mut().unwrap();
    for field in ["inventory", "milestones", "allocated_stats"] {
        hero.remove(field);
    }
    std::fs::write(&legacy, serde_json::to_vec(&rows)?)?;
    let db = DbReactor::open(files.path(), Some(legacy.clone()))?;
    let saved = db.character_sheet(a, c).await?;
    assert_eq!(saved.kamas, u64::MAX - 20);
    assert_eq!(saved.inventory["cloak_rune_pack"], 1);
    assert_eq!(
        db.craft_charm(a, c, "sun_charm".into(), "old".into())
            .await?,
        receipt
    );
    db.record_harvest(a, c, "mat_amber_shard".into(), 1).await?;
    db.close().await?;
    std::fs::write(&legacy, b"bad")?;
    let db = DbReactor::open(files.path(), Some(legacy))?;
    assert_eq!(
        db.character_sheet(a, c).await?.inventory["mat_amber_shard"],
        1
    );
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn login_upgrade_realm_selection_and_revocation() -> Result {
    let db = DbReactor::in_memory()?;
    let (owner, c) = db.create_guest(5, "Mira".into(), [0; 12], None).await?;
    let guest = db.get_account(owner).await?;
    let registered = db
        .upgrade_guest(
            owner,
            "First".into(),
            Some("me@example.net".into()),
            "password".into(),
            [1; 16],
        )
        .await?;
    assert_eq!(registered, owner);
    assert_eq!(
        db.authenticate_password("ME@example.net".into(), "password".into())
            .await?,
        owner
    );
    assert_eq!(
        db.get_account(owner).await?.session_epoch,
        guest.session_epoch + 1
    );
    let account = db
        .register_account("Other".into(), None, "password".into(), [2; 16])
        .await?;
    assert_eq!(
        db.register_account("oTHER".into(), None, "otherpass".into(), [3; 16])
            .await,
        Err(StoreError::UsernameTaken)
    );
    assert_eq!(db.revoke_sessions(account).await?, 1);
    db.set_preferred_realm(owner, "kaelis".into()).await?;
    assert_eq!(
        db.active_character(owner).await,
        Err(StoreError::UnknownCharacter)
    );
    db.select_character(owner, c).await?;
    assert_eq!(db.active_character(owner).await?.id, c);
    assert_eq!(
        db.character_sheet(AccountId(999), CharId(999)).await,
        Err(StoreError::UnknownAccount)
    );
    Ok(())
}

#[tokio::test]
async fn broken_import_never_publishes_a_partial_roster() -> Result {
    let files = Database::new()?;
    let legacy = files.path().with_file_name("accounts.json");
    let mut store = AccountStore::new();
    let first = store.create_guest()?;
    let second = store.create_guest()?;
    store.create_character(first, 1, "Oak", [0; 12])?;
    store.create_character(second, 2, "Ash", [0; 12])?;
    store.save_atomic(&legacy)?;
    let mut rows: serde_json::Value = serde_json::from_slice(&std::fs::read(&legacy)?)?;
    rows[1]["characters"][0]["inventory"] = serde_json::json!({"mat_ley_herb":1});
    std::fs::write(&legacy, serde_json::to_vec(&rows)?)?;
    assert!(DbReactor::open(files.path(), Some(legacy.clone())).is_err());
    store.save_atomic(&legacy)?;
    let db = DbReactor::open(files.path(), Some(legacy))?;
    assert_eq!(db.get_account(first).await?.characters.len(), 1);
    assert_eq!(db.get_account(second).await?.characters.len(), 1);
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn racing_craft_retries_debit_once_and_replay_after_restart() -> Result {
    let files = Database::new()?;
    let db = files.open()?;
    let (a, c) = db.create_guest(5, "Mira".into(), [0; 12], None).await?;
    db.award_party(vec![(c, a)], 0, 70, RegionId::Valdoria)
        .await?;
    let mut jobs = tokio::task::JoinSet::new();
    for _ in 0..32 {
        let client = db.clone();
        jobs.spawn(async move {
            client
                .craft_charm(a, c, "sun_charm".into(), "receipt".into())
                .await
        });
    }
    let replies = jobs.join_all().await;
    let original = replies[0].as_ref().unwrap();
    assert!(replies.iter().all(|r| r.as_ref() == Ok(original)));
    assert_eq!(original.kamas, 50);
    assert_eq!(original.processed_txs, ["receipt"]);
    assert_eq!(original.milestones["charm_forged"], 1);
    db.close().await?;
    let db = files.open()?;
    let replay = db
        .craft_charm(a, c, "sun_charm".into(), "receipt".into())
        .await?;
    assert_eq!(&replay, original);
    assert_eq!(db.character_sheet(a, c).await?, replay);
    db.close().await?;
    Ok(())
}
