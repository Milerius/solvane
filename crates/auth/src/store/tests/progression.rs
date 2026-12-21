use super::*;

#[test]
fn craft_replays_exact_receipt_across_edits_and_restarts() -> TestResult {
    let dir = TestDir::create()?;
    let path = dir.0.join("accounts.json");
    let mut store = AccountStore::new();
    let owner = store.create_guest()?;
    let id = store.create_character(owner, 1, "Mira", LOOK)?;
    store.award_battle_reward(id, 0, 25, RegionId::Valdoria)?;
    let receipt = store.craft_recipe(owner, id, "sun_charm", "order-1")?;
    assert_eq!((receipt.kamas, receipt.seals), (5, [0; 3]));
    assert_eq!(receipt.unlocked_charms, ["sun_charm"]);
    assert_eq!(receipt.processed_txs, ["order-1"]);
    assert_eq!(receipt.stat_bonuses().max_hp, 20);
    assert_eq!(receipt.stat_bonuses().damage_pct, 5);
    let before = store.clone();
    assert_eq!(
        store.craft_recipe(owner, id, "sun_charm", "order-1")?,
        receipt
    );
    assert_eq!(
        store.craft_recipe(owner, id, "sun_charm", "order-2"),
        Err(StoreError::AlreadyUnlocked)
    );
    assert_eq!(store, before);
    store.rename_character(owner, id, "Lune")?;
    store.award_battle_reward(id, 55, 45, RegionId::Solmere)?;
    store.craft_recipe(owner, id, "tide_charm", "order-2")?;
    store.save_atomic(&path)?;
    let mut reloaded = AccountStore::load(path)?;
    assert_eq!(
        reloaded.craft_recipe(owner, id, "sun_charm", "order-1")?,
        receipt
    );
    assert_eq!(reloaded, store);
    Ok(())
}

#[test]
fn craft_keys_are_local_to_each_character_even_on_the_same_account() -> TestResult {
    let mut store = AccountStore::new();
    let owner = store.create_guest()?;
    let first = store.create_character(owner, 1, "Mira", LOOK)?;
    let second = store.create_character(owner, 2, "Lune", MAX_LOOK)?;
    for id in [first, second] {
        store.award_battle_reward(id, 0, 20, RegionId::Valdoria)?;
        let reply = store.craft_recipe(owner, id, "sun_charm", "same-key")?;
        assert_eq!(reply.char_id, id);
        assert_eq!((reply.kamas, reply.seals), (0, [0; 3]));
        assert_eq!(reply.unlocked_charms, ["sun_charm"]);
    }
    let before = store.clone();
    let replay = store.craft_recipe(owner, first, "amber_charm", "same-key")?;
    assert_eq!(replay.char_id, first);
    assert_eq!(replay.unlocked_charms, ["sun_charm"]);
    assert_eq!(store, before);
    Ok(())
}

#[test]
fn crafting_rejects_bad_keys_foreign_characters_and_either_shortfall() -> TestResult {
    let mut store = AccountStore::new();
    let owner = store.create_guest()?;
    let other = store.create_guest()?;
    let id = store.create_character(owner, 1, "Mira", LOOK)?;
    store.award_battle_reward(id, 0, 24, RegionId::Solmere)?;
    let before = store.clone();
    for recipe in ["sun_charm", "tide_charm"] {
        assert_eq!(
            store.craft_recipe(owner, id, recipe, "retry"),
            Err(StoreError::InsufficientFunds)
        );
    }
    assert_eq!(
        store.craft_recipe(owner, id, "unknown", "retry"),
        Err(StoreError::UnknownRecipe)
    );
    for bad in ["", " ", "line\nbreak", &"x".repeat(129)] {
        assert_eq!(
            store.craft_recipe(owner, id, "sun_charm", bad),
            Err(StoreError::InvalidTransaction)
        );
    }
    assert_eq!(store, before);
    store.award_battle_reward(id, 0, 1, RegionId::Valdoria)?;
    let receipt = store.craft_recipe(owner, id, "tide_charm", "retry")?;
    assert_eq!((receipt.kamas, receipt.seals), (0, [1, 0, 0]));
    let after = store.clone();
    assert_eq!(
        store.craft_recipe(other, id, "tide_charm", "retry"),
        Err(StoreError::UnknownCharacter)
    );
    assert_eq!(store, after);
    Ok(())
}

#[test]
fn six_unlocks_spend_exact_regional_prices_and_stack_once_each() -> TestResult {
    let mut store = AccountStore::new();
    let owner = store.create_guest()?;
    let id = store.create_character(owner, 1, "Mira", LOOK)?;
    let hero = store.character_mut(owner, id)?;
    hero.kamas = 190;
    hero.seals = [3; 3];
    for (recipe, kamas, seals, bonuses) in [
        ("sun_charm", 170, [2, 3, 3], (20, 5, 0, 0)),
        ("tide_charm", 145, [2, 2, 3], (30, 5, 0, 15)),
        ("amber_charm", 120, [2, 2, 2], (40, 5, 15, 15)),
        ("bell_crest_upgrade", 80, [0, 2, 2], (55, 17, 15, 15)),
        ("astral_lens_upgrade", 40, [0, 0, 2], (55, 25, 15, 35)),
        ("thorn_crown_upgrade", 0, [0, 0, 0], (80, 25, 35, 35)),
    ] {
        let reply = store.craft_recipe(owner, id, recipe, recipe)?;
        assert_eq!((reply.kamas, reply.seals), (kamas, seals));
        let stats = reply.stat_bonuses();
        assert_eq!(
            (stats.max_hp, stats.damage_pct, stats.lock, stats.dodge),
            bonuses
        );
    }
    let mut summary = CharacterSummary::from(&*store.character_mut(owner, id)?);
    assert_eq!(summary.unlocked_charms.len(), 6);
    let total = summary.stat_bonuses();
    summary
        .unlocked_charms
        .extend(["sun_charm".into(), "unknown".into()]);
    assert_eq!(summary.stat_bonuses(), total);
    Ok(())
}

#[test]
fn crafting_history_evicts_oldest_keys_and_receipts_together() -> TestResult {
    let dir = TestDir::create()?;
    let path = dir.0.join("accounts.json");
    let mut store = AccountStore::new();
    let owner = store.create_guest()?;
    let id = store.create_character(owner, 1, "Mira", LOOK)?;
    store.award_battle_reward(id, 0, 45, RegionId::Valdoria)?;
    store.award_battle_reward(id, 0, 0, RegionId::Solmere)?;
    store.craft_recipe(owner, id, "sun_charm", "oldest")?;
    let hero = store.character_mut(owner, id)?;
    hero.processed_txs.extend((1..64).map(|i| i.to_string()));
    let receipt = store.craft_recipe(owner, id, "tide_charm", "newest")?;
    assert_eq!(receipt.processed_txs.len(), 64);
    assert_eq!(receipt.processed_txs[0], "1");
    assert_eq!(receipt.processed_txs[63], "newest");
    store.save_atomic(&path)?;
    let mut loaded = AccountStore::load(path)?;
    assert_eq!(loaded, store);
    assert_eq!(
        loaded.craft_recipe(owner, id, "sun_charm", "oldest"),
        Err(StoreError::AlreadyUnlocked)
    );
    Ok(())
}

#[test]
fn battle_awards_roll_over_persist_and_reject_partial_writes() -> TestResult {
    let dir = TestDir::create()?;
    let path = dir.0.join("accounts.json");
    let mut store = AccountStore::new();
    let owner = store.create_guest()?;
    let id = store.create_character(owner, 1, "Mira", LOOK)?;
    store.award_battle_reward(id, 55, 35, RegionId::Solmere)?;
    let hero = store.award_battle_reward(id, 65, 45, RegionId::Aethelwood)?;
    assert_eq!(
        (hero.level, hero.xp, hero.kamas, hero.seals),
        (2, 20, 80, [0, 1, 1])
    );
    assert_eq!(
        store
            .award_battle_reward(id, 490, 25, RegionId::Valdoria)?
            .level,
        4
    );
    store.save_atomic(&path)?;
    let mut loaded = AccountStore::load(path)?;
    assert_eq!(loaded, store);
    assert_eq!(
        loaded.award_battle_reward(id, 45, u64::MAX, RegionId::Valdoria),
        Err(StoreError::RewardOverflow)
    );
    assert_eq!(loaded, store);
    Ok(())
}
