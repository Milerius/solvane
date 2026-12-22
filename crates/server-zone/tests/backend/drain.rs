use super::support::{Fixture, Result, Server, Socket, closed, join, send};
use futures_util::StreamExt;
use kernel::{AccountId, CharId, SpaceId};
use proto::{BattleSnapshot, WorldClientIntent as Intent, WorldServerEnvelope as Frame};
use server_db::{DbReactor, SavedPosition};
use sim_core::{BattlePhase, CombatRoom};
use std::time::Duration;

pub(super) async fn placement(fixture: &Fixture, server: &Server) -> Result<(String, Socket)> {
    let token = server.guest().await?;
    let db = DbReactor::open(fixture.0.join("test.db"), None)?;
    let pose = SavedPosition {
        space: SpaceId::Exterior,
        pos: CombatRoom::default().mobs()[0].pos,
        yaw_mrad: 1571,
        attuned: 3,
        mounted: false,
    };
    db.save_positions(vec![(AccountId(1), CharId(1), pose, 0)])
        .await?;
    db.close().await?;
    let mut socket = server.socket(&token).await?;
    join(&mut socket).await?;
    send(&mut socket, 2, Intent::ChallengeMob(0)).await?;
    assert_eq!(
        next_battle(&mut socket).await?.phase,
        BattlePhase::Placement
    );
    Ok((token, socket))
}

pub(super) async fn next_battle(socket: &mut Socket) -> Result<BattleSnapshot> {
    tokio::time::timeout(Duration::from_secs(3), async {
        while let Some(frame) = socket.next().await {
            match proto::decode_world_server(&frame?.into_data())? {
                Frame::BattleUpdate(Some(snapshot)) => return Ok(snapshot),
                Frame::Rejected { reason, .. } => {
                    return Err::<_, Box<dyn std::error::Error>>(reason.into());
                }
                _ => {}
            }
        }
        Err("closed before battle".into())
    })
    .await?
}

pub(super) async fn signal(server: &mut Server, socket: &mut Socket, name: &str) -> Result {
    begin_signal(server, name)?;
    finish(server, socket).await
}

fn begin_signal(server: &Server, name: &str) -> Result {
    let status = std::process::Command::new("kill")
        .arg(name)
        .arg(server.child.id().to_string())
        .status()?;
    assert!(status.success());
    Ok(())
}

async fn finish(server: &mut Server, socket: &mut Socket) -> Result {
    closed(socket).await?;
    let mut timer = tokio::time::interval(Duration::from_millis(10));
    let exit = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            if let Some(exit) = server.child.try_wait()? {
                return Ok::<_, std::io::Error>(exit);
            }
            timer.tick().await;
        }
    })
    .await??;
    assert!(exit.success(), "drain failed: {exit}");
    Ok(())
}

#[tokio::test]
async fn drain_exposes_health_and_rejects_admissions_while_sqlite_is_busy() -> Result {
    let fixture = Fixture::new()?;
    let mut app = fixture.start(true)?;
    let (token, mut socket) = placement(&fixture, &app).await?;
    let lock = rusqlite::Connection::open(fixture.0.join("test.db"))?;
    lock.execute_batch("BEGIN IMMEDIATE")?;
    begin_signal(&app, "-TERM")?;
    let health = tokio::time::timeout(Duration::from_secs(3), async {
        let mut ticks = tokio::time::interval(Duration::from_millis(10));
        loop {
            ticks.tick().await;
            let reply = app.json("/health", "", None).await?;
            if reply["draining"] == true {
                return Ok::<_, Box<dyn std::error::Error>>(reply);
            }
        }
    })
    .await??;
    assert_eq!(health["status"], "draining");
    assert_eq!(app.http("/api/spells", "", None).await?.status(), 503);
    assert_eq!(
        app.http("/api/auth/guest", "", Some(serde_json::json!({})))
            .await?
            .status(),
        503
    );
    assert!(app.socket(&token).await.is_err());
    assert!(app.child.try_wait()?.is_none());
    lock.execute_batch("ROLLBACK")?;
    finish(&mut app, &mut socket).await?;
    let db = DbReactor::open(fixture.0.join("test.db"), None)?;
    assert_eq!(db.active_battles().await?.len(), 1);
    assert!(db.position(AccountId(1), CharId(1)).await?.is_some());
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn sigterm_saves_live_turn_and_sigint_drains_retreat_without_resurrection() -> Result {
    let fixture = Fixture::new()?;
    let mut app = fixture.start(true)?;
    let (token, mut socket) = placement(&fixture, &app).await?;
    send(&mut socket, 3, Intent::CombatReady).await?;
    let mut turn = next_battle(&mut socket).await?;
    assert_eq!(turn.phase, BattlePhase::Active);
    turn.events.clear();
    signal(&mut app, &mut socket, "-TERM").await?;
    let db = DbReactor::open(fixture.0.join("test.db"), None)?;
    let rows = db.active_battles().await?;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].0.key.battle_id, turn.battle_id);
    assert_eq!(rows[0].0.seats, [(CharId(1), AccountId(1))]);
    assert_eq!(
        db.position(AccountId(1), CharId(1))
            .await?
            .ok_or("lost pose")?
            .attuned,
        3
    );
    db.close().await?;

    let mut app = fixture.start(true)?;
    let mut socket = app.socket(&token).await?;
    let Frame::Welcome { battle, mobs, .. } = join(&mut socket).await? else {
        return Err("welcome".into());
    };
    assert_eq!(battle, Some(turn));
    assert!(mobs[0].in_combat);
    send(&mut socket, 2, Intent::CombatRetreat).await?;
    tokio::time::timeout(Duration::from_secs(3), async {
        while let Some(msg) = socket.next().await {
            if proto::decode_world_server(&msg?.into_data())? == Frame::BattleUpdate(None) {
                return Ok::<_, Box<dyn std::error::Error>>(());
            }
        }
        Err("lost retreat".into())
    })
    .await??;
    signal(&mut app, &mut socket, "-INT").await?;
    let db = DbReactor::open(fixture.0.join("test.db"), None)?;
    assert_eq!(db.active_battles().await?, []);
    db.close().await?;
    Ok(())
}

#[tokio::test]
async fn acknowledged_placement_survives_abrupt_exit_before_periodic_checkpoint() -> Result {
    let fixture = Fixture::new()?;
    let mut app = fixture.start(false)?;
    let (token, _socket) = placement(&fixture, &app).await?;
    app.child.kill()?;
    app.child.wait()?;
    let app = fixture.start(false)?;
    let mut socket = app.socket(&token).await?;
    let Frame::Welcome {
        battle: Some(battle),
        ..
    } = join(&mut socket).await?
    else {
        return Err("missing recovered placement".into());
    };
    assert_eq!(battle.phase, BattlePhase::Placement);
    send(&mut socket, 2, Intent::CombatReady).await?;
    assert_eq!(next_battle(&mut socket).await?.phase, BattlePhase::Active);
    Ok(())
}
