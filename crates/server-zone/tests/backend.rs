//! TCP and SQLite integration tests use a fresh server process on port zero.
#[path = "backend/content.rs"]
mod content;
#[cfg(unix)]
#[path = "backend/drain.rs"]
mod drain;
#[path = "backend/environment.rs"]
mod environment;
#[path = "backend/limits.rs"]
mod limits;
#[path = "backend/luau.rs"]
mod luau;
#[path = "backend/mounts.rs"]
mod mounts;
#[path = "backend/privy.rs"]
mod privy;
#[path = "backend/quic.rs"]
mod quic;
#[path = "backend/shards.rs"]
mod shards;
mod support;
use futures_util::StreamExt;
use proto::{WorldClientIntent as Intent, WorldServerEnvelope as Frame};
use serde_json::json;
use std::time::Duration;
use support::{Fixture, Result, closed, join, send};

#[test]
fn malformed_pinned_keyset_fails_before_migrating_the_default_database() -> Result {
    let fixture = Fixture::new()?;
    let output = fixture
        .command()
        .env_remove("DB_PATH")
        .env("SOLVANE_PRIVY_APP_ID", "test-app")
        .env("SOLVANE_PRIVY_JWKS_JSON", r#"{"keys":[]}"#)
        .env_remove("BIND_ADDR")
        // Even a regression in key validation must stop before binding.
        .env("SOLVANE_CONTENT_DIR", fixture.0.join("absent-content"))
        .env("SOLVANE_ENV", "prod")
        .env(
            "SOLVANE_ED25519_SEED",
            auth::crypto::base64url_encode(&auth::crypto::sha256(b"test-fixture")),
        )
        .output()?;
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("JWKS configuration"));
    assert!(!fixture.0.join("data/solvane.db").exists());
    Ok(())
}

#[tokio::test]
async fn production_terrain_bytes_remain_compatible_with_the_compiled_maps() -> Result {
    let fixture = Fixture::new()?;
    let server = fixture.start(true)?;
    for map in ["continent", "shrine", "dawnbreak"] {
        let route = format!("/api/zone-terrain/{map}");
        let response = server.http(&route, "", None).await?;
        assert_eq!(response.status(), 200);
        let expected = sim_core::zone_registry::terrain_stream(map).map(|(_, bytes)| bytes);
        assert_eq!(Some(response.bytes().await?.as_ref()), expected);
    }
    Ok(())
}

#[test]
fn production_without_a_strong_key_fails_before_creating_a_database_or_binding() -> Result {
    let fixture = Fixture::new()?;
    for secret in [None, Some("short"), Some("gaming-local-dev-only")] {
        let mut cmd = fixture.command();
        cmd.env("SOLVANE_ENV", "prod")
            .env("BIND_ADDR", "not-a-listener");
        if let Some(key) = secret {
            cmd.env("SESSION_SECRET", key);
        }
        let output = cmd.output()?;
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr).contains("SESSION_SECRET"));
        assert!(!fixture.0.join("test.db").exists());
    }
    Ok(())
}

#[cfg(unix)]
#[test]
fn malformed_secret_or_incomplete_key_rotation_fails_before_database_initialization() -> Result {
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
    let fixture = Fixture::new()?;
    for (name, value) in [
        ("SOLVANE_ED25519_PREVIOUS_PUBLIC_KEY", OsStr::new("invalid")),
        ("SESSION_SECRET", OsStr::from_bytes(&[0xff, 0x80])),
        ("BIND_ADDR", OsStr::from_bytes(&[0xff, 0x80])),
    ] {
        let result = fixture
            .command()
            .env("SOLVANE_ENV", "prod")
            .env(
                "SOLVANE_ED25519_SEED",
                auth::crypto::base64url_encode(&auth::crypto::sha256(b"test-fixture")),
            )
            .env("BIND_ADDR", "not-a-listener")
            .env(name, value)
            .output()?;
        assert!(!result.status.success());
        assert!(!fixture.0.join("test.db").exists());
    }
    Ok(())
}

#[test]
fn default_development_key_cannot_be_exposed_on_a_public_bind() -> Result {
    let fixture = Fixture::new()?;
    for key in [None, Some("gaming-local-dev-only")] {
        let mut cmd = fixture.command();
        if let Some(value) = key {
            cmd.env("SESSION_SECRET", value);
        }
        let result = cmd
            .env("BIND_ADDR", "0.0.0.0:0")
            .env("SOLVANE_CONTENT_DIR", "absent")
            .output()?;
        assert!(!result.status.success());
        assert!(String::from_utf8_lossy(&result.stderr).contains("loopback"));
        assert!(!fixture.0.join("test.db").exists());
    }
    Ok(())
}

#[cfg(unix)]
#[tokio::test]
async fn pinned_public_key_overlap_survives_restart_and_can_be_removed_immediately() -> Result {
    use auth::crypto::{base64url_encode, sha256};
    use std::time::{SystemTime, UNIX_EPOCH};
    let fixture = Fixture::new()?;
    let seed = sha256(b"first fixture");
    let key = auth::ProductionSigner::from_seed(&seed).map_err(|_| "bad key")?;
    let mut first =
        fixture.start_with(true, &[("SOLVANE_ED25519_SEED", &base64url_encode(&seed))])?;
    let token = first.guest().await?;
    let mut socket = first.socket(&token).await?;
    join(&mut socket).await?;
    drain::signal(&mut first, &mut socket, "-TERM").await?;
    let cutover = SystemTime::now()
        .duration_since(UNIX_EPOCH)?
        .as_secs()
        .to_string();
    let mut overlap = fixture.start_with(
        true,
        &[
            (
                "SOLVANE_ED25519_PREVIOUS_PUBLIC_KEY",
                &base64url_encode(&key.public_key()),
            ),
            ("SOLVANE_ED25519_ROTATED_AT", &cutover),
        ],
    )?;
    let session = "/api/auth/session";
    assert_eq!(overlap.http(session, &token, None).await?.status(), 200);
    let new_token = overlap.guest().await?;
    let mut socket = overlap.socket(&token).await?;
    join(&mut socket).await?;
    drain::signal(&mut overlap, &mut socket, "-TERM").await?;
    let active = fixture.start(true)?;
    assert_eq!(active.http(session, &token, None).await?.status(), 401);
    assert_eq!(active.http(session, &new_token, None).await?.status(), 200);
    assert!(active.socket(&token).await.is_err());
    Ok(())
}

#[tokio::test]
async fn production_handshake_requires_a_credential_and_the_exact_secure_origin() -> Result {
    use tokio_tungstenite::{
        client_async,
        tungstenite::{Error, client::IntoClientRequest},
    };
    let fixture = Fixture::new()?;
    let app = fixture.start(true)?;
    let token = app.guest().await?;
    let legacy = format!("ws://{}/ws", app.address).into_client_request()?;
    let stream = tokio::net::TcpStream::connect(&app.address).await?;
    assert!(
        matches!(client_async(legacy,stream).await, Err(Error::Http(reply)) if reply.status()==403)
    );
    let same = format!("https://{}", app.address);
    for (origin, credentials, status) in [
        (None, true, 403),
        (Some("https://foreign.example"), true, 403),
        (Some(same.as_str()), false, 401),
    ] {
        let mut req = format!("ws://{}/ws/world", app.address).into_client_request()?;
        if let Some(value) = origin {
            req.headers_mut().insert("origin", value.parse()?);
        }
        if credentials {
            req.headers_mut()
                .insert("authorization", format!("Bearer {token}").parse()?);
        }
        let stream = tokio::net::TcpStream::connect(&app.address).await?;
        assert!(
            matches!(client_async(req, stream).await, Err(Error::Http(reply)) if reply.status() == status)
        );
    }
    Ok(())
}

#[tokio::test]
async fn production_logout_closes_joined_and_prejoin_sockets_and_fences_http() -> Result {
    let fixture = Fixture::new()?;
    let app = fixture.start(true)?;
    let token = app.guest().await?;
    assert_eq!(
        app.http("/api/bots", &token, Some(json!({"count":60})))
            .await?
            .status(),
        403
    );
    assert_eq!(app.http("/api/bots", "", None).await?.status(), 403);
    let mut live = app.socket(&token).await?;
    let mut pending = app.socket(&token).await?;
    join(&mut live).await?;
    send(&mut pending, 1, Intent::Ping { client_ms: 4 }).await?;
    assert!(pending.next().await.ok_or("no pong")??.is_binary());
    let other = app.guest().await?;
    let mut healthy = app.socket(&other).await?;
    join(&mut healthy).await?;
    let reply = app
        .json("/api/auth/logout", &token, Some(json!({})))
        .await?;
    assert_eq!(reply["logged_out"], true);
    tokio::try_join!(closed(&mut live), closed(&mut pending))?;
    for path in [
        "/health",
        "/",
        "/api/auth/session",
        "/api/auth/providers",
        "/api/spells",
        "/api/encyclopedia",
        "/api/chat",
    ] {
        assert_eq!(app.http(path, &token, None).await?.status(), 401, "{path}");
    }
    for path in [
        "/api/auth/guest",
        "/api/auth/logout",
        "/api/chat",
        "/api/craft",
    ] {
        assert_eq!(
            app.http(path, &token, Some(json!({}))).await?.status(),
            401,
            "{path}"
        );
    }
    assert_eq!(app.http("/api/spells", "", None).await?.status(), 200);
    assert!(app.socket(&token).await.is_err());
    let next = tokio::time::timeout(Duration::from_secs(1), healthy.next())
        .await?
        .ok_or("peer kicked")??;
    assert!(next.is_binary());
    Ok(())
}

#[tokio::test]
async fn upgrade_and_password_change_revoke_live_sessions_without_losing_the_character() -> Result {
    let fixture = Fixture::new()?;
    let app = fixture.start(false)?;
    let original = app.guest().await?;
    let mut guest = app.socket(&original).await?;
    join(&mut guest).await?;
    let account = app
        .json(
            "/api/auth/register",
            &original,
            Some(json!({"username":"Mira","password":"old-password"})),
        )
        .await?;
    closed(&mut guest).await?;
    let token = account["session_token"]
        .as_str()
        .ok_or("missing upgrade session")?;
    let mut player = app.socket(token).await?;
    join(&mut player).await?;
    let change = |old: &str| Some(json!({"current_password":old,"new_password":"new-password"}));
    assert_eq!(
        app.http("/api/auth/reset-password", token, change("wrong-password"))
            .await?
            .status(),
        401
    );
    let fresh = app
        .json("/api/auth/reset-password", token, change("old-password"))
        .await?;
    closed(&mut player).await?;
    assert_eq!(fresh["characters"], account["characters"]);
    assert_eq!(
        app.http("/api/auth/session", token, None).await?.status(),
        401
    );
    let credentials = |password: &str| Some(json!({"identifier":"Mira","password":password}));
    assert_eq!(
        app.http("/api/auth/login", "", credentials("old-password"))
            .await?
            .status(),
        401
    );
    assert_eq!(
        app.json("/api/auth/login", "", credentials("new-password"))
            .await?["account_id"],
        account["account_id"]
    );
    Ok(())
}

#[tokio::test]
async fn malformed_frames_never_take_a_sequence_and_three_close_just_the_offender() -> Result {
    use futures_util::SinkExt;
    use tokio_tungstenite::tungstenite::Message;
    let fixture = Fixture::new()?;
    let app = fixture.start(true)?;
    let token = app.guest().await?;
    let mut socket = app.socket(&token).await?;
    let mut other = app.socket(&token).await?;
    socket.send(Message::Pong(vec![3].into())).await?;
    socket.send(Message::Ping(vec![7].into())).await?;
    let pong = tokio::time::timeout(Duration::from_secs(2), socket.next())
        .await?
        .ok_or("EOF")??;
    assert_eq!(pong, Message::Pong(vec![7].into()));
    for frame in [
        Message::Text("bad".into()),
        Message::Binary(vec![0xff].into()),
    ] {
        socket.send(frame).await?;
        let msg = tokio::time::timeout(Duration::from_secs(2), socket.next())
            .await?
            .ok_or("EOF")??;
        assert!(matches!(proto::decode_world_server(&msg.into_data())?,
            Frame::Rejected { seq: 0, reason } if reason == "bad_frame"));
    }
    join(&mut socket).await?;
    socket.send(Message::Binary(vec![0xff].into())).await?;
    closed(&mut socket).await?;
    send(&mut other, 1, Intent::Ping { client_ms: 88 }).await?;
    let reply = tokio::time::timeout(Duration::from_secs(2), other.next())
        .await?
        .ok_or("EOF")??;
    assert!(matches!(
        proto::decode_world_server(&reply.into_data())?,
        Frame::Pong { client_ms: 88 }
    ));
    Ok(())
}

#[tokio::test]
async fn websocket_movement_flood_is_rejected_by_sequence_before_the_room() -> Result {
    let fixture = Fixture::new()?;
    let app = fixture.start(false)?;
    let mut socket = app.socket(&app.guest().await?).await?;
    join(&mut socket).await?;
    for seq in 2..=125 {
        send(&mut socket, seq, Intent::Steer { dir_x: 1, dir_z: 0 }).await?;
    }
    tokio::time::timeout(Duration::from_secs(2), async {
        while let Some(message) = socket.next().await {
            if let Frame::Rejected { seq, reason } =
                proto::decode_world_server(&message?.into_data())?
            {
                assert!(seq > 60 && seq <= 125);
                assert_eq!(reason, "rate_limited");
                return Ok::<_, Box<dyn std::error::Error>>(());
            }
        }
        Err("no rate limit".into())
    })
    .await??;
    let health = app.json("/health", "", None).await?;
    assert!(health["rate_limited_total"].as_u64().unwrap_or_default() > 0);
    Ok(())
}

#[tokio::test]
async fn chat_echo_is_private_and_rate_limit_has_retry_after() -> Result {
    let fixture = Fixture::new()?;
    let app = fixture.start(false)?;
    let sender = app.guest().await?;
    let peer = app.guest().await?;
    let say = |text: &str| Some(json!({"text":text}));
    for text in [
        "Visit the inn",
        "visit   the inn",
        "VISIT THE INN",
        "private echo",
    ] {
        let reply = app.json("/api/chat", &sender, say(text)).await?;
        assert_eq!(reply["text"], text);
        assert!(reply.get("muted").is_none());
    }
    let public = app.json("/api/chat", &peer, None).await?;
    assert_eq!(public.as_array().ok_or("chat history")?.len(), 2);
    let echo = app.json("/api/chat", &sender, None).await?;
    assert_eq!(echo[3]["text"], "private echo");
    let from_peer = app.json("/api/chat", &peer, say("Hello")).await?;
    assert_eq!(from_peer["id"], 3);
    assert_eq!(app.json("/api/chat", &sender, None).await?[4]["id"], 5);
    for _ in 0..20 {
        let response = app.http("/api/chat", &sender, say("repeat")).await?;
        if response.status() == 429 {
            assert_eq!(response.headers()["retry-after"], "1");
            assert_eq!(response.text().await?, "rate_limited");
            let health = app.json("/health", "", None).await?;
            assert_eq!(health["shadow_muted_total"], 1);
            assert_eq!(health["rate_limited_total"], 1);
            return Ok(());
        }
    }
    Err("chat burst escaped the account bucket".into())
}

#[tokio::test]
async fn impossible_moves_raise_health_telemetry_and_never_kick() -> Result {
    let fixture = Fixture::new()?;
    let app = fixture.start(false)?;
    let sender = app.guest().await?;
    let mut socket = app.socket(&sender).await?;
    join(&mut socket).await?;
    for seq in 2..=40 {
        send(
            &mut socket,
            seq,
            Intent::MoveTo {
                x_mm: i32::MAX,
                z_mm: 42,
            },
        )
        .await?;
    }
    send(&mut socket, 41, Intent::Ping { client_ms: 4 }).await?;
    tokio::time::timeout(Duration::from_secs(2), async {
        while let Some(message) = socket.next().await {
            if let Frame::Pong { client_ms: 4 } = proto::decode_world_server(&message?.into_data())?
            {
                return Ok::<_, Box<dyn std::error::Error>>(());
            }
        }
        Err("kicked".into())
    })
    .await??;
    let health = app.json("/health", "", None).await?;
    assert_eq!(health["antibot_audited"], 1);
    assert_eq!(health["antibot_throttled"], 1);
    let peer = app.guest().await?;
    let line = app
        .json(
            "/api/chat",
            &sender,
            Some(json!({"text":"Private message"})),
        )
        .await?;
    assert_eq!(line["text"], "Private message");
    assert!(line.get("muted").is_none());
    assert_eq!(app.json("/api/chat", &peer, None).await?, json!([]));
    assert_eq!(app.json("/api/chat", &sender, None).await?[0], line);
    assert!(health["bot_score"].as_u64().unwrap_or_default() >= 70);
    Ok(())
}
