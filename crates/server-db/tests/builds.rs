//! Integration tests exercise the real writer and rollback path.
use kernel::{AccountId, CharId, paperdoll::Grants};
use server_db::{DbReactor, GEAR, PANOPLIES};
mod support;
type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

#[tokio::test]
async fn allocation_caps_and_an_unchanged_deck_never_increment_the_saved_version() -> Result {
    let (db, a, c) = fixture().await?;
    db.story_action(a, c, |h| {
        h.allocated_stats.unspent_points = 150;
        Ok(())
    })
    .await?;
    let b = db.build(a, c).await?;
    assert_eq!(db.set_deck(a, c, b.deck).await?.version, b.version);
    for (name, amount) in [("initiative", 20), ("solar", 50), ("root", 50)] {
        let success = db.invest(a, c, name.into(), amount).await?;
        let old = success.sheet.allocated_stats.unspent_points;
        assert!(db.invest(a, c, name.into(), 1).await.is_err());
        let next = db.build(a, c).await?;
        assert_eq!(next.sheet.allocated_stats.unspent_points, old);
        assert_eq!(next.version, success.version);
    }
    assert!(db.invest(a, c, "tide".into(), 1).await.is_err());
    let after = db.build(a, c).await?;
    assert_eq!(after.sheet.allocated_stats.unspent_points, 30);
    assert!(after.initiative >= b.initiative + 20);
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn busy_character_corrupt_order_and_exhausted_equipment_version_fail_atomically() -> Result {
    let file = support::Database::new()?;
    let db = file.open()?;
    let (a, c) = db.create_guest(1, "Mira".into(), [0; 12], None).await?;
    let order = || server_db::EquipmentOrder {
        slot: 2,
        key: None,
        expected: None,
        request: Some(1),
        preview: false,
    };
    let start = db.build(a, c).await?;
    assert!(db.equipment_order(a, c, order(), true).await.is_err());
    assert_eq!(db.build(a, c).await?.version, start.version);
    let result = db.equipment_order(a, c, order(), false).await?;
    assert_eq!(
        db.equipment_order(a, c, order(), true).await?.version,
        result.version
    );
    let conn = rusqlite::Connection::open(file.path())?;
    conn.execute(
        "UPDATE equipment_orders SET receipt=json_set(receipt,'$.slots[1]','not_real')",
        [],
    )?;
    assert!(db.equipment_order(a, c, order(), false).await.is_err());
    conn.execute("UPDATE characters SET version=?", [i64::MAX])?;
    assert!(
        db.equip(a, c, 2, Some("weapon_practice_mallet".into()), None)
            .await
            .is_err()
    );
    assert_eq!(db.build(a, c).await?.slots, result.slots);
    db.close().await?;
    Ok(())
}

async fn fixture() -> Result<(DbReactor, AccountId, CharId)> {
    let db = DbReactor::in_memory()?;
    let (a, c) = db
        .create_guest(5, "Mira".into(), [0; 12], Some([0; 4]))
        .await?;
    db.story_action(a, c, |h| {
        h.level = 45;
        for g in GEAR {
            h.inventory.insert(g.id.into(), 2);
        }
        Ok(())
    })
    .await?;
    Ok((db, a, c))
}

#[tokio::test]
async fn hands_unique_rings_relic_and_epic_are_atomic() -> Result {
    let (db, a, c) = fixture().await?;
    let wear = |slot, k: &str| db.equip(a, c, slot, Some(k.to_owned()), None);
    let board = wear(3, "offhand_pier_board").await?;
    let heavy = wear(2, "weapon_bell_hammer").await?;
    assert_eq!(heavy.slots[3], None);
    assert_eq!(heavy.sheet.inventory, board.sheet.inventory);
    assert!(wear(3, "offhand_pier_board").await.is_err());
    assert!(db.equip(a, c, 2, None, Some(board.version)).await.is_err());
    assert_eq!(db.build(a, c).await?.version, heavy.version);
    wear(2, "weapon_reed_rod").await?;
    wear(8, "ring_echo").await?;
    assert!(wear(9, "ring_echo").await.is_err());
    wear(9, "ring_stillness").await?;
    let chase = wear(4, "amulet_unrung_heart").await?;
    assert_eq!((chase.sheet.stats.ap, chase.sheet.stats.mp), (7, 4));
    assert!(wear(3, "offhand_bark_sun").await.is_err());
    assert!(wear(10, "charm_tideglass").await.is_err());
    assert!(wear(11, "ring_echo").await.is_err());
    let saved = db.build(a, c).await?;
    assert_eq!((saved.slots, saved.version), (chase.slots, chase.version));
    Ok(())
}

#[tokio::test]
async fn eight_panoplies_add_each_eligible_threshold_once() -> Result {
    assert_eq!(GEAR.len(), 44);
    assert_eq!(PANOPLIES.len(), 8);
    let mut fifth = 0;
    for (index, set) in PANOPLIES.iter().enumerate() {
        let (db, a, c) = fixture().await?;
        let mut total = Grants::default();
        for (i, piece) in GEAR
            .iter()
            .filter(|g| g.set == Some(index) && g.code != 14)
            .enumerate()
        {
            assert!(set.pieces.contains(&piece.id));
            let slot = if piece.code == 40 { 9 } else { piece.slot_id };
            let b = db
                .equip(a, c, usize::from(slot), Some(piece.id.to_owned()), None)
                .await?;
            total.add(piece.stats);
            if i >= 1 {
                total.add(set.thresholds[i - 1]);
            }
            assert_eq!(usize::from(b.counts[index]), i + 1);
            assert_eq!(b.grants, total, "{} at {}", set.name, i + 1);
            if i == 4 {
                fifth += 1;
            }
        }
        db.close().await?;
    }
    assert_eq!(fifth, 3);
    Ok(())
}

#[tokio::test]
async fn level_up_preserves_custom_slots_and_unlocked_badges() -> Result {
    let db = DbReactor::in_memory()?;
    let (a, c) = db.create_guest(5, "Mira".into(), [0; 12], None).await?;
    let h = db.build(a, c).await?;
    assert_eq!(h.sheet.inventory.len(), 5);
    assert_eq!(h.slots[2], Some("weapon_practice_mallet"));
    let mut custom = h.deck;
    custom.slots.swap(0, 9);
    db.set_deck(a, c, custom).await?;
    db.story_action(a, c, |h| {
        h.level = 18;
        Ok(())
    })
    .await?;
    let mut full = db.build(a, c).await?.deck;
    assert_eq!(full.slots[9], 32);
    full.passive_id = 129;
    full.slots[0] = 43;
    db.set_deck(a, c, full).await?;
    assert_eq!(db.build(a, c).await?.deck, full);
    Ok(())
}

#[tokio::test]
async fn heart_requires_paid_belfry_and_ten_tokens_and_cannot_be_duplicated() -> Result {
    let db = DbReactor::in_memory()?;
    let (a, c) = db.create_guest(5, "Mira".into(), [0; 12], None).await?;
    db.story_action(a, c, |h| {
        h.level = 25;
        h.inventory.insert("token_boss_relic".into(), 20);
        Ok(())
    })
    .await?;
    let order = |id| db.craft_order(a, c, "chase/amulet_unrung_heart".into(), 7, Some(id));
    assert!(order(1).await.is_err());
    db.story_action(a, c, |h| {
        h.milestones.insert("belfry_tier".into(), 1);
        Ok(())
    })
    .await?;
    let (paid, _) = order(1).await?;
    assert_eq!(paid.inventory["token_boss_relic"], 10);
    assert_eq!(paid.inventory["amulet_unrung_heart"], 1);
    assert_eq!(order(1).await?.0, paid);
    assert!(order(2).await.is_err());
    assert_eq!(db.character_sheet(a, c).await?.inventory, paid.inventory);
    Ok(())
}
