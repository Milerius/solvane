use super::*;
use kernel::MatchId;
use server_db::{BattleKey, BattleWrite, DropTerms};

async fn start(
    files: &Database,
) -> std::result::Result<(u64, CharId, AccountId, String), Box<dyn std::error::Error>> {
    let db = files.open()?;
    let (c, a) = replay_hero(&db, "Nia").await?;
    db.story_action(a, c, |h| {
        h.milestones.insert("belfry_tier".into(), 2);
        h.inventory.insert("key_bell_belfry".into(), 1);
        Ok(())
    })
    .await?;
    let key = BattleKey {
        room_id: db.reserve_room().await?,
        battle_id: MatchId(1),
    };
    db.admit_battle(
        BattleWrite {
            key,
            seats: vec![(c, a)],
            checkpoint: "placement".into(),
        },
        DropTerms {
            mob: BELFRY_DUNGEON,
            rates: [10_000; server_db::SOURCES.len()],
            version: 5,
            digest: [42; 32],
        },
    )
    .await?;
    let sql = rusqlite::Connection::open(files.path())?;
    let saved: String = sql.query_row("SELECT plan FROM battle_drop_plans", [], |r| r.get(0))?;
    let run = db
        .start_reserved_dungeon(Some(key), vec![(c, a)], move |run, _| {
            Ok((
                write(run, 1, BELFRY_DUNGEON, 3, RunEvent::Enter(vec![(c, a)])),
                run,
            ))
        })
        .await?;
    assert_eq!(db.battle_terms(key).await?, None);
    db.close().await?;
    Ok((run, c, a, saved))
}

#[tokio::test]
async fn placement_draws_follow_the_paid_run_across_restart_and_pay_only_once() -> Result {
    let files = Database::new()?;
    let (run, c, a, saved) = start(&files).await?;
    let sql = rusqlite::Connection::open(files.path())?;
    sql.execute_batch("ALTER TABLE dungeon_runs DROP COLUMN plan_digest;")?;
    let db = files.open()?;
    let (plan, draw): (String, u8) = sql.query_row(
        "SELECT plan,draw FROM dungeon_drop_plans JOIN dungeon_draws USING(run_id) WHERE run_id=?",
        [run],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    assert_eq!(plan, saved);
    assert_eq!(draw, 0);
    sql.execute("DELETE FROM dungeon_drop_plans", [])?;
    assert_eq!(
        db.save_dungeon(write(run, 2, BELFRY_DUNGEON, 3, RunEvent::Victory))
            .await,
        Err(StoreError::StorageUnavailable)
    );
    assert!(db.last_chest(a, c).await?.is_none());
    assert_eq!(db.active_dungeon(a, c).await?.as_deref(), Some("board-1"));
    sql.execute(
        "INSERT INTO dungeon_drop_plans VALUES(?,?)",
        rusqlite::params![run, saved],
    )?;
    for _ in 0..2 {
        db.save_dungeon(write(
            run,
            2,
            BELFRY_DUNGEON,
            3,
            RunEvent::Clear {
                rear: vec![],
                challenge: false,
                loot: false,
            },
        ))
        .await?;
    }
    let chest = db.last_chest(a, c).await?.ok_or("no chest")?;
    let inv = db.character_sheet(a, c).await?.inventory;
    for item in [
        "amulet_unrung_heart",
        "token_boss_relic",
        "mat_muted_bronze",
    ] {
        assert!(chest.items.contains(&(item.into(), 1)));
        assert_eq!(inv[item], 1);
    }
    db.close().await?;
    Ok(())
}
