use super::*;

#[tokio::test(start_paused = true)]
async fn live_bot_controls_share_the_socket_room_and_reject_invalid_counts() -> TestResult {
    use futures_util::{SinkExt, StreamExt};
    use proto::{WorldClientIntent as Intent, WorldServerEnvelope as Frame};

    const GET: &str = "GET /api/bots";
    const SET: &str = "POST /api/bots";
    let auth = Arc::new(Auth::in_memory());
    let app = crate::routes_with_auth(auth.clone());
    let initial = request(&app, GET, "", &Value::Null, 200).await?.body;
    assert_eq!(initial["count"], 0);
    assert_eq!(initial["total_online"], 0);
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    auth.accounts
        .db
        .award_party(vec![(CharId(1), AccountId(1))], 45, 25, RegionId::Valdoria)
        .await?;
    let (mut client, listener) = bound_socket(app.clone(), &guest).await?;
    let result = request(&app, SET, "", &json!({"count":16}), 200).await?;
    assert_eq!(result.body, json!({"count":16,"total_online":16}));
    client
        .send(world_message(
            1,
            Intent::Join {
                name: "Guest".into(),
                class: ClassId::RIFTWEAVER,
                appearance: LOOK,
                equipment: None,
                locale: i18n::Locale::En,
            },
        )?)
        .await?;
    let welcome = client.next().await.ok_or("closed")??;
    let Frame::Welcome {
        total_online,
        players,
        ..
    } = proto::decode_world_server(&welcome.into_data())?
    else {
        return Err("missing welcome".into());
    };
    assert_eq!(total_online, 17);
    assert!(players.iter().any(|p| sim_core::is_bot_id(p.char_id)));
    for count in [30, 60] {
        let result = request(&app, SET, "", &json!({"count":count}), 200).await?;
        assert_eq!(result.body, json!({"count":count,"total_online":count+1}));
    }
    for invalid in [json!(-1), json!(61), json!(1.5), json!("30"), Value::Null] {
        request(&app, SET, "", &json!({"count":invalid}), 400).await?;
    }
    let update = client.next().await.ok_or("closed")??;
    let Frame::Snapshot {
        total_online,
        players,
        server_tick_us,
        ..
    } = proto::decode_world_server(&update.into_data())?
    else {
        return Err("missing snapshot".into());
    };
    assert_eq!(total_online, 61);
    assert!(players.len() > 1 && players.len() <= 32);
    assert!(server_tick_us > 0);
    let status = request(&app, GET, "", &Value::Null, 200).await?;
    assert_eq!(
        status.body,
        json!({"count":60,"total_online":61,"server_tick_us":server_tick_us})
    );
    let empty = request(&app, SET, "", &json!({"count":0}), 200).await?;
    assert_eq!(empty.body, json!({"count":0,"total_online":1}));
    let update = client.next().await.ok_or("closed")??;
    let Frame::Snapshot {
        total_online,
        players,
        ..
    } = proto::decode_world_server(&update.into_data())?
    else {
        return Err("missing snapshot".into());
    };
    assert_eq!(total_online, 1);
    assert_eq!(players.len(), 1);
    assert_eq!(players[0].char_id, CharId(1));
    client.close(None).await?;
    listener.abort();
    Ok(())
}

#[tokio::test(start_paused = true)]
async fn world_chat_authenticates_senders_and_bounds_unicode_and_history() -> TestResult {
    let app = crate::routes();
    let a = request(&app, GUEST, "", &Value::Null, 200)
        .await?
        .authorization()?;
    let b = request(&app, GUEST, "", &Value::Null, 200)
        .await?
        .authorization()?;
    let edit = json!({"name":"Sélène", "appearance_bytes":LOOK});
    request(&app, EDIT, &a, &edit, 200).await?;
    let post = json!({"char_id":1, "name":"Fake", "class":7, "region":"Solmere",
        "text":format!(" \nA\0B\t{}", "星".repeat(150))});
    request(&app, CHAT, "", &Value::Null, 401).await?;
    request(&app, SEND, "Authorization: Bearer fake\r\n", &post, 401).await?;
    request(&app, SEND, &b, &post, 404).await?;
    request(&app, SEND, &a, &json!({"text":" \n\t "}), 400).await?;
    request(&app, SEND, &a, &json!({"text":"hi","region":3}), 400).await?;
    assert_eq!(
        request(&app, CHAT, &b, &Value::Null, 200).await?.body,
        json!([])
    );
    let reply = request(&app, SEND, &a, &post, 200).await?;
    assert_eq!(
        reply.body,
        json!({"id":1, "char_id":1, "name":"Sélène", "class":1,
        "region":"Solmere", "text":format!("AB{}", "星".repeat(138))})
    );
    assert_eq!(
        request(&app, CHAT, &b, &Value::Null, 200).await?.body,
        json!([reply.body])
    );
    // Exercise public history rollover outside the duplicate-message window.
    for id in 2..=52 {
        tokio::time::advance(std::time::Duration::from_secs(61)).await;
        let msg = request(&app, SEND, &b, &json!({"text":"hey"}), 200).await?;
        assert_eq!(msg.body["id"], id);
        assert_eq!(msg.body["char_id"], 2);
        assert_eq!(msg.body["region"], "Valdoria");
    }
    let history = request(&app, CHAT, &a, &Value::Null, 200).await?;
    let messages = history.body.as_array().ok_or("invalid history")?;
    assert_eq!(messages.len(), 50);
    for (i, msg) in messages.iter().enumerate() {
        assert_eq!(msg["id"], i + 3);
    }
    Ok(())
}

#[tokio::test]
async fn http_and_world_joins_share_the_database_and_id_sequence() -> TestResult {
    use futures_util::{SinkExt, StreamExt};
    use proto::{WorldClientEnvelope, WorldClientIntent, WorldServerEnvelope};
    use tokio_tungstenite::{client_async, tungstenite::Message};

    let dir = TestDir::create()?;
    let app = dir.app()?;
    let first = request(&app, GUEST, "", &Value::Null, 200).await?;
    assert_eq!(first.body["characters"][0]["char_id"], 1);
    let (client, server) = duplex(8192);
    let world = app.clone();
    let listener = tokio::spawn(async move { axum::serve(Loopback(Some(server)), world).await });
    let (mut socket, _) = client_async("ws://localhost/ws/world", client).await?;
    let join = WorldClientEnvelope {
        version: proto::WORLD_PROTOCOL_VERSION,
        seq: 1,
        intent: WorldClientIntent::Join {
            name: "Mira".into(),
            class: ClassId::RIFTWEAVER,
            appearance: LOOK,
            equipment: Some([2, 0, 2, 1]),
            locale: i18n::Locale::En,
        },
    };
    socket
        .send(Message::Binary(proto::encode_world_client(&join)?.into()))
        .await?;
    let welcome = socket.next().await.ok_or("socket closed")??;
    assert!(matches!(
        proto::decode_world_server(&welcome.into_data())?,
        WorldServerEnvelope::Welcome {
            char_id: CharId(2),
            equipment: [1, 0, 0, 0],
            ..
        }
    ));
    socket.close(None).await?;
    listener.abort();
    let mira = dir.db()?.get_account(AccountId(2)).await?;
    assert_eq!(mira.characters[0].appearance.to_bytes(), LOOK);
    assert_eq!(mira.characters[0].equipment_bytes, [1, 0, 0, 0]);
    assert_eq!(mira.characters[0].name, "Mira");
    let third = request(&app, GUEST, "", &Value::Null, 200).await?;
    assert_eq!(third.body["characters"][0]["char_id"], 3);
    Ok(())
}

#[tokio::test]
async fn forged_world_session_fails_before_upgrade_without_allocating_a_guest() -> TestResult {
    use tokio_tungstenite::tungstenite::Error;
    let dir = TestDir::create()?;
    let app = dir.app()?;
    let mut guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    guest.body["session_token"] = json!(SessionSigner::new([9; 32]).mint(AccountId(1), u64::MAX));
    let Err(error) = bound_socket(app.clone(), &guest).await else {
        return Err("unverified account upgraded".into());
    };
    let Some(Error::Http(reply)) = error.downcast_ref::<Error>() else {
        return Err(error);
    };
    assert_eq!(reply.status(), StatusCode::UNAUTHORIZED);
    let another = request(&app, GUEST, "", &Value::Null, 200).await?;
    assert_eq!(another.body["account_id"], 2);
    Ok(())
}

#[tokio::test]
async fn bound_world_socket_uses_saved_identity_and_commits_edits_to_disk() -> TestResult {
    use futures_util::{SinkExt, StreamExt};
    use proto::{WorldClientIntent as Intent, WorldServerEnvelope as Frame};

    let dir = TestDir::create()?;
    let app = dir.app()?;
    let guest = request(&app, GUEST, "", &Value::Null, 200).await?;
    let (mut socket, listener) = bound_socket(app, &guest).await?;
    verify_saved_join(&mut socket, "Guest", [1, 1, 0, 0]).await?;
    socket
        .send(world_message(
            2,
            Intent::SetAppearance {
                name: "Mira".into(),
                appearance: LOOK,
                equipment: [1, 2, 2, 0],
            },
        )?)
        .await?;
    let saved = tokio::time::timeout(std::time::Duration::from_secs(2), async {
        loop {
            let frame = socket.next().await.ok_or("closed")??;
            if let Frame::Snapshot {
                last_seq: 2,
                players,
                ..
            } = proto::decode_world_server(&frame.into_data())?
            {
                return TestResult::Ok(players);
            }
        }
    })
    .await??;
    assert_eq!(saved[0].appearance, LOOK);
    assert_eq!(saved[0].equipment, [1, 2, 2, 0]);
    socket.close(None).await?;
    listener.abort();
    let recovered = request(
        &dir.app()?,
        SESSION,
        &guest.authorization()?,
        &Value::Null,
        200,
    )
    .await?;
    let hero = &recovered.body["characters"][0];
    assert_eq!(hero["name"], "Mira");
    assert_eq!(hero["appearance_bytes"], json!(LOOK));
    assert_eq!(hero["equipment_bytes"], json!([1, 2, 2, 0]));
    assert_eq!(
        hero["equipment_items"],
        json!([
            "helm_thistledown",
            null,
            "weapon_reed_rod",
            "offhand_pier_board",
            null,
            null,
            null,
            null,
            null,
            null,
            null,
            null
        ])
    );
    assert_eq!(hero["stats"]["max_hp"], 170);
    assert_eq!(hero["inventory"], guest.body["characters"][0]["inventory"]);
    let (mut resumed, listener) = bound_socket(dir.app()?, &guest).await?;
    verify_saved_join(&mut resumed, "Mira", [1, 2, 2, 0]).await?;
    resumed.close(None).await?;
    listener.abort();
    Ok(())
}
