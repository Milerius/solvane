//! Gameplay writes must survive as one transaction, including all party members.
use auth::{EquipSlot, StatKind, StoreError, find_item};
use kernel::{ClassId, RegionId, dye_catalog::default_appearance};
use server_db::DbReactor;

type Result = std::result::Result<(), Box<dyn std::error::Error>>;

#[tokio::test]
async fn island_harvest_validation_cannot_increment_or_overflow_the_mainland_patch() -> Result {
    let db = DbReactor::in_memory()?;
    let (a, c) = db.create_guest(5, "Mira".into(), [0; 12], None).await?;
    db.story_action(a, c, |h| {
        h.milestones.insert("span_patch_accepted".into(), 1);
        Ok(())
    })
    .await?;
    let current = db.character_sheet(a, c).await?;
    let herb = |site| db.record_harvest_at(a, c, "mat_ley_herb".into(), 1, site);
    for site in [0, 2, 32, 255] {
        assert_eq!(herb(Some(site)).await, Err(StoreError::InvalidTransaction));
    }
    assert_eq!(
        db.gather_sample(a, c, "weapon_practice_mallet").await,
        Err(StoreError::InvalidItem)
    );
    assert_eq!(db.character_sheet(a, c).await?, current);
    for site in [3, 31] {
        let row = herb(Some(site)).await?;
        assert!(!row.milestones.contains_key("span_patch_count"));
        assert_ne!(row.milestones["dawnbreak_gathered_sites"] & (1 << site), 0);
    }
    for n in 1..=4 {
        let row = herb(None).await?;
        assert_eq!(row.milestones["span_patch_count"], n.min(3));
        assert_eq!(row.milestones["harvest_total"], n + 2);
    }
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn loot_unlocks_gear_and_other_paths_cannot_bypass_ownership() -> Result {
    let db = DbReactor::in_memory()?;
    let look = default_appearance(ClassId::AEGISWARDEN).to_bytes();
    let (a, c) = db.create_guest(0, "Hero".into(), look, None).await?;
    let before = db.character_sheet(a, c).await?;
    let missing = "cloak_rune_pack";
    assert_eq!(
        db.equip_item(a, c, EquipSlot::Cloak, Some(missing.into()))
            .await,
        Err(StoreError::ItemNotOwned)
    );
    assert_eq!(
        db.update_character(a, c, "Rename".into(), look, Some([0, 1, 1, 3]))
            .await,
        Err(StoreError::ItemNotOwned)
    );
    assert_eq!(db.character_sheet(a, c).await?, before);
    for _ in 0..4 {
        let reply = db
            .award_party(vec![(c, a)], 0, 5, RegionId::Aethelwood)
            .await?;
        if reply[0].inventory.contains_key(missing) {
            break;
        }
    }
    db.story_action(a, c, |h| {
        h.level = 23;
        Ok(())
    })
    .await?;
    let item = find_item(missing).unwrap();
    let after = db
        .equip_item(a, c, EquipSlot::Cloak, Some(missing.into()))
        .await?;
    assert_eq!(after.equipment_bytes, [1, 1, 0, 3]);
    assert_eq!(after.stats.max_hp, 443);
    assert_eq!(after.stats.damage_pct, 0);
    // Practice Mallet excludes the tower, so the cloak is the only Bell piece.
    assert_eq!((after.stats.dodge, after.stats.root_pct), (21, 0));
    assert_eq!(
        db.equip_item(a, c, EquipSlot::Weapon, Some(item.id.into()))
            .await,
        Err(StoreError::InvalidItem)
    );
    let clear = db.equip_item(a, c, EquipSlot::Cloak, None).await?;
    assert_eq!(clear.stats.max_hp, 443);
    assert_eq!(clear.inventory[missing], 1);
    Ok(())
}

#[tokio::test]
async fn point_budget_and_charm_bonuses_match_combat() -> Result {
    let db = DbReactor::in_memory()?;
    let (a, c) = db
        .create_guest(1, "Hero".into(), [0; 12], Some([0; 4]))
        .await?;
    let victory = db
        .award_party(vec![(c, a)], 100, 20, RegionId::Valdoria)
        .await?;
    assert_eq!(victory[0].stats.unspent_points, 5);
    assert_eq!(
        db.allocate_stat(a, c, StatKind::Power, 6).await,
        Err(StoreError::InsufficientStatPoints)
    );
    db.allocate_stat(a, c, StatKind::Vitality, 3).await?;
    db.allocate_stat(a, c, StatKind::Power, 2).await?;
    let s = db
        .craft_charm(a, c, "sun_charm".into(), "order".into())
        .await?
        .stats;
    assert_eq!(
        (s.level, s.unspent_points, s.max_hp, s.damage_pct),
        (2, 0, 187, 7)
    );
    assert_eq!(db.combat_stats_for(a, c).await?, (2, s.combat_bonus));
    assert_eq!((s.combat_bonus.max_hp, s.combat_bonus.damage_pct), (35, 7));
    assert_eq!(
        db.allocate_stat(a, c, StatKind::Lock, 1).await,
        Err(StoreError::InsufficientStatPoints)
    );
    db.award_party(vec![(c, a)], 500, 0, RegionId::Solmere)
        .await?;
    for kind in [
        StatKind::Lock,
        StatKind::Dodge,
        StatKind::Solar,
        StatKind::Tide,
        StatKind::Gale,
        StatKind::Root,
    ] {
        db.allocate_stat(a, c, kind, 1).await?;
    }
    let s = db.character_sheet(a, c).await?.stats;
    assert_eq!(
        (
            s.lock,
            s.dodge,
            s.solar_pct,
            s.tide_pct,
            s.gale_pct,
            s.root_pct,
            s.unspent_points
        ),
        (47, 12, 2, 2, 2, 2, 4)
    );
    Ok(())
}

#[tokio::test]
async fn foreign_or_duplicate_member_rolls_back_whole_party() -> Result {
    let db = DbReactor::in_memory()?;
    let (owner, c) = db.create_guest(1, "One".into(), [0; 12], None).await?;
    let (other, d) = db.create_guest(2, "Two".into(), [0; 12], None).await?;
    let before = db.character_sheet(owner, c).await?;
    assert_eq!(
        db.award_party(vec![(c, owner), (d, owner)], 100, 60, RegionId::Valdoria)
            .await,
        Err(StoreError::UnknownCharacter)
    );
    assert!(
        db.award_party(vec![(c, owner), (c, owner)], 100, 60, RegionId::Valdoria)
            .await
            .is_err()
    );
    assert_eq!(db.character_sheet(owner, c).await?, before);
    assert_eq!(
        db.record_harvest(other, c, "mat_ley_herb".into(), 1).await,
        Err(StoreError::UnknownCharacter)
    );
    assert_eq!(
        db.record_harvest(owner, c, "helm_ranger_hood".into(), 1)
            .await,
        Err(StoreError::InvalidItem)
    );
    let winners = db
        .award_party(vec![(c, owner), (d, other)], 100, 60, RegionId::Valdoria)
        .await?;
    assert_eq!(winners.len(), 2);
    for w in winners {
        assert_eq!(w.milestones["battle_wins"], 1);
    }
    Ok(())
}

#[tokio::test]
async fn creation_cannot_grant_a_nonstarter_piece() -> Result {
    let db = DbReactor::in_memory()?;
    assert_eq!(
        db.create_guest(1, "Mira".into(), [0; 12], Some([0, 1, 1, 3]))
            .await,
        Err(StoreError::ItemNotOwned)
    );
    let (a, c) = db
        .create_guest(2, "Mira".into(), [0; 12], Some([1, 1, 1, 0]))
        .await?;
    assert_eq!(db.character_sheet(a, c).await?.inventory.len(), 5);
    assert_eq!(
        db.create_character_in_realm(
            a,
            1,
            "orelia".into(),
            "Lune".into(),
            [0; 12],
            Some([3, 3, 3, 3])
        )
        .await,
        Err(StoreError::ItemNotOwned)
    );
    assert_eq!(db.get_account(a).await?.characters.len(), 1);
    Ok(())
}

#[tokio::test]
async fn harvest_overflow_preserves_both_counters_and_milestones_never_regress() -> Result {
    let db = DbReactor::in_memory()?;
    let (a, c) = db.create_guest(1, "Mira".into(), [0; 12], None).await?;
    let before = db
        .record_harvest(a, c, "mat_ley_herb".into(), u32::MAX)
        .await?;
    assert_eq!(
        db.record_harvest(a, c, "mat_tide_pearl".into(), 1).await,
        Err(StoreError::RewardOverflow)
    );
    assert_eq!(db.character_sheet(a, c).await?, before);
    db.record_milestone(a, c, "bellkeeper_talk".into(), 2)
        .await?;
    let retry = db
        .record_milestone(a, c, "bellkeeper_talk".into(), 1)
        .await?;
    assert_eq!(retry.milestones["bellkeeper_talk"], 2);
    Ok(())
}
