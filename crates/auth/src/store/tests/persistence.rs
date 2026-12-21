use super::*;

#[test]
fn bare_snapshot_name_syncs_the_current_directory_and_recovers_the_revoked_epoch() -> TestResult {
    let nonce = u128::from_le_bytes(crate::crypto::random_bytes().ok_or("no entropy")?);
    let name = format!(".auth-snapshot-{nonce:032x}.json");
    let mut store = AccountStore::new();
    let owner = store.create_guest()?;
    store.create_character(owner, 1, "Mira", LOOK)?;
    store.revoke_sessions(owner)?;
    store.save_atomic(&name)?;
    let reloaded = AccountStore::load(&name);
    fs::remove_file(&name)?;
    let restored = reloaded?;
    assert_eq!(restored, store);
    assert_eq!(
        restored.account(owner).ok_or("no account")?.session_epoch,
        1
    );
    Ok(())
}

#[test]
fn legacy_character_receives_equipment_for_its_saved_class() -> TestResult {
    let dir = TestDir::create()?;
    let path = dir.0.join("accounts.json");
    let legacy = serde_json::json!([{
        "id": 1, "google_sub": null, "characters": [{
            "id": 1, "request_id": 9, "name": "Mira", "appearance": LOOK
        }]
    }]);
    fs::write(&path, serde_json::to_vec(&legacy)?)?;
    let loaded = AccountStore::load(&path)?;
    let guest = loaded.account(AccountId(1)).ok_or("missing guest")?;
    assert!(guest.is_guest());
    assert_eq!(guest.session_epoch, 0);
    assert_eq!(guest.preferred_realm, None);
    let hero = &loaded
        .account(AccountId(1))
        .ok_or("missing guest")?
        .characters[0];
    assert_eq!(hero.equipment_bytes, [2, 2, 2, 1]);
    assert!(hero.unlocked_charms.is_empty() && hero.processed_txs.is_empty());
    let summary: CharacterSummary = serde_json::from_value(serde_json::json!({
        "char_id": 1, "name": "Mira", "appearance_bytes": LOOK, "equipment_bytes": [2, 2, 2, 1]
    }))?;
    assert_eq!(summary, CharacterSummary::from(hero));
    assert_eq!(summary.realm_id, "orelia");
    assert_eq!(summary.stat_bonuses(), crate::CharmBonuses::default());
    assert_eq!(
        (hero.level, hero.xp, hero.kamas, hero.seals),
        (1, 0, 0, [0; 3])
    );
    loaded.save_atomic(&path)?;
    assert_eq!(AccountStore::load(path)?, loaded);
    Ok(())
}

#[test]
fn custom_and_empty_equipment_survive_reload_and_reject_invalid_edits() -> TestResult {
    let dir = TestDir::create()?;
    let path = dir.0.join("accounts.json");
    let mut store = AccountStore::new();
    let owner = store.create_guest()?;
    let id = store.create_character(owner, 1, "Mira", LOOK)?;
    for gear in [[3, 0, 1, 2], [0; 4]] {
        store.update_equipment(owner, id, gear)?;
        assert_eq!(
            store.update_equipment(owner, id, [0, 4, 0, 0]),
            Err(StoreError::InvalidAppearance)
        );
        store.save_atomic(&path)?;
        store = AccountStore::load(&path)?;
        assert_eq!(
            store.account(owner).ok_or("missing guest")?.characters[0].equipment_bytes,
            gear
        );
    }
    Ok(())
}

#[test]
fn atomic_replacement_restores_exact_store_and_allocation_state() -> TestResult {
    let dir = TestDir::create()?;
    let path = dir.0.join("accounts.json");
    let mut store = AccountStore::new();
    let account = store.create_guest()?;
    let first = store.create_character(account, 10, "A", LOOK)?;
    store.save_atomic(&path)?;
    let old_snapshot = File::open(&path)?;
    let original = store.clone();
    let guest = store.create_guest()?;
    let second = store.create_character(guest, 10, "B", MAX_LOOK)?;
    let user = identity("173");
    store.link_google(account, &user)?;
    store.rename_character(account, first, "雪")?;
    store.update_appearance(account, first, MAX_LOOK)?;
    store.save_atomic(&path)?;

    // An open reader still sees the previous complete file after replacement.
    let old_records = serde_json::from_reader(old_snapshot)?;
    assert_eq!(AccountStore::from_accounts(old_records)?, original);
    assert_eq!(fs::read_dir(&dir.0)?.count(), 1);
    let mut loaded = AccountStore::load(&path)?;
    assert_eq!(loaded, store);
    assert_eq!(loaded.sign_in_google(&user)?, account);
    assert_eq!(loaded.create_character(account, 10, "A", LOOK)?, first);
    assert_eq!(loaded.create_character(guest, 10, "B", MAX_LOOK)?, second);
    assert_eq!(loaded, store);
    let next = loaded.create_guest()?;
    assert!(next.0 > guest.0);
    assert!(loaded.create_character(next, 10, "C", LOOK)?.0 > second.0);
    Ok(())
}

#[test]
fn failed_rename_preserves_destination_and_cleans_temporary_file() -> TestResult {
    let dir = TestDir::create()?;
    let path = dir.0.join("accounts.json");
    fs::create_dir(&path)?;
    assert!(AccountStore::new().save_atomic(&path).is_err());
    assert!(path.is_dir());
    assert_eq!(fs::read_dir(&dir.0)?.count(), 1);
    Ok(())
}

#[test]
fn corrupted_snapshots_fail_before_becoming_live() -> TestResult {
    let dir = TestDir::create()?;
    let path = dir.0.join("accounts.json");
    let mut store = AccountStore::new();
    let id = store.sign_in_google(&identity("subject"))?;
    let first = store.create_character(id, 1, "Name", LOOK)?;
    store.award_battle_reward(first, 0, 20, RegionId::Valdoria)?;
    store.craft_recipe(id, first, "sun_charm", "tx")?;
    store.create_character(id, 2, "Other", MAX_LOOK)?;
    store.sign_in_google(&identity("other"))?;
    store.save_atomic(&path)?;
    let original: serde_json::Value = serde_json::from_reader(File::open(&path)?)?;
    for (pointer, value) in [
        ("/0/characters/0/appearance/0", serde_json::json!(8)),
        ("/0/characters/0/equipment_bytes/2", serde_json::json!(4)),
        ("/0/characters/0/name", serde_json::json!("")),
        (
            "/0/characters/0/craft_receipts/tx/char_id",
            serde_json::json!(2),
        ),
        ("/0/characters/0/processed_txs", serde_json::json!([])),
        ("/0/characters/1/id", serde_json::json!(1)),
        ("/0/characters/1/request_id", serde_json::json!(1)),
        ("/1/id", serde_json::json!(1)),
        ("/1/google_sub", serde_json::json!("subject")),
        ("/1/google_sub", serde_json::json!("")),
    ] {
        let mut bad = original.clone();
        *bad.pointer_mut(pointer).ok_or("missing snapshot field")? = value;
        fs::write(&path, bad.to_string())?;
        assert!(AccountStore::load(&path).is_err(), "{pointer}");
    }
    fs::write(&path, "[{")?;
    assert!(AccountStore::load(&path).is_err());
    Ok(())
}
