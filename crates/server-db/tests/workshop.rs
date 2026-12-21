//! Exercise the writer, including post-inventory failures and legacy WAL upgrades.
mod support;
use auth::{EquipSlot, StoreError};

use server_db::{DbReactor, EQUIPMENT_SETS, WORKSHOP_RECIPES};
use support::Database;
type Result = std::result::Result<(), Box<dyn std::error::Error>>;

#[tokio::test]
async fn existing_wal_migrates_and_keeps_professions_on_reopen() -> Result {
    let files = Database::new()?;
    let db = files.open()?;
    let (a, c) = db.create_guest(1, "Mira".into(), [0; 12], None).await?;
    let original = db.character_sheet(a, c).await?;
    db.close().await?;
    let conn = rusqlite::Connection::open(files.path())?;
    conn.execute_batch("DROP TABLE character_professions")?;
    let mode: String = conn.query_row("PRAGMA journal_mode", [], |row| row.get(0))?;
    assert_eq!(mode, "wal");
    drop(conn);
    let db = files.open()?;
    assert_eq!(db.character_sheet(a, c).await?, original);
    assert!(
        db.professions(a, c)
            .await?
            .iter()
            .all(|p| p.level == 1 && p.xp == 0)
    );
    db.gather_sample(a, c, "mat_ley_herb").await?;
    assert_eq!(
        db.gather_sample(a, c, "mat_ley_herb").await,
        Err(StoreError::AlreadyUnlocked)
    );
    for _ in 0..5 {
        db.record_harvest(a, c, "mat_ley_herb".into(), 1).await?;
    }
    db.record_harvest_at(a, c, "mat_tide_pearl".into(), 2, Some(3))
        .await?;
    let (_, job) = db.craft(a, c, "tonic_sundew".into(), 0).await?;
    assert_eq!((job.profession_id, job.xp), (1, 40));
    let jobs = db.professions(a, c).await?;
    assert_eq!((jobs[0].level, jobs[0].xp), (2, 40));
    db.close().await?;
    let db = files.open()?;
    assert_eq!(db.professions(a, c).await?, jobs);
    assert_eq!(db.character_sheet(a, c).await?.inventory["tonic_sundew"], 1);
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn protected_samples_wrong_owner_and_racing_crafts_never_overspend() -> Result {
    let db = DbReactor::in_memory()?;
    let (a, c) = db.create_guest(1, "Oak".into(), [0; 12], None).await?;
    let (other, _) = db.create_guest(2, "Elm".into(), [0; 12], None).await?;
    let craft = || db.craft(a, c, "tonic_sundew".into(), 0);
    db.gather_sample(a, c, "mat_tide_pearl").await?;
    let before = db.record_harvest(a, c, "mat_ley_herb".into(), 2).await?;
    assert_eq!(craft().await, Err(StoreError::ItemNotOwned));
    assert_eq!(db.character_sheet(a, c).await?, before);
    assert_eq!(db.professions(a, c).await?[1].xp, 0);
    db.record_harvest(a, c, "mat_tide_pearl".into(), 1).await?;
    assert_eq!(
        db.craft(other, c, "tonic_sundew".into(), 0).await,
        Err(StoreError::UnknownCharacter)
    );
    assert_eq!(
        db.craft(a, c, "tonic_sundew".into(), 1).await,
        Err(StoreError::UnknownRecipe)
    );
    let (left, right) = tokio::join!(craft(), craft());
    assert_eq!(usize::from(left.is_ok()) + usize::from(right.is_ok()), 1);
    let sheet = db.character_sheet(a, c).await?;
    assert_eq!(sheet.inventory["tonic_sundew"], 1);
    assert_eq!(sheet.inventory["mat_tide_pearl"], 1);
    assert!(!sheet.inventory.contains_key("mat_ley_herb"));
    assert_eq!(db.professions(a, c).await?[1].xp, 40);
    Ok(())
}

#[tokio::test]
async fn all_recipes_and_equipped_thresholds_match_catalog() -> Result {
    let db = DbReactor::in_memory()?;
    let (a, c) = db
        .create_guest(1, "Mira".into(), [0; 12], Some([0; 4]))
        .await?;
    for mat in ["mat_ley_herb", "mat_tide_pearl", "mat_amber_shard"] {
        db.record_harvest(a, c, mat.into(), 60).await?;
    }
    for _ in 0..2 {
        db.record_harvest(a, c, "mat_ley_herb".into(), 1).await?;
    }
    let mut stations = 0_u8;
    for r in WORKSHOP_RECIPES {
        let before = db.character_sheet(a, c).await?.inventory;
        let (sheet, job) = db.craft(a, c, r.recipe_id.into(), r.station_id).await?;
        assert_eq!(job.profession_id, r.profession_id);
        for (mat, qty) in r.ingredients {
            assert_eq!(before[mat] - sheet.inventory[mat], qty);
        }
        assert_eq!(
            sheet.inventory[r.output],
            before.get(r.output).copied().unwrap_or_default() + 1
        );
        stations |= 1 << r.station_id;
    }
    assert_eq!(stations, 127);
    db.story_action(a, c, |h| {
        h.level = 45;
        Ok(())
    })
    .await?;
    for (index, set) in EQUIPMENT_SETS.iter().enumerate() {
        for slot in EquipSlot::ALL {
            db.equip_item(a, c, slot, None).await?;
        }
        for key in set.pieces {
            let item = auth::find_item(key).ok_or("missing set piece")?;
            let slot = item.slot.ok_or("no socket")?;
            if index == 2 && slot == EquipSlot::Offhand {
                assert!(db.equip_item(a, c, slot, Some(key.into())).await.is_err());
                continue;
            }
            let sheet = db.equip_item(a, c, slot, Some(key.into())).await?;
            assert_eq!(db.character_sheet(a, c).await?, sheet);
        }
        let build = db.build(a, c).await?;
        assert_eq!(build.counts[index], if index == 2 { 2 } else { 3 });
        assert_eq!(build.sheet.stats.mp, 3 + u8::from(index < 2));
        assert_eq!(build.sheet.stats.ap, 6 + u8::from(index == 3));
    }
    Ok(())
}
