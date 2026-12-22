//! Slot 11 ownership, bonuses, saved rides and the one-time stable migration.
mod support;
use auth::StoreError;
use kernel::{SpaceId, WorldPos, mount::Mount};
use rusqlite::Connection;
use server_db::{DbReactor, EquipmentOrder, SavedPosition};
use support::Database;
type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

#[tokio::test]
async fn slot_eleven_adds_and_removes_exact_mount_bonuses() -> Result {
    let db = DbReactor::in_memory()?;
    let (a, c) = db.create_guest(1, "Mira".into(), [0; 12], None).await?;
    let base = db.build(a, c).await?;
    assert_eq!((base.mount(), base.stalls()), (None, [true, false, false]));
    db.unlock_mounts(a, c).await?;
    for (mount, hp, speed, mastery) in [
        (Mount::SunStrider, 60, 20, 10),
        (Mount::ReefSkimmer, 80, 15, 15),
        (Mount::SkyDrake, 90, 25, 20),
    ] {
        let b = db.equip(a, c, 11, Some(mount.key().into()), None).await?;
        assert_eq!(b.mount(), Some(mount));
        assert_eq!(db.mount(a, c).await?, Some(mount));
        assert_eq!(b.sheet.stats.max_hp, base.sheet.stats.max_hp + hp);
        assert_eq!(b.initiative, base.initiative + speed);
        assert_eq!(b.grants.mastery, base.grants.mastery + mastery);
        assert_eq!(b.sheet.stats.gale_pct, base.sheet.stats.gale_pct + mastery);
        assert_eq!(b.sheet.equipment_bytes, base.sheet.equipment_bytes);
        assert_eq!(b.slots[..11], base.slots[..11]);
    }
    for (slot, key) in [(10, "sun_strider"), (11, "ring_echo"), (11, "sun_strider ")] {
        assert!(db.equip(a, c, slot, Some(key.into()), None).await.is_err());
    }
    let empty = db.equip(a, c, 11, None, None).await?;
    assert_eq!((empty.mount(), empty.grants), (None, base.grants));
    assert_eq!(db.mount(a, c).await?, None);
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn milestones_open_stalls_and_previews_never_claim_one() -> Result {
    let db = DbReactor::in_memory()?;
    let (a, c) = db.create_guest(1, "Mira".into(), [0; 12], None).await?;
    for (mount, quest, stalls) in [
        (Mount::ReefSkimmer, "quest_done:Q2.1", [true, true, false]),
        (Mount::SkyDrake, "quest_done:Q3.1", [true, true, true]),
    ] {
        let before = db.build(a, c).await?;
        let order = EquipmentOrder {
            slot: 11,
            key: Some(mount.key().into()),
            expected: Some(before.version),
            request: None,
            preview: true,
        };
        let trial = db.equipment_order(a, c, order, false).await?;
        assert!(trial.read_only);
        assert_eq!(trial.mount(), Some(mount));
        let after = db.build(a, c).await?;
        assert_eq!((after.version, after.slots), (before.version, before.slots));
        assert_eq!(after.sheet.inventory, before.sheet.inventory);
        let locked = db.equip(a, c, 11, Some(mount.key().into()), None).await;
        assert!(matches!(locked, Err(StoreError::ItemNotOwned)));
        db.story_action(a, c, move |h| {
            h.milestones.insert(quest.into(), 1);
            Ok(())
        })
        .await?;
        assert_eq!(db.build(a, c).await?.stalls(), stalls);
        let worn = db.equip(a, c, 11, Some(mount.key().into()), None).await?;
        assert_eq!(worn.sheet.inventory.get(mount.key()), Some(&1));
    }
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn an_older_roster_receives_one_strider_and_keeps_its_saved_ride() -> Result {
    let dir = Database::new()?;
    let db = dir.open()?;
    let (a, c) = db.create_guest(5, "Mira".into(), [0; 12], None).await?;
    db.close().await?;
    let sql = Connection::open(dir.path())?;
    sql.execute_batch(
        "DELETE FROM character_inventory WHERE item_id='sun_strider';
         ALTER TABLE character_positions DROP COLUMN mounted;",
    )?;
    let db = dir.open()?;
    assert_eq!(db.build(a, c).await?.sheet.inventory["sun_strider"], 1);
    db.equip(a, c, 11, Some("sun_strider".into()), None).await?;
    let mut pose = SavedPosition {
        space: SpaceId::Exterior,
        pos: WorldPos {
            x_mm: 1,
            y_mm: 2,
            z_mm: 3,
        },
        yaw_mrad: 4,
        attuned: 1,
        mounted: true,
    };
    db.save_positions(vec![(a, c, pose, 0)]).await?;
    db.close().await?;
    // The grant runs once. A later loss is not silently repaired.
    let db = dir.open()?;
    assert_eq!(db.position(a, c).await?, Some(pose));
    assert_eq!(db.mount(a, c).await?, Some(Mount::SunStrider));
    pose.mounted = false;
    db.save_positions(vec![(a, c, pose, 0)]).await?;
    assert_eq!(db.position(a, c).await?, Some(pose));
    db.close().await?;
    Ok(())
}

#[test]
fn earlier_travel_receipts_and_gear_receipts_decode_on_foot() -> Result {
    let old = r#"{"space":"Exterior","pos":{"x_mm":1,"y_mm":2,"z_mm":3},"yaw_mrad":4,"attuned":1}"#;
    assert!(!serde_json::from_str::<SavedPosition>(old)?.mounted);
    let grants = r#"{"max_hp":1,"lock":0,"dodge":0,"ap":0,"mp":0,"mastery":0,"elements":[0,0,0,0],"resist":[0,0,0,0],"riders":0}"#;
    let grants: kernel::paperdoll::Grants = serde_json::from_str(grants)?;
    assert_eq!((grants.max_hp, grants.initiative), (1, 0));
    Ok(())
}
