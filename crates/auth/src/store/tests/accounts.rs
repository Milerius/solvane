use super::*;

#[test]
fn guest_retries_upgrades_and_signs_in_with_the_same_roster() -> TestResult {
    let mut store = AccountStore::new();
    let guest = store.create_guest()?;
    let look = CharacterAppearance::from_bytes(LOOK).ok_or("invalid fixture")?;
    let first = store.create_character(guest, 15, "Sélène", look)?;
    assert_eq!(store.create_character(guest, 15, "Sélène", LOOK)?, first);
    let second = store.create_character(guest, 16, "さくら", MAX_LOOK)?;
    assert_ne!(first, second);
    let before = store.account(guest).ok_or("missing guest")?;
    assert!(before.google_sub.is_none());
    let roster = before.characters.clone();
    assert_eq!(roster.len(), 2);
    assert_eq!(roster[0].appearance.to_bytes(), LOOK);
    assert_eq!(roster[1].appearance.to_bytes(), MAX_LOOK);

    let mut user = identity("10500");
    assert_eq!(store.link_google(guest, &user)?, guest);
    assert_eq!(store.link_google(guest, &user)?, guest);
    user.email = Some("changed@example.org".into());
    let recovered = store.sign_in_google(&user)?;
    assert_eq!(guest, recovered);
    assert_eq!(
        store.create_character(recovered, 15, "Changed", [0; 12])?,
        first
    );
    let account = store.account(recovered).ok_or("missing linked account")?;
    assert_eq!(account.google_sub.as_deref(), Some("10500"));
    assert_eq!(account.characters, roster);
    Ok(())
}

#[test]
fn subject_and_account_conflicts_leave_all_indexes_intact() -> TestResult {
    let mut store = AccountStore::new();
    let first = identity("first");
    let other = identity("other");
    let owner = store.sign_in_google(&first)?;
    let guest = store.create_guest()?;
    store.create_character(owner, 1, "A", LOOK)?;
    store.create_character(guest, 1, "B", MAX_LOOK)?;
    let before = store.clone();
    assert_eq!(
        store.link_google(guest, &first),
        Err(StoreError::GoogleAlreadyLinked)
    );
    assert_eq!(
        store.link_google(owner, &other),
        Err(StoreError::AccountAlreadyLinked)
    );
    assert_eq!(
        store.link_google(AccountId(99), &other),
        Err(StoreError::UnknownAccount)
    );
    assert_eq!(store.sign_in_google(&first)?, owner);
    assert_eq!(store, before);
    assert_eq!(store.link_google(guest, &other)?, guest);
    assert_eq!(store.sign_in_google(&other)?, guest);
    Ok(())
}

#[test]
fn invalid_credentials_do_not_allocate_an_account() {
    let mut store = AccountStore::new();
    for username in [" xy ", "no space", "Mirá", "a@b", &"a".repeat(25)] {
        assert_eq!(
            store.register_account(username, None, "password", [0; 16]),
            Err(StoreError::InvalidUsername)
        );
    }
    for email in [
        "a@b",
        "@host.com",
        "x@@a.b",
        "a@.com",
        "a@b.",
        "a@b..c",
        "a b@c.d",
        "a@b.c\0",
        &format!("{}@a.b", "a".repeat(117)),
    ] {
        assert_eq!(
            store.register_account("Mira", Some(email), "password", [0; 16]),
            Err(StoreError::InvalidEmail)
        );
    }
    for password in ["1234567", &"🌙".repeat(129)] {
        assert_eq!(
            store.register_account("Mira", None, password, [0; 16]),
            Err(StoreError::WeakPassword)
        );
    }
    assert_eq!(store, AccountStore::new());
}

#[test]
fn password_upgrade_preserves_roster_rebuilds_indexes_and_revokes_durably() -> TestResult {
    let dir = TestDir::create()?;
    let path = dir.0.join("accounts.json");
    let mut store = AccountStore::new();
    let id = store.create_guest()?;
    let hero = store.create_character(id, 1, "Mira", LOOK)?;
    store.award_battle_reward(hero, 160, 20, RegionId::Valdoria)?;
    let roster = store.account(id).ok_or("no guest")?.characters.clone();
    let email = Some("Mira@Example.org");
    assert_eq!(
        store.upgrade_guest_account(id, "  Mira-7_ ", email, "password", [2; 16])?,
        id
    );
    assert_eq!(store.revoke_sessions(id)?, 1);
    store.save_atomic(&path)?;
    let mut loaded = AccountStore::load(path)?;
    assert_eq!(loaded, store);
    let account = loaded.account(id).ok_or("lost account")?;
    assert!(!account.is_guest());
    assert_eq!(account.characters, roster);
    assert_eq!(account.username.as_deref(), Some("Mira-7_"));
    assert_eq!(account.session_epoch, 1);
    for identifier in ["mIRA-7_", "mira@example.ORG"] {
        assert_eq!(loaded.authenticate_password(identifier, "password")?, id);
    }
    for identifier in ["Mira-7_", "nobody"] {
        assert_eq!(
            loaded.authenticate_password(identifier, "incorrect"),
            Err(StoreError::InvalidCredentials)
        );
    }
    assert_eq!(
        loaded.upgrade_guest_account(id, "Other", None, "password", [3; 16]),
        Err(StoreError::AccountAlreadyRegistered)
    );
    assert_eq!(
        loaded.register_account("mira-7_", None, "password", [3; 16]),
        Err(StoreError::UsernameTaken)
    );
    assert_eq!(
        loaded.register_account("Other", Some("mira@example.org"), "password", [3; 16]),
        Err(StoreError::EmailTaken)
    );
    assert_eq!(loaded, store);
    let other = loaded.register_account("Other", Some(""), &"🌙".repeat(8), [3; 16])?;
    assert_eq!(loaded.account(other).ok_or("no account")?.email, None);
    Ok(())
}
