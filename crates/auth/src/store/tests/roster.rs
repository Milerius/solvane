use super::*;

#[test]
fn creation_retries_are_account_scoped_and_preserve_edits() -> TestResult {
    let mut store = AccountStore::new();
    let first = store.create_guest()?;
    let second = store.create_guest()?;
    let id = store.create_character(first, 1, "A", LOOK)?;
    assert_ne!(store.create_character(second, 1, "B", LOOK)?, id);
    store.rename_character(first, id, "🦊")?;
    store.update_appearance(first, id, MAX_LOOK)?;
    assert_eq!(store.create_character(first, 1, "A", LOOK)?, id);
    let characters = &store.account(first).ok_or("missing account")?.characters;
    assert_eq!(characters.len(), 1);
    assert_eq!(characters[0].name, "🦊");
    assert_eq!(characters[0].appearance.to_bytes(), MAX_LOOK);
    Ok(())
}

#[test]
fn creation_and_rename_enforce_scalar_count_and_controls() -> TestResult {
    let mut store = AccountStore::new();
    let account = store.create_guest()?;
    let longest = "🌙".repeat(20);
    let id = store.create_character(account, 1, &longest, LOOK)?;
    let before = store.clone();
    for bad in ["", &"🌙".repeat(21), "a\0b", "A\n", "\u{0085}", "\t"] {
        assert_eq!(
            store.create_character(account, 2, bad, LOOK),
            Err(StoreError::InvalidName)
        );
        assert_eq!(
            store.rename_character(account, id, bad),
            Err(StoreError::InvalidName)
        );
    }
    assert_eq!(store, before);
    assert_ne!(store.create_character(account, 2, "星", LOOK)?, id);
    Ok(())
}

#[test]
fn invalid_appearance_and_foreign_edits_cannot_modify_state() -> TestResult {
    let mut store = AccountStore::new();
    let account = store.create_guest()?;
    let other = store.create_guest()?;
    let id = store.create_character(account, 1, "Hero", LOOK)?;
    let before = store.clone();
    let mut forged = CharacterAppearance::from_bytes(LOOK).ok_or("invalid fixture")?;
    forged.dyes.hair = 64;
    assert_eq!(
        store.create_character(account, 2, "Hero", forged),
        Err(StoreError::InvalidAppearance)
    );
    assert_eq!(
        store.update_appearance(account, id, forged),
        Err(StoreError::InvalidAppearance)
    );
    for index in 0..12 {
        let mut bad = MAX_LOOK;
        bad[index] += 1;
        assert_eq!(
            store.update_appearance(account, id, bad),
            Err(StoreError::InvalidAppearance)
        );
    }
    assert_eq!(
        store.rename_character(other, id, "Taken"),
        Err(StoreError::UnknownCharacter)
    );
    assert_eq!(
        store.update_appearance(other, id, MAX_LOOK),
        Err(StoreError::UnknownCharacter)
    );
    assert_eq!(
        store.create_character(AccountId(0), 2, "A", LOOK),
        Err(StoreError::UnknownAccount)
    );
    assert_eq!(store, before);
    Ok(())
}

#[test]
fn realm_retries_cannot_alias_another_realms_character_after_reload() -> TestResult {
    let dir = TestDir::create()?;
    let path = dir.0.join("accounts.json");
    let mut store = AccountStore::new();
    let owner = store.create_guest()?;
    let first = store.create_character(owner, 1, "Mira", LOOK)?;
    let next = store.create_character_in_realm(owner, 1, "kaelis", "Lune", MAX_LOOK, None)?;
    assert_ne!(first, next);
    store.set_preferred_realm(owner, "kaelis")?;
    store.save_atomic(&path)?;
    let mut loaded = AccountStore::load(path)?;
    assert_eq!(
        loaded.set_preferred_realm(owner, "other"),
        Err(StoreError::UnknownRealm)
    );
    assert_eq!(
        loaded.create_character_in_realm(owner, 1, "other", "Lune", LOOK, None),
        Err(StoreError::UnknownRealm)
    );
    assert_eq!(
        loaded.create_character_in_realm(owner, 1, "kaelis", "Retry", LOOK, None)?,
        next
    );
    assert_eq!(loaded, store);
    let account = loaded.account(owner).ok_or("missing guest")?;
    assert_eq!(account.preferred_realm.as_deref(), Some("kaelis"));
    assert_eq!(account.characters[1].realm_id, "kaelis");
    Ok(())
}

#[test]
fn names_are_unique_only_within_the_owners_realm() -> TestResult {
    let mut store = AccountStore::new();
    let owner = store.create_guest()?;
    let other = store.create_guest()?;
    let first = store.create_character(owner, 1, " Sélène ", LOOK)?;
    store.create_character(other, 1, "SÉLÈNE", LOOK)?;
    store.create_character_in_realm(owner, 1, "kaelis", "Sélène", LOOK, None)?;
    let second = store.create_character(owner, 2, "Lune", LOOK)?;
    let before = store.clone();
    assert_eq!(
        store.create_character(owner, 3, "sÉlÈne", LOOK),
        Err(StoreError::NameTaken)
    );
    assert_eq!(
        store.rename_character(owner, second, " SÉLÈNE"),
        Err(StoreError::NameTaken)
    );
    assert_eq!(store, before);
    store.rename_character(owner, first, "Sélène")?;
    store.create_character(owner, 3, "Mira", LOOK)?;
    Ok(())
}

#[test]
fn full_rosters_still_accept_retries_without_changing_selection() -> TestResult {
    let mut store = AccountStore::new();
    let owner = store.create_guest()?;
    for realm in [DEFAULT_REALM_ID, "kaelis"] {
        let first = store.create_character_in_realm(owner, 1, realm, "Mira", LOOK, None)?;
        for key in 2..=5 {
            let name = format!("Hero {key}");
            let id = store.create_character_in_realm(owner, key, realm, &name, LOOK, None)?;
            assert_eq!(
                store.account(owner).ok_or("no owner")?.active_char_by_realm[realm],
                id
            );
        }
        let before = store.clone();
        assert_eq!(
            store.create_character_in_realm(owner, 6, realm, "Six", LOOK, None),
            Err(StoreError::RosterFull)
        );
        assert_eq!(
            store.create_character_in_realm(owner, 1, realm, "Mira", [255; 12], None)?,
            first
        );
        assert_eq!(store, before);
    }
    Ok(())
}

#[test]
fn missing_and_stale_selections_fall_back_only_within_the_preferred_realm() -> TestResult {
    let mut store = AccountStore::new();
    let owner = store.create_guest()?;
    let first = store.create_character(owner, 1, "Mira", LOOK)?;
    let last = store.create_character(owner, 2, "Lune", LOOK)?;
    let away = store.create_character_in_realm(owner, 1, "kaelis", "Guest", LOOK, None)?;
    let mut legacy = serde_json::to_value(store.account(owner))?;
    legacy
        .as_object_mut()
        .ok_or("no owner")?
        .remove("active_char_by_realm");
    let mut account: Account = serde_json::from_value(legacy)?;
    assert!(account.active_char_by_realm.is_empty());
    assert_eq!(account.active_character().map(|c| c.id), Some(last));
    for id in [away, CharId(999)] {
        account
            .active_char_by_realm
            .insert(DEFAULT_REALM_ID.into(), id);
        assert_eq!(account.active_character().map(|c| c.id), Some(last));
    }
    assert_eq!(store.select_character(owner, away)?, away);
    assert_eq!(store.select_character(owner, first)?, first);
    let account = store.account(owner).ok_or("no owner")?;
    assert_eq!(account.preferred_realm.as_deref(), Some(DEFAULT_REALM_ID));
    assert_eq!(account.active_character().map(|c| c.id), Some(first));
    store.set_preferred_realm(owner, "vespera")?;
    assert!(
        store
            .account(owner)
            .ok_or("no owner")?
            .active_character()
            .is_none()
    );
    Ok(())
}

#[test]
fn deletion_requires_ownership_and_exact_confirmation_and_frees_the_request() -> TestResult {
    let mut store = AccountStore::new();
    let owner = store.create_guest()?;
    let other = store.create_guest()?;
    let first = store.create_character(owner, 1, " Mira ", LOOK)?;
    let second = store.create_character(owner, 2, "Lune", LOOK)?;
    let away = store.create_character_in_realm(owner, 1, "kaelis", "Mira", LOOK, None)?;
    store.select_character(owner, first)?;
    let before = store.clone();
    assert_eq!(
        store.select_character(other, first),
        Err(StoreError::UnknownCharacter)
    );
    assert_eq!(
        store.delete_character(other, first, "Mira"),
        Err(StoreError::UnknownCharacter)
    );
    assert_eq!(
        store.delete_character(owner, first, "mira"),
        Err(StoreError::NameMismatch)
    );
    assert_eq!(store, before);
    store.delete_character(owner, first, "Mira  ")?;
    let account = store.account(owner).ok_or("no owner")?;
    assert_eq!(account.active_character().map(|c| c.id), Some(second));
    assert_eq!(account.active_char_by_realm[DEFAULT_REALM_ID], second);
    assert_eq!(account.active_char_by_realm["kaelis"], away);
    let replacement = store.create_character(owner, 1, "Mira", MAX_LOOK)?;
    assert_ne!(replacement, first);
    store.delete_character(owner, second, "Lune")?;
    let account = store.account(owner).ok_or("no owner")?;
    assert_eq!(account.active_character().map(|c| c.id), Some(replacement));
    store.delete_character(owner, replacement, "Mira")?;
    let account = store.account(owner).ok_or("no owner")?;
    assert!(account.active_character().is_none());
    assert!(!account.active_char_by_realm.contains_key(DEFAULT_REALM_ID));
    assert_eq!(
        store.create_character_in_realm(owner, 1, "kaelis", "Mira", LOOK, None)?,
        away
    );
    Ok(())
}

#[test]
fn reload_does_not_reassign_a_deleted_character_id() -> TestResult {
    let dir = TestDir::create()?;
    let path = dir.0.join("accounts.json");
    let mut store = AccountStore::new();
    let owner = store.create_guest()?;
    let first = store.create_character(owner, 1, "Mira", LOOK)?;
    let second = store.create_character(owner, 2, "Lune", LOOK)?;
    store.delete_character(owner, second, "Lune")?;
    store.delete_character(owner, first, "Mira")?;
    store.save_atomic(&path)?;
    let mut loaded = AccountStore::load(path)?;
    assert_eq!(loaded, store);
    let replacement = loaded.create_character(owner, 2, "Lune", LOOK)?;
    assert!(replacement.0 > second.0);
    Ok(())
}
