use super::support::{Fixture, Result, Socket, join, send};
use futures_util::{SinkExt, StreamExt};
use proto::{WorldClientIntent as Intent, WorldServerEnvelope as Frame};
use serde_json::json;
use std::time::Duration;
use tokio_tungstenite::tungstenite::Message;

#[tokio::test]
async fn unauthenticated_login_burst_is_throttled_per_peer_before_password_work() -> Result {
    let fixture = Fixture::new()?;
    let app = fixture.start(false)?;
    for _ in 0..40 {
        let response = app.http("/api/auth/login", "", Some(json!({}))).await?;
        if response.status() == 429 {
            assert_eq!(response.headers()["retry-after"], "1");
            assert_eq!(response.text().await?, "rate_limited");
            assert_eq!(
                app.json("/health", "", None).await?["rate_limited_total"],
                1
            );
            return Ok(());
        }
        assert_eq!(response.status(), 400);
    }
    Err("missing IP limit".into())
}

#[tokio::test]
async fn equip_and_craft_share_an_account_budget_without_throttling_a_peer_or_logout() -> Result {
    let fixture = Fixture::new()?;
    let app = fixture.start(true)?;
    let owner = app.guest().await?;
    let peer = app.guest().await?;
    let paths = ["/api/character/equip", "/api/character/craft"];
    for n in 0..80 {
        let path = paths[n % 2];
        let attempt = app.http(path, &owner, Some(json!({}))).await?;
        if attempt.status() == 429 {
            assert!(n >= 48);
            assert_eq!(attempt.headers()["retry-after"], "1");
            assert_ne!(app.http(path, &peer, Some(json!({}))).await?.status(), 429);
            assert_eq!(
                app.http("/api/auth/logout", &owner, Some(json!({})))
                    .await?
                    .status(),
                200
            );
            return Ok(());
        }
        assert!(attempt.status().is_client_error());
    }
    Err("mutation burst escaped the owner limit".into())
}

async fn bubble(socket: &mut Socket, speaker: kernel::CharId, after: u64) -> Result<(u64, bool)> {
    tokio::time::timeout(Duration::from_secs(3), async {
        while let Some(message) = socket.next().await {
            if let Frame::Snapshot { tick, emotes, .. } =
                proto::decode_world_server(&message?.into_data())?
                && tick > after
            {
                return Ok::<_, Box<dyn std::error::Error>>((
                    tick,
                    emotes.iter().any(|e| e.char_id == speaker),
                ));
            }
        }
        Err("lost socket".into())
    })
    .await?
}

#[tokio::test]
async fn two_realms_share_a_listener_but_never_exchange_heroes_or_emotes() -> Result {
    let fixture = Fixture::new()?;
    let app = fixture.start(true)?;
    let first = app.guest().await?;
    let second = app.guest().await?;
    let response = app
        .json(
            "/api/auth/realm",
            &second,
            Some(json!({"realm_id":"vespera"})),
        )
        .await?;
    assert_eq!(response["preferred_realm"], "vespera");
    let mut speaker = app.socket(&first).await?;
    let Frame::Welcome { char_id: host, .. } = join(&mut speaker).await? else {
        return Err("first welcome".into());
    };
    let mut visitor = app.socket(&second).await?;
    let Frame::Welcome {
        char_id: visitor_id,
        players,
        ..
    } = join(&mut visitor).await?
    else {
        return Err("second welcome".into());
    };
    assert_eq!(players.len(), 1);
    assert_eq!(players[0].char_id, visitor_id);
    let mut neighbor = app.socket(&app.guest().await?).await?;
    let Frame::Welcome { players, .. } = join(&mut neighbor).await? else {
        return Err("third welcome".into());
    };
    assert!(players.iter().any(|p| p.char_id == host));
    assert!(players.iter().all(|p| p.char_id != visitor_id));
    send(
        &mut speaker,
        2,
        Intent::TriggerEmote(sim_core::EmoteKind::Wave),
    )
    .await?;
    let mut at = 0;
    for _ in 0..15 {
        let (tick, visible) = bubble(&mut neighbor, host, at).await?;
        if visible {
            assert!(!bubble(&mut visitor, host, tick).await?.1);
            return Ok(());
        }
        at = tick;
    }
    Err("same-realm neighbor did not see wave".into())
}

#[tokio::test]
async fn production_posting_checks_the_live_realm_and_exact_certificate_while_reading_stays_open()
-> Result {
    let fixture = Fixture::new()?;
    let app = fixture.start(true)?;
    let token = app.guest().await?;
    let mut socket = app.socket(&token).await?;
    let Frame::Welcome { char_id: id, .. } = join(&mut socket).await? else {
        return Err("join".into());
    };
    let post = || {
        app.http(
            "/api/chat",
            &token,
            Some(json!({
                "text":"Hello", "level":100, "certified":true, "char_id":id
            })),
        )
    };
    assert_eq!(post().await?.status(), 403);
    assert_eq!(app.json("/api/chat", &token, None).await?, json!([]));
    let db = server_db::DbReactor::open(fixture.0.join("test.db"), None)?;
    for (flag, status) in [(2, 403), (1, 200)] {
        db.story_action(kernel::AccountId(1), id, move |hero| {
            hero.level = 4;
            hero.milestones.insert("quest_done:Q0.5".into(), flag);
            Ok(())
        })
        .await?;
        assert_eq!(post().await?.status(), status);
    }
    db.close().await?;
    let visible = app.json("/api/chat", &token, None).await?;
    assert_eq!(visible[0]["text"], "Hello");
    app.json(
        "/api/auth/realm",
        &token,
        Some(json!({"realm_id":"vespera"})),
    )
    .await?;
    assert_eq!(post().await?.status(), 403);
    assert_eq!(app.json("/api/chat", &token, None).await?, json!([]));
    Ok(())
}

#[tokio::test]
async fn muted_http_sender_sees_own_world_emote_but_nearby_peer_never_receives_it() -> Result {
    let fixture = Fixture::new()?;
    let app = fixture.start(true)?;
    let token = app.guest().await?;
    let conn = rusqlite::Connection::open(fixture.0.join("test.db"))?;
    assert_eq!(
        conn.execute("UPDATE characters SET level=5 WHERE char_id=1", [])?,
        1
    );
    let offline = app
        .http("/api/chat", &token, Some(json!({"text":"offline"})))
        .await?;
    assert_eq!(offline.status(), 403);
    let mut sender = app.socket(&token).await?;
    let mut peer = app.socket(&app.guest().await?).await?;
    let Frame::Welcome { char_id, .. } = join(&mut sender).await? else {
        return Err("join".into());
    };
    let Frame::Welcome { players, .. } = join(&mut peer).await? else {
        return Err("peer".into());
    };
    assert!(players.iter().any(|p| p.char_id == char_id));
    for _ in 0..3 {
        assert_eq!(
            app.json("/api/chat", &token, Some(json!({"text":"duplicate"})))
                .await?["text"],
            "duplicate"
        );
    }
    send(
        &mut sender,
        2,
        Intent::TriggerEmote(sim_core::EmoteKind::Wave),
    )
    .await?;
    let mut last = 0;
    for _ in 0..10 {
        let (tick, visible) = bubble(&mut sender, char_id, last).await?;
        last = tick;
        if visible {
            assert!(!bubble(&mut peer, char_id, tick).await?.1);
            // Only the sender's own echo changed. The public status must not
            // confirm the mute to an author who polls it between messages.
            let health = app.json("/health", "", None).await?;
            for field in [
                "shadow_muted_total",
                "bot_score",
                "antibot_audited",
                "antibot_throttled",
            ] {
                assert_eq!(health[field], 0, "{field}");
            }
            return Ok(());
        }
    }
    Err("missing sender echo".into())
}

#[tokio::test]
async fn a_frame_rate_no_display_can_reach_loses_the_socket_but_not_the_account() -> Result {
    let fixture = Fixture::new()?;
    let app = fixture.start(false)?;
    let token = app.guest().await?;
    let mut socket = app.socket(&token).await?;
    join(&mut socket).await?;
    // Control frames carry no intent, so only the transport ceiling sees them.
    let refused = async {
        for _ in 0..20_000 {
            socket.feed(Message::Pong(vec![0].into())).await?;
        }
        socket.flush().await?;
        super::support::closed(&mut socket).await
    };
    match tokio::time::timeout(Duration::from_secs(5), refused).await? {
        Ok(()) => {}
        // A server that stops reading may reset the pipe before its close frame.
        Err(error) => println!("flooding socket ended: {error}"),
    }
    assert!(app.json("/health", "", None).await?["rate_limited_total"] != 0);
    let mut again = app.socket(&token).await?;
    join(&mut again).await?;
    Ok(())
}
