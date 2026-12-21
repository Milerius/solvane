use super::*;

const SELECT_HERO: &str = "POST /api/character/select";
const DELETE_HERO: &str = "POST /api/character/delete";

#[tokio::test]
async fn create_and_edit_reject_duplicate_names_but_accept_retries_and_self_edits() -> TestResult {
    let app = crate::routes();
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    let header = guest.authorization()?;
    let create = json!({"request_id":1,"name":"Mira","appearance_bytes":LOOK});
    let mut invalid_realm = create.clone();
    invalid_realm["realm_id"] = json!(7);
    assert_eq!(
        request(&app, CREATE, &header, &invalid_realm, 400)
            .await?
            .body,
        "unknown_realm"
    );
    let hero = request(&app, CREATE, &header, &create, 200).await?.body;
    let duplicate = json!({"request_id":2,"name":" mIRA ","appearance_bytes":LOOK});
    assert_eq!(
        request(&app, CREATE, &header, &duplicate, 409).await?.body,
        "name_taken"
    );
    assert_eq!(
        request(&app, CREATE, &header, &create, 200).await?.body,
        hero
    );
    let mut edit = json!({"char_id":1,"name":" mIRA ","appearance_bytes":LOOK});
    assert_eq!(
        request(&app, EDIT, &header, &edit, 409).await?.body,
        "name_taken"
    );
    edit["char_id"] = hero["char_id"].clone();
    edit["name"] = json!("MIRA");
    let renamed = request(&app, EDIT, &header, &edit, 200).await?.body;
    assert_eq!(renamed["name"], "MIRA");
    let roster = request(&app, SESSION, &header, &Value::Null, 200)
        .await?
        .body;
    assert_eq!(roster["characters"][0], guest.body["characters"][0]);
    assert_eq!(roster["characters"][1], renamed);
    Ok(())
}

#[tokio::test]
async fn selection_and_deletion_require_an_authenticated_owner() -> TestResult {
    let app = crate::routes();
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    let other = request(&app, GUEST, "", &Value::Null, 200).await?;
    let body = json!({"char_id":1,"confirm_name":"Guest"});
    let header = other.authorization()?;
    for route in [SELECT_HERO, DELETE_HERO] {
        request(&app, route, "", &body, 401).await?;
        assert_eq!(
            request(&app, route, &header, &body, 404).await?.body,
            "unknown_character"
        );
        request(&app, route, &header, &json!({"char_id":"1"}), 400).await?;
    }
    request(&app, LOGOUT, &header, &Value::Null, 200).await?;
    for route in [SELECT_HERO, DELETE_HERO] {
        request(&app, route, &header, &body, 401).await?;
    }
    let saved = request(&app, SESSION, &guest.authorization()?, &Value::Null, 200).await?;
    assert_eq!(saved.body, guest.body);
    Ok(())
}

#[tokio::test]
async fn failed_roster_writes_publish_neither_selection_nor_deletion() -> TestResult {
    let dir = TestDir::create()?;
    let app = dir.app()?;
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    let header = guest.authorization()?;
    let create = json!({"request_id":1,"name":"Mira","appearance_bytes":LOOK});
    request(&app, CREATE, &header, &create, 200).await?;
    let before = request(&app, SESSION, &header, &Value::Null, 200).await?;
    dir.fail_inserts("accounts")?;
    for (route, payload) in [
        (SELECT, json!({"realm_id":"kaelis","create_starter":false})),
        (SELECT_HERO, json!({"char_id":1})),
        (DELETE_HERO, json!({"char_id":2,"confirm_name":"Mira"})),
    ] {
        request(&app, route, &header, &payload, 503).await?;
        let current = request(&app, SESSION, &header, &Value::Null, 200).await?;
        assert_eq!(current.body, before.body);
    }
    dir.restore_writes()?;
    assert_eq!(
        request(&app, CREATE, &header, &create, 200).await?.body,
        before.body["characters"][1]
    );
    Ok(())
}

#[tokio::test]
async fn delete_checks_confirmation_and_persists_fallback_and_empty_selection() -> TestResult {
    let dir = TestDir::create()?;
    let app = dir.app()?;
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    let header = guest.authorization()?;
    let create = json!({"request_id":1,"name":"Mira","appearance_bytes":LOOK});
    let hero = request(&app, CREATE, &header, &create, 200).await?.body;
    let mut delete = json!({"char_id":hero["char_id"],"confirm_name":"mira"});
    let before = request(&app, SESSION, &header, &Value::Null, 200).await?;
    let rejected = request(&app, DELETE_HERO, &header, &delete, 400).await?;
    assert_eq!(rejected.body, "name_mismatch");
    assert_eq!(
        request(&app, SESSION, &header, &Value::Null, 200)
            .await?
            .body,
        before.body
    );
    delete["confirm_name"] = json!(" Mira ");
    let fallback = request(&app, DELETE_HERO, &header, &delete, 200)
        .await?
        .body;
    assert_eq!(fallback, guest.body);
    let app = dir.app()?;
    assert_eq!(
        request(&app, SESSION, &header, &Value::Null, 200)
            .await?
            .body,
        fallback
    );
    request(&app, DELETE_HERO, &header, &delete, 404).await?;
    let last = json!({"char_id":1,"confirm_name":"Guest"});
    let empty = request(&app, DELETE_HERO, &header, &last, 200).await?.body;
    assert_eq!(empty.get("active_char_id"), Some(&Value::Null));
    assert_eq!(empty["active_char_by_realm"], json!({}));
    assert_eq!(empty["characters"], json!([]));
    let app = dir.app()?;
    assert_eq!(
        request(&app, SESSION, &header, &Value::Null, 200)
            .await?
            .body,
        empty
    );
    let replacement = request(&app, CREATE, &header, &create, 200).await?;
    assert_ne!(replacement.body["char_id"], hero["char_id"]);
    Ok(())
}

#[tokio::test]
async fn world_join_after_restart_binds_the_selected_hero_and_its_progression() -> TestResult {
    use futures_util::{SinkExt, StreamExt};
    use proto::{WorldClientIntent, WorldServerEnvelope};

    let dir = TestDir::create()?;
    let accounts = dir.db()?;
    let app = crate::routes_with_auth(Arc::new(Auth::new(accounts.clone(), b"test", None)));
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    let header = guest.authorization()?;
    let gear = [2, 0, 2, 1];
    let mira = json!({"request_id":1,"name":"Mira","appearance_bytes":LOOK,"equipment_bytes":gear});
    let hero = request(&app, CREATE, &header, &mira, 200).await?.body;
    assert_eq!(hero["char_id"], 2);
    accounts
        .award_party(vec![(CharId(2), AccountId(1))], 120, 45, RegionId::Solmere)
        .await?;
    let lune = json!({"request_id":2,"name":"Lune","appearance_bytes":LOOK});
    request(&app, CREATE, &header, &lune, 200).await?;
    let away = json!({"realm_id":"kaelis","create_starter":false});
    request(&app, SELECT, &header, &away, 200).await?;
    let select = json!({"char_id":2});
    let chosen = request(&app, SELECT_HERO, &header, &select, 200)
        .await?
        .body;
    assert_eq!(chosen["preferred_realm"], "orelia");
    assert_eq!(chosen["active_char_id"], 2);
    assert_eq!(chosen["active_char_by_realm"]["orelia"], 2);
    let app = dir.app()?;
    assert_eq!(
        request(&app, SESSION, &header, &Value::Null, 200)
            .await?
            .body,
        chosen
    );
    let (mut socket, listener) = bound_socket(app, &guest).await?;
    socket
        .send(world_message(
            1,
            WorldClientIntent::Join {
                name: "Ignored".into(),
                class: ClassId::AEGISWARDEN,
                appearance: default_appearance(ClassId::AEGISWARDEN).to_bytes(),
                equipment: Some([0; 4]),
                locale: i18n::Locale::En,
            },
        )?)
        .await?;
    let welcome = socket.next().await.ok_or("closed")??;
    let WorldServerEnvelope::Welcome {
        char_id,
        equipment,
        players,
        progression,
        ..
    } = proto::decode_world_server(&welcome.into_data())?
    else {
        return Err("missing welcome".into());
    };
    assert_eq!(char_id, CharId(2));
    let player = players
        .iter()
        .find(|p| p.char_id == char_id)
        .ok_or("missing hero")?;
    assert_eq!(player.name, "Mira");
    assert_eq!(player.class, ClassId::RIFTWEAVER);
    assert_eq!(player.appearance, LOOK);
    let gear = [1, 0, 0, 0];
    assert_eq!(player.equipment, gear);
    assert_eq!(equipment, gear);
    assert_eq!(
        progression,
        proto::ProgressionSnapshot {
            level: 2,
            xp: 20,
            kamas: 45,
            seals: [0, 1, 0],
        }
    );
    socket.close(None).await?;
    listener.abort();
    Ok(())
}
