use super::*;
use crate::{SessionError, store::PasswordCheck};

#[test]
fn imported_credentials_require_valid_indexes_and_never_serialize_secrets_into_errors() -> TestResult
{
    let mut store = AccountStore::new();
    let owner = store.create_guest()?;
    let base = store.account(owner).ok_or("missing guest")?;
    for case in 0..5 {
        let mut bad = base.clone();
        match case {
            0 => bad.username = Some("!?!".into()),
            1 => bad.email = Some("not-an-email".into()),
            2 => bad.email = Some("mira@example..org".into()),
            3 => bad.email = Some("mira@private name.org".into()),
            _ => bad.preferred_realm = Some("unassigned".into()),
        }
        assert_eq!(
            AccountStore::from_accounts(vec![bad]).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
    }
    assert_eq!(
        PasswordCheck::from_lookup(None).verify("a"),
        Err(StoreError::InvalidCredentials)
    );
    assert_eq!(
        StoreError::UnknownAccount.to_string(),
        "account operation failed (UnknownAccount)"
    );
    assert_eq!(SessionError::Expired.to_string(), "expired session token");
    assert_eq!(SessionError::Invalid.to_string(), "invalid session token");
    assert_eq!(
        store.save_atomic("").unwrap_err().kind(),
        io::ErrorKind::InvalidInput
    );
    Ok(())
}

#[test]
fn malformed_starting_gear_or_legacy_receipt_cannot_repopulate_a_roster() -> TestResult {
    let mut store = AccountStore::new();
    let a = store.create_guest()?;
    assert_eq!(
        store.create_character_with_equipment(a, 1, "Mira", LOOK, Some([255; 4])),
        Err(StoreError::InvalidAppearance)
    );
    let invalid = kernel::EquipmentLoadout {
        helm: 255,
        weapon: 0,
        offhand: 0,
        cloak: 0,
    };
    assert_eq!(
        store.create_character_in_realm(a, 1, DEFAULT_REALM_ID, "Mira", LOOK, Some(invalid)),
        Err(StoreError::InvalidAppearance)
    );
    store.create_character(a, 1, "Mira", LOOK)?;
    let mut invalid_realm = store.account(a).ok_or("missing guest")?.clone();
    invalid_realm.characters[0].realm_id = "unassigned".into();
    assert_eq!(
        AccountStore::from_accounts(vec![invalid_realm])
            .unwrap_err()
            .kind(),
        io::ErrorKind::InvalidData
    );
    let mut hero = store.account(a).ok_or("missing guest")?.characters[0].clone();
    hero.processed_txs.push("legacy".into());
    let receipt = CharacterSummary::from(&hero);
    assert_eq!(hero.craft_recipe("sun_charm", "legacy")?, receipt);
    let raw = serde_json::to_string(&receipt)?;
    let duplicate = format!(r#"{{"char_id":7,{}"#, &raw[1..]);
    assert!(serde_json::from_str::<CharacterSummary>(&duplicate).is_err());
    for bad in ["null", "[]", "{}", r#"{"name":37}"#, r#"{"level":-1}"#] {
        assert!(serde_json::from_str::<CharacterSummary>(bad).is_err());
    }
    let mut data = serde_json::to_value(receipt)?;
    data["inventory"] = serde_json::json!({});
    data["appearance_bytes"] = serde_json::json!(([255; 12]));
    assert!(serde_json::from_value::<CharacterSummary>(data).is_err());
    Ok(())
}
