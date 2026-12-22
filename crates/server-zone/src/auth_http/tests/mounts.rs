//! JSON read by the Stables: catalog rows, stall flags, preview and dev unlock.
use super::*;
const EQUIP: &str = "POST /api/character/equip";

#[tokio::test]
async fn stables_contract_covers_catalog_stalls_preview_and_unlock() -> TestResult {
    let dir = TestDir::create()?;
    let app = dir.app()?;
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    let auth = guest.authorization()?;
    let hero = &guest.body["characters"][0];
    assert_eq!(hero["mount_stalls"], json!([true, false, false]));
    assert_eq!(hero["inventory"]["sun_strider"], 1);
    assert!(hero["slots"][11].is_null());
    let catalog = request(&app, "GET /api/catalog", "", &Value::Null, 200)
        .await?
        .body;
    assert_eq!(catalog["slots"][11]["key"], "mount");
    assert_eq!(catalog["slots"][11]["enabled"], true);
    let items = catalog["items"].as_array().ok_or("items")?;
    for (id, hp, speed, mastery) in [
        ("sun_strider", 60, 20, 10),
        ("reef_skimmer", 80, 15, 15),
        ("sky_drake", 90, 25, 20),
    ] {
        let row = items.iter().find(|i| i["id"] == id).ok_or("mount row")?;
        assert_eq!(
            (&row["slot"], &row["slot_id"]),
            (&json!("mount"), &json!(11))
        );
        assert_eq!(row["stats"]["max_hp"], hp);
        assert_eq!(row["stats"]["initiative"], speed);
        assert_eq!(row["stats"]["mastery"], mastery);
    }
    let mut order = json!({"char_id":"1","expected_version":"1","slot":11,"item_id":"sky_drake",
        "catalog_rev":catalog["catalog_rev"]});
    let trial = request(
        &app,
        "POST /api/character/equip/preview",
        &auth,
        &order,
        200,
    )
    .await?
    .body;
    assert_eq!(trial["character"]["slots"][11], "sky_drake");
    let health = |v: &Value| v["gear_bonus"]["max_hp"].as_i64();
    assert_eq!(health(&trial["character"]), health(hero).map(|hp| hp + 90));
    order["request_id"] = json!("5");
    request(&app, EQUIP, &auth, &order, 400).await?;
    let own = json!({"char_id":1,"slot":"mount","item_id":"sun_strider"});
    let worn = request(&app, EQUIP, &auth, &own, 200).await?.body;
    assert_eq!(worn["character"]["slots"][11], "sun_strider");
    let body = json!({"char_id":1});
    request(&app, "POST /api/dev/mounts", "", &body, 401).await?;
    request(&app, "POST /api/dev/mounts", &auth, &json!({}), 400).await?;
    request(
        &app,
        "POST /api/dev/mounts",
        &auth,
        &json!({"char_id":2}),
        404,
    )
    .await?;
    let open = request(&app, "POST /api/dev/mounts", &auth, &body, 200)
        .await?
        .body;
    assert_eq!(open["character"]["mount_stalls"], json!([true, true, true]));
    Ok(())
}
