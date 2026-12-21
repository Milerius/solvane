//! Exercise real reactor savepoints, persistent seats and postcommit chest reads.
#[path = "dungeon/drops.rs"]
mod drops;
#[path = "dungeon/guards.rs"]
mod guards;
#[path = "dungeon/handoffs.rs"]
mod handoffs;
mod support;
use auth::StoreError;
use kernel::{
    AccountId, CharId,
    dungeon::{BELFRY_DUNGEON, SILENT_CRYPT, key},
};
use server_db::{DbReactor, DungeonWrite, EQUIPMENT_SETS, RunEvent, dungeon_access};
use support::Database;

type Result = std::result::Result<(), Box<dyn std::error::Error>>;

fn write(run: u64, rev: u64, mob: u8, tier: u8, event: RunEvent) -> DungeonWrite {
    DungeonWrite {
        run,
        revision: rev,
        mob,
        tier,
        room: if matches!(event, RunEvent::Victory | RunEvent::Clear { .. }) {
            3
        } else {
            1
        },
        checkpoint: format!("board-{rev}"),
        event,
    }
}

async fn replay_hero(
    db: &DbReactor,
    name: &str,
) -> std::result::Result<(CharId, AccountId), StoreError> {
    let (a, c) = db
        .create_guest(1, name.into(), [0; 12], Some([0; 4]))
        .await?;
    db.story_action(a, c, |h| {
        h.level = 9;
        for flag in [
            "dawnbreak_crypt_clear",
            "belfry_cleared",
            "quest_done:Q1.3",
            "quest_done:Q2.2",
            "quest_done:Q2.4",
            "quest_done:Q3.1",
        ] {
            h.milestones.insert(flag.into(), 1);
        }
        Ok(())
    })
    .await?;
    Ok((c, a))
}

#[tokio::test]
async fn both_gates_require_unlocks_debit_once_and_pay_the_scaled_chest_once() -> Result {
    let db = DbReactor::in_memory()?;
    for (mob, name, base) in [(SILENT_CRYPT, "Oak", 120), (BELFRY_DUNGEON, "Elm", 300)] {
        let (c, a) = replay_hero(&db, name).await?;
        let key = key(mob).ok_or("unknown dungeon")?;
        let enter = |run, tier| write(run, 1, mob, tier, RunEvent::Enter(vec![(c, a)]));
        let before = db.character_sheet(a, c).await?;
        assert_eq!(
            db.save_dungeon(enter(99, 1)).await,
            Err(StoreError::ItemNotOwned)
        );
        assert_eq!(db.character_sheet(a, c).await?, before);
        assert!(db.active_dungeon(a, c).await?.is_none());
        db.story_action(a, c, move |h| {
            h.inventory.insert(key.into(), 4);
            Ok(())
        })
        .await?;
        assert!(db.save_dungeon(enter(99, 2)).await.is_err());
        let mut tokens = 0;
        for (tier, pct) in [(1, 140), (2, 175), (3, 210)] {
            let run = u64::from(mob) * 10 + u64::from(tier);
            let before = db.character_sheet(a, c).await?;
            assert_eq!(dungeon_access(&before, mob).ok_or("access")?.max_tier, tier);
            db.save_dungeon(enter(run, tier)).await?;
            db.save_dungeon(enter(run, tier)).await?;
            assert_eq!(
                db.character_sheet(a, c).await?.inventory[key],
                before.inventory[key] - 1
            );
            let victory = || write(run, 2, mob, tier, RunEvent::Victory);
            db.save_dungeon(victory()).await?;
            let paid = db.character_sheet(a, c).await?;
            db.save_dungeon(victory()).await?;
            assert_eq!(paid, db.character_sheet(a, c).await?);
            let chest = db.last_chest(a, c).await?.ok_or("no chest")?;
            assert_eq!(chest.xp, base * pct / 100);
            let mut expected = db.active_character(a).await?;
            expected.level = before.level;
            expected.xp = before.xp;
            expected.kamas = before.kamas;
            expected.award_quest_reward(base * pct / 100, u64::from(40 * pct / 100))?;
            assert_eq!(
                (paid.level, paid.xp, paid.kamas),
                (expected.level, expected.xp, expected.kamas)
            );
            assert_eq!(paid.seals, before.seals);
            tokens += u32::from(tier);
            assert_eq!(paid.inventory["token_boss_relic"], tokens);
            if tier >= 2 {
                for ingredient in ["mat_resonant_pearl", "mat_chiming_amber"] {
                    assert_eq!(paid.inventory[ingredient], u32::from(tier - 1));
                }
            }
            if tier == 3 {
                assert!(
                    EQUIPMENT_SETS[3]
                        .pieces
                        .iter()
                        .any(|k| paid.inventory.contains_key(*k)
                            && !before.inventory.contains_key(*k))
                );
            }
        }
        db.story_action(a, c, |h| {
            for p in EQUIPMENT_SETS[3].pieces {
                h.inventory.insert(p.into(), 1);
            }
            Ok(())
        })
        .await?;
        let run = 1000 + u64::from(mob);
        db.save_dungeon(enter(run, 3)).await?;
        db.save_dungeon(write(run, 2, mob, 3, RunEvent::Victory))
            .await?;
        assert_eq!(
            db.character_sheet(a, c).await?.inventory["token_boss_relic"],
            tokens + 4
        );
    }
    Ok(())
}

#[tokio::test]
async fn party_shortage_rolls_back_first_member_and_each_drink_survives_restart() -> Result {
    let files = Database::new()?;
    let db = files.open()?;
    let (a, oa) = replay_hero(&db, "Cedar").await?;
    let (b, ob) = replay_hero(&db, "Larch").await?;
    let key = "key_bell_belfry";
    let enter = || {
        write(
            1,
            1,
            BELFRY_DUNGEON,
            1,
            RunEvent::Enter(vec![(a, oa), (b, ob)]),
        )
    };
    db.story_action(oa, a, move |h| {
        h.inventory.insert(key.into(), 1);
        Ok(())
    })
    .await?;
    let before = db.character_sheet(oa, a).await?;
    assert_eq!(
        db.save_dungeon(enter()).await,
        Err(StoreError::ItemNotOwned)
    );
    assert_eq!(before, db.character_sheet(oa, a).await?);
    db.story_action(ob, b, move |h| {
        h.inventory.insert(key.into(), 1);
        h.inventory.insert("tonic_saltleaf".into(), 2);
        Ok(())
    })
    .await?;
    db.save_dungeon(enter()).await?;
    let drink = |rev, id, code| write(1, rev, BELFRY_DUNGEON, 1, RunEvent::Drink(id, code));
    assert_eq!(
        db.save_dungeon(drink(2, a, 1)).await,
        Err(StoreError::ItemNotOwned)
    );
    assert_eq!(db.active_dungeon(oa, a).await?.as_deref(), Some("board-1"));
    db.story_action(oa, a, |h| {
        h.inventory.insert("tonic_sundew".into(), 1);
        Ok(())
    })
    .await?;
    db.save_dungeon(drink(2, a, 1)).await?;
    db.save_dungeon(drink(3, b, 16)).await?;
    db.close().await?;
    let db = files.open()?;
    assert_eq!(db.active_dungeon(ob, b).await?.as_deref(), Some("board-3"));
    assert!(db.save_dungeon(drink(4, b, 16)).await.is_err());
    assert_eq!(
        db.character_sheet(ob, b).await?.inventory["tonic_saltleaf"],
        1
    );
    assert!(
        !db.character_sheet(oa, a)
            .await?
            .inventory
            .contains_key("tonic_sundew")
    );
    db.save_dungeon(write(1, 4, BELFRY_DUNGEON, 1, RunEvent::Victory))
        .await?;
    for (c, o) in [(a, oa), (b, ob)] {
        let paid = db.character_sheet(o, c).await?;
        assert!(!paid.inventory.contains_key(key));
        assert_eq!(paid.inventory["token_boss_relic"], 1);
        assert!(db.active_dungeon(o, c).await?.is_none());
    }
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn three_aliases_saltleaf_level_and_stable_order_receipts() -> Result {
    let db = DbReactor::in_memory()?;
    let (a, c) = db.create_guest(1, "Pine".into(), [0; 12], None).await?;
    for mat in ["mat_ley_herb", "mat_tide_pearl", "mat_amber_shard"] {
        db.record_harvest(a, c, mat.into(), 40).await?;
    }
    let before = db.character_sheet(a, c).await?;
    assert!(db.craft(a, c, "tonic_saltleaf".into(), 6).await.is_err());
    assert_eq!(before, db.character_sheet(a, c).await?);
    for _ in 0..2 {
        db.record_harvest(a, c, "mat_ley_herb".into(), 1).await?;
    }
    for (station, item) in [
        (7, "key_silent_crypt"),
        (7, "key_bell_belfry"),
        (8, "tonic_saltleaf"),
        (9, "cloak_rune_pack"),
    ] {
        let (sheet, _) = db.craft(a, c, item.into(), station).await?;
        assert!(sheet.inventory.contains_key(item));
        assert_eq!(
            db.craft(a, c, item.into(), if station == 7 { 8 } else { 7 })
                .await,
            Err(StoreError::UnknownRecipe)
        );
    }
    let order = || db.craft_order(a, c, "tonic_saltleaf".into(), 6, Some(u64::MAX));
    let first = order().await?;
    assert_eq!(first, order().await?);
    assert_eq!(
        db.character_sheet(a, c).await?.inventory["tonic_saltleaf"],
        2
    );
    assert_eq!(db.professions(a, c).await?[0].xp, 80);
    assert!(
        db.craft_order(a, c, "tonic_sundew".into(), 8, Some(u64::MAX))
            .await
            .is_err()
    );
    Ok(())
}

#[tokio::test]
async fn crypt_story_and_legacy_challenge_share_one_first_clear() -> Result {
    let db = DbReactor::in_memory()?;
    let (a, c) = db.create_guest(1, "Birch".into(), [0; 12], None).await?;
    db.story_action(a, c, |hero| {
        hero.level = 4;
        Ok(())
    })
    .await?;
    let grant = server_db::QuestGrant {
        id: "dawnbreak_crypt_clear",
        milestone_id: "dawnbreak_crypt_clear",
        prereq: None,
        xp_reward: 125,
        sunmarks_reward: 40,
    };
    let story = |run| write(run, 1, SILENT_CRYPT, 0, RunEvent::Enter(vec![(c, a)]));
    db.save_dungeon(story(1)).await?;
    assert!(db.complete_quest(a, c, grant, |_| Ok(())).await.is_err());
    db.save_dungeon(write(1, 2, SILENT_CRYPT, 0, RunEvent::Victory))
        .await?;
    let paid = db.character_sheet(a, c).await?;
    assert_eq!(paid.inventory["cloak_rune_pack"], 1);
    assert!(!db.complete_quest(a, c, grant, |_| Ok(())).await?.1);
    assert!(db.save_dungeon(story(2)).await.is_err());
    assert_eq!(paid, db.character_sheet(a, c).await?);
    Ok(())
}

#[tokio::test]
async fn chest_materials_fill_only_recipe_shortfalls_after_sample_reservation() -> Result {
    let db = DbReactor::in_memory()?;
    let (a, c) = db.create_guest(1, "Maple".into(), [0; 12], None).await?;
    db.story_action(a, c, |h| {
        h.milestones.insert("dawnbreak_sample_mask".into(), 6);
        for id in [
            "mat_chiming_amber",
            "mat_resonant_pearl",
            "mat_amber_shard",
            "mat_tide_pearl",
        ] {
            h.inventory.insert(
                id.into(),
                if id == "mat_amber_shard" || id == "mat_tide_pearl" {
                    2
                } else {
                    3
                },
            );
        }
        Ok(())
    })
    .await?;
    let (h, _) = db.craft(a, c, "key_silent_crypt".into(), 7).await?;
    assert_eq!(h.inventory["mat_chiming_amber"], 2);
    assert_eq!(h.inventory["mat_resonant_pearl"], 3);
    assert_eq!(h.inventory["mat_amber_shard"], 1);
    assert_eq!(h.inventory["mat_tide_pearl"], 1);
    let (h, _) = db.craft(a, c, "helm_astral_crown".into(), 7).await?;
    assert!(!h.inventory.contains_key("mat_resonant_pearl"));
    assert!(!h.inventory.contains_key("mat_chiming_amber"));
    assert_eq!(h.inventory["mat_amber_shard"], 1);
    assert_eq!(h.inventory["mat_tide_pearl"], 1);
    Ok(())
}

#[tokio::test]
async fn v12_reward_tracks_keep_material_quarters_and_one_unscaled_token() -> Result {
    let db = DbReactor::in_memory()?;
    let (c, a) = replay_hero(&db, "Nia").await?;
    let mob = SILENT_CRYPT;
    db.story_action(a, c, |h| {
        h.inventory.insert("key_silent_crypt".into(), 4);
        Ok(())
    })
    .await?;
    for (run, tier, loot, xp, herbs) in [
        (1, 1, true, 120, 2),
        (2, 1, true, 120, 3),
        (3, 2, true, 150, 3),
        (4, 3, false, 210, 3),
    ] {
        db.save_dungeon(write(run, 1, mob, tier, RunEvent::Enter(vec![(c, a)])))
            .await?;
        let win = || {
            write(
                run,
                2,
                mob,
                tier,
                RunEvent::Clear {
                    rear: vec![c],
                    challenge: true,
                    loot,
                },
            )
        };
        db.save_dungeon(win()).await?;
        db.save_dungeon(win()).await?;
        let chest = db.last_chest(a, c).await?.ok_or("no chest")?;
        assert_eq!((chest.xp, chest.sunmarks), (xp, 0));
        assert_eq!(chest.items[0], ("mat_ley_herb".into(), herbs));
        assert_eq!(chest.items[1], ("token_boss_relic".into(), 1));
        assert!(server_db::rare_pool(true).contains(&chest.items[2].0.as_str()));
    }
    assert_eq!(
        db.character_sheet(a, c).await?.inventory["token_boss_relic"],
        4
    );
    Ok(())
}

#[tokio::test]
async fn tier_three_heart_uses_the_admitted_draw_across_restart_and_retry() -> Result {
    let files = Database::new()?;
    let db = files.open()?;
    let (c, a) = replay_hero(&db, "Nia").await?;
    db.story_action(a, c, |h| {
        h.milestones.insert("belfry_tier".into(), 2);
        h.inventory.insert("key_bell_belfry".into(), 3);
        Ok(())
    })
    .await?;
    for run in 1..=3 {
        db.save_dungeon(write(
            run,
            1,
            BELFRY_DUNGEON,
            3,
            RunEvent::Enter(vec![(c, a)]),
        ))
        .await?;
        let sql = rusqlite::Connection::open(files.path())?;
        let draw: u8 = sql.query_row(
            "SELECT draw FROM dungeon_draws WHERE run_id=?",
            [run],
            |r| r.get(0),
        )?;
        assert!(draw < 50);
        sql.execute(
            "UPDATE dungeon_draws SET draw=? WHERE run_id=?",
            [u64::from(run == 1), run],
        )?;
        drop(sql);
        let reopened = files.open()?;
        let win = || {
            write(
                run,
                2,
                BELFRY_DUNGEON,
                3,
                RunEvent::Clear {
                    rear: vec![],
                    challenge: false,
                    loot: false,
                },
            )
        };
        reopened.save_dungeon(win()).await?;
        reopened.save_dungeon(win()).await?;
        let chest = reopened.last_chest(a, c).await?.ok_or("no chest")?;
        assert_eq!(
            chest
                .items
                .iter()
                .any(|(key, _)| key == "amulet_unrung_heart"),
            run == 2
        );
        let inv = reopened.character_sheet(a, c).await?.inventory;
        assert_eq!(
            inv.get("amulet_unrung_heart").copied().unwrap_or_default(),
            u32::from(run > 1)
        );
        assert_eq!(u64::from(inv["token_boss_relic"]), run);
        reopened.close().await?;
    }
    Ok(())
}
