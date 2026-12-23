use super::*;

#[tokio::test]
async fn pipelined_game_and_social_receipts_cannot_overtake_each_other() -> Result {
    let fixture = Fixture::new()?;
    let app = fixture.start(false)?;
    let client = Browser::new(&app).await?;
    let (_conn, mut tx, mut rx) = play(&client, &app.guest().await?).await?;
    let mut commands = Vec::new();
    for seq in 3..=10 {
        commands.extend(message(seq, Intent::Ping { client_ms: seq })?);
        commands.extend([1, 0, 5]);
    }
    tx.write_all(&commands).await?;
    for seq in 3..=10 {
        for tag in [129, 133] {
            loop {
                let frame = read(&mut rx).await?;
                if matches!(frame[0], 0xb0..=0xb3) {
                    continue;
                }
                assert_eq!(frame[0], tag);
                if tag == 129 {
                    assert!(matches!(proto::decode_world_server(&frame[1..])?,
                        Frame::Pong { client_ms } if client_ms == seq));
                } else {
                    assert_eq!(&frame[1..], &[0, 1, 200, 0, b'[', b']']);
                }
                break;
            }
        }
    }
    Ok(())
}

#[tokio::test]
async fn rotating_the_dev_leaf_requires_rediscovery_and_never_weakens_ws_authentication() -> Result
{
    let fixture = Fixture::new()?;
    let app = fixture.start(false)?;
    let previous = Browser::new(&app).await?;
    let token = app.guest().await?;
    drop(app);
    let restarted = fixture.start(false)?;
    let fresh = Browser::new(&restarted).await?;
    // Force a new TLS handshake against the current authority with the old pin.
    assert!(previous.connect(&fresh.url, &fresh.origin).await.is_err());
    let mut ws = restarted.socket(&token).await?;
    let Frame::Welcome {
        char_id,
        version: proto::WORLD_PROTOCOL_VERSION,
        ..
    } = join(&mut ws).await?
    else {
        return Err("WebSocket fallback failed".into());
    };
    assert_eq!(char_id, kernel::CharId(1));
    let live = timeout(DEADLINE, play(&fresh, &token)).await??;
    super::super::support::closed(&mut ws).await?;
    assert_eq!(
        restarted.json("/api/realms", "", None).await?["realms"]
            .as_array()
            .ok_or("directory")?
            .iter()
            .filter_map(|r| r["online_count"].as_u64())
            .sum::<u64>(),
        1
    );
    drop(live);
    Ok(())
}

#[tokio::test]
async fn an_unreachable_udp_port_can_fall_back_to_the_advertised_world_v8_socket() -> Result {
    let fixture = Fixture::new()?;
    let blackhole = std::net::UdpSocket::bind("127.0.0.1:0")?;
    let address = blackhole.local_addr()?.to_string();
    let app = fixture.start_with(false, &[("SOLVANE_WT_AUTHORITY", &address)])?;
    let client = Browser::new(&app).await?;
    let token = app.guest().await?;
    let start = tokio::time::Instant::now();
    assert!(
        timeout(Duration::from_millis(1500), client.open(&token))
            .await
            .is_err()
    );
    let mut ws = app.socket(&token).await?;
    assert!(matches!(
        join(&mut ws).await?,
        Frame::Welcome {
            version: proto::WORLD_PROTOCOL_VERSION,
            ..
        }
    ));
    let elapsed = start.elapsed().as_millis();
    println!("Blocked UDP to world.v8 Welcome in {elapsed} ms including 1500 ms attempt");
    assert!(elapsed < 3000);
    Ok(())
}

#[tokio::test]
async fn regional_tokens_cannot_alias_an_equal_account_and_epoch_under_reused_master_keys() -> Result
{
    let mut ledgers = Vec::new();
    for region in ["eu-west", "us-east", "ap-northeast"] {
        let fixture = Fixture::new()?;
        let app = fixture.start_with(true, &[("SOLVANE_REGION", region)])?;
        let token = app.guest().await?;
        ledgers.push((fixture, app, token));
    }
    for (i, (_, server, _)) in ledgers.iter().enumerate() {
        for (j, (_, _, token)) in ledgers.iter().enumerate() {
            let code = server
                .http("/api/auth/session", token, None)
                .await?
                .status();
            assert_eq!(code, if i == j { 200 } else { 401 });
            if i != j {
                assert!(server.socket(token).await.is_err());
            }
        }
        let mut ws = server.socket(&ledgers[i].2).await?;
        assert!(matches!(
            join(&mut ws).await?,
            Frame::Welcome {
                char_id: kernel::CharId(1),
                ..
            }
        ));
    }
    while let Some((fixture, app, _)) = ledgers.pop() {
        drop(app);
        drop(fixture);
    }
    Ok(())
}

#[tokio::test]
async fn remote_endpoint_hints_are_validated_without_enabling_local_writes() -> Result {
    let fixture = Fixture::new()?;
    let app = fixture.start_with(
        true,
        &[
            ("SOLVANE_REGION", "eu-west"),
            ("SOLVANE_US_EAST_ENDPOINT", "https://east.example/wt/world"),
            ("SOLVANE_AP_NORTHEAST_ENDPOINT", "wss://ap.example/ws/world"),
        ],
    )?;
    let rows = app.json("/api/realms", "", None).await?;
    for row in rows["realms"].as_array().ok_or("no realms")? {
        let expected = match row["id"].as_str() {
            Some("orelia") => "/ws/world",
            Some("vespera") => "https://east.example/wt/world",
            Some("kaelis") => "wss://ap.example/ws/world",
            _ => return Err("unmapped realm".into()),
        };
        assert_eq!(row["transport_endpoint"], expected);
        if expected != "/ws/world" {
            assert_eq!(row["partition_status"], "remote");
            assert_eq!(row["status"], "unavailable");
        }
    }
    Ok(())
}

#[tokio::test]
async fn a_datagram_stall_is_forgiven_but_a_flood_ends_the_session_before_any_watchdog() -> Result {
    let fixture = Fixture::new()?;
    let app = fixture.start(false)?;
    let client = Browser::new(&app).await?;
    let (conn, _tx, mut rx) = client.open(&app.guest().await?).await?;
    assert_eq!(read(&mut rx).await?, [128, 16, 0]);
    // Nothing else can close this socket yet. Without a Join there is no view
    // to acknowledge, and the join watchdog first looks after five seconds.
    let start = tokio::time::Instant::now();
    for _ in 0..400 {
        conn.send_datagram([0xd2; 9])?;
    }
    let quiet = timeout(Duration::from_millis(300), conn.closed()).await;
    assert!(quiet.is_err(), "a 400 frame stall is not an attack");
    let flood = async {
        let mut pace = tokio::time::interval(Duration::from_millis(1));
        loop {
            pace.tick().await;
            for _ in 0..64 {
                let _ = conn.send_datagram([0xd2; 9]);
            }
        }
    };
    tokio::select! {
        () = flood => {}
        _ = conn.closed() => {}
        () = tokio::time::sleep_until(start + Duration::from_secs(4)) => {
            return Err("only the watchdog would have stopped this flood".into());
        }
    }
    Ok(())
}

#[tokio::test]
async fn both_transports_spend_one_session_budget_per_account() -> Result {
    let fixture = Fixture::new()?;
    let app = fixture.start(false)?;
    let client = Browser::new(&app).await?;
    let token = app.guest().await?;
    let peer = app.guest().await?;
    let mut sockets = Vec::new();
    while let Ok(socket) = app.socket(&token).await {
        sockets.push(socket);
        assert!(sockets.len() < 40, "session churn is unbounded");
    }
    assert!(sockets.len() >= 16);
    let (_conn, _tx, mut rx) = client.open(&token).await?;
    assert!(read(&mut rx).await.is_err());
    let (_conn, _tx, mut rx) = client.open(&peer).await?;
    assert_eq!(read(&mut rx).await?, [128, 16, 0]);
    Ok(())
}
