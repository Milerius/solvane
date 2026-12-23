//! Real H3 CONNECT, pinned TLS, fragmented control stream, motion and process drain.
#[cfg(feature = "plaza-load")]
#[path = "quic/egress.rs"]
mod egress;
#[cfg(feature = "plaza-load")]
#[path = "quic/impairment.rs"]
mod impairment;
#[path = "quic/resilience.rs"]
mod resilience;
use super::support::{Fixture, Result, Server, join};
use proto::{WorldClientEnvelope, WorldClientIntent as Intent, WorldServerEnvelope as Frame};
use serde_json::json;
use std::time::Duration;
use tokio::time::timeout;
use wtransport::{
    ClientConfig, Connection, Endpoint, RecvStream, SendStream,
    endpoint::{ConnectOptions, endpoint_side::Client},
    tls::Sha256Digest,
};

const DEADLINE: Duration = Duration::from_secs(5);

struct Browser {
    endpoint: Endpoint<Client>,
    url: String,
    origin: String,
}

impl Browser {
    async fn new(app: &Server) -> Result<Self> {
        let discovery = app.json("/api/transport", "", None).await?;
        assert_eq!(discovery["webtransport_enabled"], true);
        assert_eq!(discovery["ws_fallback"], "/ws/world");
        assert_eq!(discovery["protocol_version"], 16);
        assert_eq!(discovery["region"], "eu-west");
        let hash = discovery["cert_sha256_base64"].as_str().ok_or("no pin")?;
        assert_eq!(hash.len(), 44);
        assert!(
            hash.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"+/=".contains(&b))
        );
        let pin = hash
            .strip_suffix('=')
            .ok_or("missing Base64 padding")?
            .replace('+', "-")
            .replace('/', "_");
        let der_hash: [u8; 32] = auth::crypto::base64url_decode(&pin)
            .ok_or("invalid Base64")?
            .try_into()
            .map_err(|_| "invalid certificate hash")?;
        let url = discovery["wt_url"]
            .as_str()
            .ok_or("no endpoint")?
            .to_owned();
        assert!(url.starts_with("https://127.0.0.1:") && url.ends_with("/wt/world"));
        let config = ClientConfig::builder()
            .with_bind_default()
            .with_server_certificate_hashes([Sha256Digest::new(der_hash)])
            .build();
        Ok(Self {
            endpoint: Endpoint::client(config)?,
            url,
            origin: format!("http://{}", app.address),
        })
    }

    async fn connect(&self, url: &str, origin: &str) -> Result<Connection> {
        let options = ConnectOptions::builder(url)
            .add_header("origin", origin)
            .build();
        Ok(timeout(DEADLINE, self.endpoint.connect(options)).await??)
    }

    async fn open(&self, token: &str) -> Result<(Connection, SendStream, RecvStream)> {
        let c = self.connect(&self.url, &self.origin).await?;
        let (mut tx, rx) = c.open_bi().await?.await?;
        let mut auth = vec![0, 16, 0, 76, 4];
        auth.extend(token.as_bytes());
        let [lo, hi] = u16::try_from(auth.len())?.to_le_bytes();
        tx.write_all(&[lo]).await?;
        tx.write_all(&[hi]).await?;
        tx.write_all(&auth).await?;
        Ok((c, tx, rx))
    }
}

async fn read(rx: &mut RecvStream) -> Result<Vec<u8>> {
    timeout(DEADLINE, async {
        let mut header = [0; 2];
        rx.read_exact(&mut header).await?;
        let len = usize::from(u16::from_le_bytes(header));
        assert!((1..=4096).contains(&len));
        let mut body = vec![0; len];
        rx.read_exact(&mut body).await?;
        Ok(body)
    })
    .await?
}

fn message(seq: u64, intent: Intent) -> Result<Vec<u8>> {
    let payload = proto::encode_world_client(&WorldClientEnvelope {
        version: proto::WORLD_PROTOCOL_VERSION,
        seq,
        intent,
    })?;
    let mut frame = u16::try_from(payload.len() + 1)?.to_le_bytes().to_vec();
    frame.push(1);
    frame.extend(payload);
    Ok(frame)
}

fn word(bytes: &[u8], start: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(bytes[start..start + 4].try_into()?))
}

async fn play(browser: &Browser, token: &str) -> Result<(Connection, SendStream, RecvStream)> {
    let (conn, mut tx, mut rx) = browser.open(token).await?;
    assert_eq!(read(&mut rx).await?, [128, 16, 0]);
    let mut data = message(
        1,
        Intent::Join {
            name: "Mira".into(),
            class: kernel::ClassId::AEGISWARDEN,
            appearance: [0; 12],
            equipment: None,
            locale: i18n::Locale::En,
        },
    )?;
    data.extend(message(2, Intent::Ping { client_ms: 927 })?);
    tx.write_all(&data).await?;
    let mut joined = false;
    let mut pong = false;
    let mut base = None;
    while !joined || !pong || base.is_none() {
        let packet = read(&mut rx).await?;
        match packet[0] {
            129 => match proto::decode_world_server(&packet[1..])? {
                Frame::Welcome {
                    version: proto::WORLD_PROTOCOL_VERSION,
                    ..
                } => joined = true,
                Frame::Pong { client_ms: 927 } => pong = true,
                frame => return Err(format!("unexpected {frame:?}").into()),
            },
            0xb0 => base = Some((word(&packet, 4)?, word(&packet, 8)?)),
            0xb2 => {}
            _ => return Err("unknown response".into()),
        }
    }
    let (view, tick) = base.ok_or("no reliable baseline")?;
    let mut steer = vec![0xd3];
    for n in [view, tick, 42] {
        steer.extend(n.to_le_bytes());
    }
    steer.extend([1, 0]);
    conn.send_datagram(&steer)?;
    let pose = timeout(DEADLINE, async {
        loop {
            let frame = conn.receive_datagram().await?;
            assert_eq!(frame[0], 0xd1);
            if word(&frame, 16)? == 42 {
                return Ok::<_, Box<dyn std::error::Error>>(frame);
            }
        }
    })
    .await??;
    assert_eq!((word(&pose, 4)?, word(&pose, 12)?), (view, tick));
    assert!(pose.len() <= 740 && pose.len() >= 24);
    assert_eq!(pose[20], 0);
    assert_ne!(pose[21] & 1, 0);
    assert_ne!(i16::from_le_bytes([pose[22], pose[23]]), 0);
    let mut ack = vec![0xd2];
    ack.extend(view.to_le_bytes());
    ack.extend(word(&pose, 8)?.to_le_bytes());
    conn.send_datagram(&ack)?;
    Ok((conn, tx, rx))
}

#[cfg(unix)]
#[tokio::test]
async fn quic_loopback_handshake_movement_revocation_and_sigterm() -> Result {
    let fixture = Fixture::new()?;
    let mut app = fixture.start_with(false, &[("SOLVANE_WT_BIND", "127.0.0.1:0")])?;
    let browser = Browser::new(&app).await?;
    let token = app.guest().await?;
    let (conn, mut tx, mut rx) = timeout(DEADLINE, play(&browser, &token)).await??;
    let mut chat = vec![2];
    chat.extend(serde_json::to_vec(&json!({"text":"Welcome!"}))?);
    tx.write_all(&u16::try_from(chat.len())?.to_le_bytes())
        .await?;
    tx.write_all(&chat).await?;
    loop {
        let reply = read(&mut rx).await?;
        if reply[0] == 130 {
            assert_eq!(&reply[..5], &[130, 0, 1, 200, 0]);
            assert_eq!(
                serde_json::from_slice::<serde_json::Value>(&reply[5..])?["text"],
                "Welcome!"
            );
            break;
        }
    }
    app.json("/api/auth/logout", &token, Some(json!({})))
        .await?;
    timeout(DEADLINE, conn.closed()).await?;
    let (stale, _tx, mut rx) = browser.open(&token).await?;
    assert!(read(&mut rx).await.is_err());
    timeout(DEADLINE, stale.closed()).await?;
    let (live, _tx, _rx) = timeout(DEADLINE, play(&browser, &app.guest().await?)).await??;
    let mut ws = app.socket(&app.guest().await?).await?;
    join(&mut ws).await?;
    super::drain::signal(&mut app, &mut ws, "-TERM").await?;
    timeout(DEADLINE, live.closed()).await?;
    assert!(app.child.wait()?.success());
    println!(
        "QUIC authenticated handshake, world Pong, chat, applied steer 42, revocation, stale denial, simultaneous v15 WS and SIGTERM exit 0"
    );
    Ok(())
}

#[tokio::test]
async fn quic_enforces_origin_path_and_frame_bounds() -> Result {
    let fixture = Fixture::new()?;
    let app = fixture.start(false)?;
    let browser = Browser::new(&app).await?;
    assert!(
        browser
            .connect(&browser.url, "https://wrong.invalid")
            .await
            .is_err()
    );
    assert!(
        browser
            .connect(&format!("{}?bad", browser.url), &browser.origin)
            .await
            .is_err()
    );
    let token = app.guest().await?;
    for len in [0_u16, 4097] {
        let (conn, mut tx, mut rx) = browser.open(&token).await?;
        assert_eq!(read(&mut rx).await?, [128, 16, 0]);
        tx.write_all(&len.to_le_bytes()).await?;
        timeout(DEADLINE, conn.closed()).await?;
    }
    Ok(())
}

#[tokio::test]
async fn regional_discovery_legacy_ws_and_local_guest_placement() -> Result {
    for (region, realm) in [
        ("eu-west", "orelia"),
        ("us-east", "vespera"),
        ("ap-northeast", "kaelis"),
    ] {
        let fixture = Fixture::new()?;
        let app = fixture.start_with(true, &[("SOLVANE_REGION", region)])?;
        let health = app.json("/health", "", None).await?;
        assert_eq!(health["region"], region);
        assert_eq!(health["partition_status"], "active");
        assert_eq!(health["transport_endpoint"], "/ws/world");
        assert_eq!(
            app.json("/api/transport", "", None).await?,
            json!({
                "region":region,"webtransport_enabled":false,"ws_fallback":"/ws/world",
                "wt_url":null,"cert_sha256_base64":null,"protocol_version":16
            })
        );
        let token = app.guest().await?;
        let mut ws = app.socket(&token).await?;
        join(&mut ws).await?;
        let directory = app.json("/api/realms", &token, None).await?;
        assert_eq!(directory["selected_realm"], realm);
        for row in directory["realms"].as_array().ok_or("missing directory")? {
            assert!(row["region"].is_string());
            if row["id"] == realm {
                assert_eq!(row["region"], region);
                assert_eq!(row["partition_status"], "active");
                assert_eq!(row["online_count"], 1);
                assert_eq!(row["transport_endpoint"], "/ws/world");
            } else {
                assert_eq!(row["partition_status"], "remote");
                assert!(row["transport_endpoint"].is_null());
                assert_eq!(
                    app.http(
                        "/api/auth/realm",
                        &token,
                        Some(json!({"realm_id":row["id"]}))
                    )
                    .await?
                    .status(),
                    503
                );
            }
        }
    }
    Ok(())
}

#[test]
fn unknown_region_and_partial_production_tls_fail_closed() -> Result {
    for (k, v) in [
        ("SOLVANE_REGION", "invalid"),
        ("SOLVANE_WT_BIND", "127.0.0.1:0"),
        ("SOLVANE_WT_CERT", "missing.pem"),
        ("SOLVANE_WT_KEY", "missing.key"),
    ] {
        let fixture = Fixture::new()?;
        let result = fixture
            .command()
            .env("SOLVANE_ENV", "prod")
            .env(k, v)
            .env(
                "SOLVANE_ED25519_SEED",
                auth::crypto::base64url_encode(&auth::crypto::sha256(b"test-fixture")),
            )
            .output()?;
        assert!(!result.status.success());
        assert_eq!(result.stdout, Vec::<u8>::new());
    }
    Ok(())
}

#[tokio::test]
async fn production_loads_the_configured_chain_and_rpc_responses_remain_ordered() -> Result {
    let fixture = Fixture::new()?;
    let leaf = wtransport::Identity::self_signed(["127.0.0.1"])?;
    let cert = fixture.0.join("leaf.pem");
    let key = fixture.0.join("leaf.key");
    leaf.certificate_chain().store_pemfile(&cert).await?;
    leaf.private_key().store_secret_pemfile(&key).await?;
    let origin = "https://play.example";
    let app = fixture.start_with(
        true,
        &[
            ("SOLVANE_WT_CERT", "leaf.pem"),
            ("SOLVANE_WT_KEY", "leaf.key"),
            ("SOLVANE_WT_BIND", "127.0.0.1:0"),
            ("SOLVANE_WT_ORIGIN", origin),
        ],
    )?;
    let discovery = app.json("/api/transport", "", None).await?;
    assert_eq!(discovery["webtransport_enabled"], true);
    assert!(discovery["cert_sha256_base64"].is_null());
    // The test client trusts the fixture leaf out of band. The production
    // discovery endpoint must never offer the local pinning shortcut.
    let config = ClientConfig::builder()
        .with_bind_default()
        .with_server_certificate_hashes([leaf.certificate_chain().as_slice()[0].hash()])
        .build();
    let browser = Browser {
        endpoint: Endpoint::client(config)?,
        url: discovery["wt_url"].as_str().ok_or("no URL")?.to_owned(),
        origin: origin.to_owned(),
    };
    let token = app.guest().await?;
    let (_live, mut tx, mut rx) = play(&browser, &token).await?;
    let mut commands = vec![];
    for (tag, body) in [
        (3, r#"{"station_id":1}"#),
        (4, r#"{"char_id":1,"quest_id":"missing"}"#),
        (5, ""),
    ] {
        commands.extend(u16::try_from(body.len() + 1)?.to_le_bytes());
        commands.push(tag);
        commands.extend(body.as_bytes());
    }
    tx.write_all(&commands).await?;
    for (tag, code, body) in [
        (131, 400, "invalid_craft_request"),
        (132, 404, "unknown_quest"),
        (133, 200, "[]"),
    ] {
        loop {
            let reply = read(&mut rx).await?;
            if !matches!(reply[0], 131..=133) {
                continue;
            }
            assert_eq!(reply[0], tag);
            assert_eq!(u16::from_le_bytes([reply[3], reply[4]]), code);
            assert_eq!(&reply[5..], body.as_bytes());
            break;
        }
    }
    Ok(())
}

#[tokio::test]
async fn automatic_luau_reload_installs_the_new_hook_then_a_broken_edit_keeps_that_actual_cue()
-> Result {
    let fixture = super::luau::scripted()?;
    let app = fixture.start(false)?;
    let browser = Browser::new(&app).await?;
    let path = fixture.0.join("data/scripts").join(super::luau::AMBIENT);
    let health = app.json("/health", "", None).await?;
    assert_eq!(health["luau_enabled"], true);
    let first = health["content_version"].clone();
    std::fs::write(
        &path,
        "--!strict\nreturn function(ctx) return { bark = 2 } end\n",
    )?;
    let mut timer = tokio::time::interval(Duration::from_millis(100));
    timeout(DEADLINE, async {
        while app.json("/health", "", None).await?["content_version"] == first {
            timer.tick().await;
        }
        Ok::<_, Box<dyn std::error::Error>>(())
    })
    .await??;
    std::fs::write(
        &path,
        "--!strict\nreturn function(ctx) return io.open('file') end",
    )?;
    assert_eq!(
        app.http("/api/dev/reload-content", "", Some(json!({})))
            .await?
            .status(),
        422
    );
    let (conn, mut tx, mut rx) = browser.open(&app.guest().await?).await?;
    assert_eq!(read(&mut rx).await?, [128, 16, 0]);
    tx.write_all(&message(
        1,
        Intent::Join {
            name: "Mira".into(),
            class: kernel::ClassId::AEGISWARDEN,
            appearance: [0; 12],
            equipment: None,
            locale: i18n::Locale::En,
        },
    )?)
    .await?;
    timeout(DEADLINE, async {
        loop {
            let data = read(&mut rx).await?;
            match data[0] {
                0xb0 | 0xb1 => {
                    let mut ack = vec![0xd2];
                    ack.extend(&data[4..12]);
                    conn.send_datagram(&ack)?;
                }
                0xb3 => {
                    assert_eq!(data, [0xb3, 0, 2]);
                    return Ok::<_, Box<dyn std::error::Error>>(());
                }
                _ => {}
            }
        }
    })
    .await??;
    Ok(())
}
