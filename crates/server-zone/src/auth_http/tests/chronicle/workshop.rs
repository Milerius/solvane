use super::*;
use crate::auth_http::tests::CRAFT;
use kernel::{AccountId, CharId};
const JOBS: &str = "GET /api/professions?character_id=1";

#[tokio::test]
async fn reconnect_replays_only_the_exact_station_order_without_debiting_again() -> TestResult {
    let dir = TestDir::create()?;
    let db = dir.db()?;
    let app = crate::auth_http::tests::app_with_db(db.clone());
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    let header = guest.authorization()?;
    let owner = AccountId(1);
    let saved = CharId(1);
    for (name, count) in [("mat_ley_herb", 2), ("mat_meadow_down", 1)] {
        db.story_action(owner, saved, move |hero| {
            hero.inventory.insert(name.into(), count);
            Ok(())
        })
        .await?;
    }
    let recipe = "family/helm_thistledown";
    let order = json!({"character_id":1,"recipe_id":recipe,"station_id":1,
        "request_id":"77","catalog_rev":crate::auth_http::equipment::REV});
    for (field, invalid, status) in [
        ("recipe_id", json!("unknown"), 400),
        ("station_id", json!(6), 400),
        ("request_id", json!(0), 400),
        ("request_id", json!("0"), 400),
        ("request_id", json!("18446744073709551616"), 400),
        ("catalog_rev", json!("old"), 409),
    ] {
        let mut wrong = order.clone();
        wrong[field] = invalid;
        request(&app, CRAFT, &header, &wrong, status).await?;
    }
    let mut legacy = order.clone();
    legacy.as_object_mut().ok_or("order")?.remove("request_id");
    request(&app, CRAFT, &header, &legacy, 409).await?;
    request(&app, CRAFT, &header, &order, 409).await?;
    let (sheet, job) = db
        .craft_order(owner, saved, recipe.into(), 1, Some(77))
        .await?;
    let fresh = dir.app()?;
    for _ in 0..2 {
        let result = request(&fresh, CRAFT, &header, &order, 200).await?.body;
        assert_eq!(result["inventory"], json!(sheet.inventory));
        assert_eq!(result["profession"], json!(job));
    }
    let mut conflict = order;
    conflict["station_id"] = json!(7);
    request(&fresh, CRAFT, &header, &conflict, 400).await?;
    assert_eq!(db.character_sheet(owner, saved).await?, sheet);
    assert_eq!(db.professions(owner, saved).await?[2], job);
    Ok(())
}

#[tokio::test]
async fn craft_checks_live_station_and_rolls_back_both_inventory_and_profession() -> TestResult {
    let dir = TestDir::create()?;
    let db = dir.db()?;
    let app = crate::routes_with_auth(std::sync::Arc::new(crate::auth_http::Auth::new(
        db.clone(),
        b"test",
        None,
    )));
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    let header = guest.authorization()?;
    let other = request(&app, GUEST, "", &Value::Null, 200)
        .await?
        .authorization()?;
    let order = json!({"character_id":1,"recipe_id":"tonic_sundew","station_id":0});
    request(&app, CRAFT, "", &order, 401).await?;
    request(&app, CRAFT, &other, &order, 404).await?;
    request(&app, JOBS, &other, &Value::Null, 404).await?;
    request(&app, CRAFT, &header, &order, 409).await?;
    let (mut socket, listener) = bound_socket(app.clone(), &guest).await?;
    enter(&mut socket, SpaceId::Dawnbreak).await?;
    assert_eq!(
        request(&app, CRAFT, &header, &order, 409).await?.body,
        "harvest_too_far"
    );
    walk(&mut socket, 2, isle::WORKSHOPS[0].pos).await?;
    let (owner, id) = (AccountId(1), CharId(1));
    let before = db
        .record_harvest(owner, id, "mat_ley_herb".into(), 2)
        .await?;
    assert_eq!(
        request(&app, CRAFT, &header, &order, 409).await?.body,
        "insufficient_materials"
    );
    assert_eq!(db.character_sheet(owner, id).await?, before);
    let funded = db
        .record_harvest(owner, id, "mat_tide_pearl".into(), 1)
        .await?;
    let jobs = request(&app, JOBS, &header, &Value::Null, 200).await?.body;
    assert_eq!(jobs["professions"][0]["xp"], 40);
    assert_eq!(jobs["professions"][1]["xp"], 0);
    dir.fail_inserts("character_professions")?;
    request(&app, CRAFT, &header, &order, 503).await?;
    assert_eq!(db.character_sheet(owner, id).await?, funded);
    assert_eq!(
        request(&app, JOBS, &header, &Value::Null, 200).await?.body,
        jobs
    );
    dir.restore_writes()?;
    let result = request(&app, CRAFT, &header, &order, 200).await?.body;
    assert_eq!(result["inventory"]["tonic_sundew"], 1);
    assert!(result["inventory"]["mat_ley_herb"].is_null());
    assert!(result["inventory"]["mat_tide_pearl"].is_null());
    assert_eq!(
        result["profession"],
        json!({"profession_id":1,"level":1,"xp":40})
    );
    let saved = request(
        &dir.app()?,
        "GET /api/professions",
        &header,
        &Value::Null,
        200,
    )
    .await?
    .body;
    assert_eq!(saved["professions"][1], result["profession"]);
    assert_eq!(
        request(&app, SESSION, &header, &Value::Null, 200)
            .await?
            .body["characters"][0],
        result["character"]
    );
    socket.close(None).await?;
    listener.abort();
    Ok(())
}
