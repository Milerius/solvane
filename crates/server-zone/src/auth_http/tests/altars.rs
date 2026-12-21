use super::*;

#[tokio::test]
async fn public_catalog_and_guides_cover_all_three_altars() -> TestResult {
    let app = crate::routes();
    let recipes = request(&app, "GET /api/recipes", "", &Value::Null, 200)
        .await?
        .body;
    assert_eq!(recipes, json!(auth::CRAFT_RECIPES));
    assert_eq!(recipes[0]["id"], "sun_charm");
    assert_eq!(recipes[0]["seal_cost"], 1);
    assert_eq!(recipes[0]["kamas_cost"], 20);
    assert_eq!(recipes[5]["stat_bonuses"]["lock"], 20);
    let guides = request(&app, "GET /api/lore", "", &Value::Null, 200)
        .await?
        .body;
    assert_eq!(guides.as_array().map(Vec::len), Some(3));
    for (i, (npc, region, vault)) in [
        ("Npc_Bellkeeper", "Valdoria", "Sunken Root-Cellar"),
        ("Npc_Ferrymaster", "Solmere", "Drowned Bell-Crypt"),
        ("Npc_GroveArchivist", "Aethelwood", "Hollow Canopy Spire"),
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(guides[i]["id"], npc);
        assert_eq!(guides[i]["region"], region);
        assert!(
            guides[i]["dialogue"]
                .as_str()
                .ok_or("no dialogue")?
                .contains(vault)
        );
        for lang in ["fr", "es", "pt", "ja"] {
            assert!(
                guides[i]["translations"][lang]
                    .as_str()
                    .is_some_and(|text| !text.is_empty())
            );
        }
        for entry in [&guides[i], &recipes[i], &recipes[i + 3]] {
            assert_eq!(entry["region"], region);
            let key = entry["name_key"].as_str().ok_or("missing name key")?;
            assert_ne!(i18n::translate(i18n::Locale::En, key), "");
        }
    }
    Ok(())
}

#[tokio::test]
async fn racing_crafts_and_retries_share_one_durable_receipt() -> TestResult {
    let dir = TestDir::create()?;
    let accounts = dir.db()?;
    let app = crate::routes_with_auth(Arc::new(Auth::new(accounts.clone(), b"test", None)));
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    let auth = guest.authorization()?;
    let other = request(&app, GUEST, "", &Value::Null, 200)
        .await?
        .authorization()?;
    let order = json!({"char_id":1, "recipe_id":"sun_charm", "tx_id":"tx1"});
    request(&app, CRAFT, "", &order, 401).await?;
    request(&app, CRAFT, &other, &order, 400).await?;
    request(&app, CRAFT, &auth, &json!({}), 400).await?;
    request(&app, CRAFT, &auth, &order, 400).await?;
    assert_eq!(
        request(&app, SESSION, &auth, &Value::Null, 200).await?.body,
        guest.body
    );
    accounts
        .award_party(vec![(CharId(1), AccountId(1))], 0, 25, RegionId::Valdoria)
        .await?;
    let (first, retry) = tokio::try_join!(
        request(&app, CRAFT, &auth, &order, 200),
        request(&app, CRAFT, &auth, &order, 200)
    )?;
    assert_eq!(first.body, retry.body);
    assert_eq!(first.body["kamas"], 5);
    assert_eq!(first.body["seals"], json!([0, 0, 0]));
    assert_eq!(first.body["unlocked_charms"], json!(["sun_charm"]));
    assert_eq!(first.body["processed_txs"], json!(["tx1"]));
    assert_eq!(
        first.body["stat_bonuses"],
        json!({"max_hp":20,"damage_pct":5,"lock":0,"dodge":0})
    );
    let loaded = dir.app()?;
    assert_eq!(
        request(&loaded, CRAFT, &auth, &order, 200).await?.body,
        first.body
    );
    let mut duplicate = order.clone();
    duplicate["tx_id"] = json!("tx2");
    request(&loaded, CRAFT, &auth, &duplicate, 409).await?;
    let roster = request(&loaded, SESSION, &auth, &Value::Null, 200).await?;
    assert_eq!(roster.body["characters"][0], first.body);
    Ok(())
}

#[tokio::test]
async fn failed_transaction_does_not_spend_or_consume_the_craft_key() -> TestResult {
    let dir = TestDir::create()?;
    let accounts = dir.db()?;
    let app = crate::routes_with_auth(Arc::new(Auth::new(accounts.clone(), b"test", None)));
    let auth = request(&app, GUEST, "", &Value::Null, 200)
        .await?
        .authorization()?;
    accounts
        .award_party(vec![(CharId(1), AccountId(1))], 0, 25, RegionId::Solmere)
        .await?;
    let before = request(&app, SESSION, &auth, &Value::Null, 200).await?;
    let order = json!({"char_id":1, "recipe_id":"tide_charm", "tx_id":"retry"});
    dir.fail_inserts("tx_receipts")?;
    request(&app, CRAFT, &auth, &order, 503).await?;
    assert_eq!(
        request(&app, SESSION, &auth, &Value::Null, 200).await?.body,
        before.body
    );
    dir.restore_writes()?;
    let retry = request(&app, CRAFT, &auth, &order, 200).await?;
    assert_eq!(retry.body["kamas"], 0);
    assert_eq!(retry.body["stat_bonuses"]["dodge"], 15);
    assert_eq!(
        request(&dir.app()?, CRAFT, &auth, &order, 200).await?.body,
        retry.body
    );
    Ok(())
}
