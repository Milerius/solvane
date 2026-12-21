//! Exercise the real SQLite writer, including a complete writer restart.
mod support;
use kernel::{AccountId, ClassId, MatchId, RegionId, dye_catalog::default_appearance};
use server_db::{CombatCredit, EncounterGrant};
use support::Database;

#[tokio::test]
async fn prior_crypt_rewards_replay_once_with_quest_prerequisites_and_inventory_bounds()
-> Result<(), Box<dyn std::error::Error>> {
    use auth::StoreError;
    let file = Database::new()?;
    let db = file.open()?;
    let (a, c) = db.create_guest(1, "Nia".into(), [0; 12], None).await?;
    let seats = vec![(c, a, CombatCredit::default())];
    let mut grant = EncounterGrant {
        room_id: db.reserve_room().await?,
        battle_id: MatchId(1),
        challenge_id: 0,
        challenge_status: 2,
        xp: 5,
        sunmarks: 7,
        region: RegionId::Valdoria,
        mob: 15,
    };
    let credit = Some("dawnbreak_crypt_clear");
    let before = db.character_sheet(a, c).await?;
    assert_eq!(
        db.settle_party(seats.clone(), grant, credit).await,
        Err(StoreError::InvalidTransaction)
    );
    assert_eq!(db.character_sheet(a, c).await?, before);
    grant.mob = 14;
    db.story_action(a, c, |h| {
        h.inventory.insert("cloak_rune_pack".into(), u32::MAX);
        Ok(())
    })
    .await?;
    let full = db.character_sheet(a, c).await?;
    assert_eq!(
        db.settle_party(seats.clone(), grant, credit).await,
        Err(StoreError::RewardOverflow)
    );
    assert_eq!(db.character_sheet(a, c).await?, full);
    db.story_action(a, c, |h| {
        h.inventory.remove("cloak_rune_pack");
        Ok(())
    })
    .await?;
    let first = db.settle_party(seats.clone(), grant, credit).await?;
    assert!(first[0].1);
    assert_eq!(first[0].0.inventory["cloak_rune_pack"], 1);
    db.close().await?;
    let db = file.open()?;
    assert_eq!(db.settle_party(seats.clone(), grant, credit).await?, first);
    grant.battle_id = MatchId(2);
    let again = db.settle_party(seats, grant, credit).await?;
    assert!(!again[0].1);
    assert_eq!(again[0].0.inventory["cloak_rune_pack"], 1);
    assert_eq!(again[0].0.kamas, first[0].0.kamas);
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn fourth_owner_failure_rolls_back_party_and_restart_replays_only_identical_terms()
-> Result<(), Box<dyn std::error::Error>> {
    let path = Database::new()?;
    let db = path.open()?;
    let mut seats = vec![];
    let mut before = vec![];
    for name in ["Nia", "Mira", "Orin", "Rin"] {
        let look = default_appearance(ClassId::AEGISWARDEN).to_bytes();
        let (a, c) = db.create_guest(0, name.into(), look, None).await?;
        before.push(db.character_sheet(a, c).await?);
        seats.push((
            c,
            a,
            CombatCredit {
                species: (1 << 7) | (1 << 8) | (1 << 9),
                archmonster: true,
                group: true,
                backstab: name == "Mira",
                challenge: true,
            },
        ));
    }
    let grant = EncounterGrant {
        room_id: db.reserve_room().await?,
        battle_id: MatchId(99),
        challenge_id: 0,
        challenge_status: 1,
        xp: 63,
        sunmarks: 25,
        region: RegionId::Valdoria,
        mob: 0,
    };
    let mut bad = seats.clone();
    bad[3].1 = AccountId(999);
    assert!(db.settle_party(bad, grant, None).await.is_err());
    for (i, &(c, a, _)) in seats.iter().enumerate() {
        assert_eq!(db.character_sheet(a, c).await?, before[i]);
    }
    let result = db.settle_party(seats.clone(), grant, None).await?;
    drop(db);
    let db = path.open()?;
    assert_eq!(db.settle_party(seats.clone(), grant, None).await?, result);
    assert!(
        db.settle_party(seats.clone(), EncounterGrant { xp: 64, ..grant }, None)
            .await
            .is_err()
    );
    for (i, &(c, a, _)) in seats.iter().enumerate() {
        let h = db.character_sheet(a, c).await?;
        assert_eq!(h, result[i].0);
        assert_eq!((h.xp, h.kamas), (before[i].xp + 63, before[i].kamas + 25));
        assert_ne!(h.inventory, before[i].inventory);
        let rows = db.achievements(a, c).await?;
        let unlocked = |id| {
            rows.iter()
                .any(|r| r.achievement.id == id && r.unlocked_at.is_some())
        };
        assert!(unlocked("sun_meadow") && unlocked("archmonster") && unlocked("group"));
        assert_eq!(unlocked("backstab"), i == 1);
        let claim = || db.claim_achievement(a, c, "archmonster".into());
        let (one, two) = tokio::join!(claim(), claim());
        let (one, two) = (one?, two?);
        assert_ne!(one.1, two.1);
        assert_eq!(one.0, two.0);
        assert_eq!(one.0.kamas, h.kamas + 30);
        assert!(
            db.achievements(a, c)
                .await?
                .iter()
                .any(|r| r.claimed && r.achievement.title == Some("Gilded Hunter"))
        );
    }
    Ok(())
}
