use super::*;

const TITLE: &str = "POST /api/character/title";
const CLAIM: &str = "POST /api/achievements/claim";
const LEDGER: &str = "GET /api/achievements?character_id=1";

fn title(name: Option<&str>) -> Value {
    json!({"character_id":1, "title":name})
}

async fn check_title(app: &Router, owner: &str, name: Option<&str>) -> TestResult {
    let roster = request(app, SESSION, owner, &Value::Null, 200).await?.body;
    let ledger = request(app, LEDGER, owner, &Value::Null, 200).await?.body;
    for value in [&roster["characters"][0], &ledger] {
        assert_eq!(value.get("active_title"), Some(&json!(name)));
    }
    Ok(())
}

#[tokio::test]
async fn only_the_owner_can_wear_a_paid_title_and_only_null_clears_it() -> TestResult {
    let db = DbReactor::in_memory()?;
    let app = app_with_db(db.clone());
    let owner = request(&app, GUEST, "", &Value::Null, 200)
        .await?
        .authorization()?;
    let other = request(&app, GUEST, "", &Value::Null, 200)
        .await?
        .authorization()?;
    let equip = title(Some("Skyfarer"));
    request(&app, TITLE, "", &equip, 401).await?;
    request(&app, TITLE, &owner, &equip, 409).await?;
    db.record_milestone(AccountId(1), CharId(1), crate::quests::BOARD.into(), 1)
        .await?;
    let unclaimed = request(&app, TITLE, &owner, &equip, 409).await?;
    assert_eq!(unclaimed.body, "title_locked");
    check_title(&app, &owner, None).await?;
    let body = json!({"character_id":1,"achievement_id":"skiff"});
    request(&app, CLAIM, &owner, &body, 200).await?;
    check_title(&app, &owner, None).await?;
    request(&app, TITLE, &other, &equip, 404).await?;
    for _ in 0..2 {
        let reply = request(&app, TITLE, &owner, &equip, 200).await?;
        assert_eq!(
            reply.body,
            json!({"character_id":1,"active_title":"Skyfarer"})
        );
    }
    request(&app, TITLE, &other, &title(None), 404).await?;
    for name in ["skyfarer", "Made up", "Keeper of Silence", ""] {
        let locked = request(&app, TITLE, &owner, &title(Some(name)), 409).await?;
        assert_eq!(locked.body, "title_locked");
    }
    for malformed in [
        json!({"character_id":1}),
        json!({"character_id":1,"title":false}),
    ] {
        request(&app, TITLE, &owner, &malformed, 400).await?;
    }
    check_title(&app, &owner, Some("Skyfarer")).await?;
    check_title_for_other(&app, &other).await?;
    Ok(())
}

async fn check_title_for_other(app: &Router, other: &str) -> TestResult {
    let roster = request(app, SESSION, other, &Value::Null, 200).await?.body;
    assert_eq!(
        roster["characters"][0].get("active_title"),
        Some(&Value::Null)
    );
    Ok(())
}

async fn claim_batch(app: &Router, owner: &str, first: bool) -> TestResult {
    for (key, xp, coins) in [
        ("skiff", 20, 10),
        ("prologue", 50, 25),
        ("backstab", 80, 40),
    ] {
        let body = json!({"character_id":1,"achievement_id":key});
        let reply = request(app, CLAIM, owner, &body, 200).await?.body;
        assert_eq!(reply["character_id"], 1);
        assert_eq!(reply["achievement_id"], key);
        assert_eq!(reply["claimed"], true);
        assert_eq!(reply["newly_claimed"], first);
        let hero = &reply["character"];
        assert_eq!(hero["xp"], if first { xp } else { 80 });
        assert_eq!(hero["kamas"], if first { coins } else { 40 });
        let duplicate = request(app, CLAIM, owner, &body, 200).await?.body;
        assert_eq!(duplicate["newly_claimed"], false);
        assert_eq!(duplicate["character"], *hero);
    }
    let book = request(app, LEDGER, owner, &Value::Null, 200).await?.body;
    assert_eq!(book["points"], 40);
    assert_eq!(book["titles"], json!(["Skyfarer", "Shadowstep"]));
    Ok(())
}

#[tokio::test]
async fn claim_all_rolls_back_partial_payment_and_replays_after_migration_and_restart() -> TestResult
{
    let dir = TestDir::create()?;
    let db = dir.db()?;
    let app = app_with_db(db.clone());
    let owner = request(&app, GUEST, "", &Value::Null, 200)
        .await?
        .authorization()?;
    for key in [crate::quests::BOARD, "quest_done:Q0.5", "_success:backstab"] {
        db.record_milestone(AccountId(1), CharId(1), key.into(), 1)
            .await?;
    }
    drop(app);
    db.close().await?;
    // Reopen a populated Wave 27 schema with unpaid achievements.
    dir.connection()?
        .execute_batch("ALTER TABLE characters DROP COLUMN active_title")?;
    let db = dir.db()?;
    let app = app_with_db(db.clone());
    check_title(&app, &owner, None).await?;
    dir.connection()?.execute_batch(
        "CREATE TRIGGER reject_write BEFORE UPDATE OF xp ON characters
         BEGIN SELECT RAISE(ABORT, 'fail after claim flag'); END;",
    )?;
    let body = json!({"character_id":1,"achievement_id":"skiff"});
    request(&app, CLAIM, &owner, &body, 503).await?;
    dir.restore_writes()?;
    request(&app, TITLE, &owner, &title(Some("Skyfarer")), 409).await?;
    claim_batch(&app, &owner, true).await?;
    check_title(&app, &owner, None).await?;
    request(&app, TITLE, &owner, &title(Some("Shadowstep")), 200).await?;
    drop(app);
    db.close().await?;
    let db = dir.db()?;
    let app = app_with_db(db.clone());
    claim_batch(&app, &owner, false).await?;
    check_title(&app, &owner, Some("Shadowstep")).await?;
    let clear = request(&app, TITLE, &owner, &title(None), 200).await?;
    assert_eq!(clear.body, json!({"character_id":1,"active_title":null}));
    drop(app);
    db.close().await?;
    check_title(&dir.app()?, &owner, None).await
}
