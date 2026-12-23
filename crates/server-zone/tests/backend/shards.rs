//! Real sockets, deterministic roster seeds, real SQLite and the production router.
use super::support::{Fixture, Result, Server, Socket, closed, join, send};
use futures_util::StreamExt;
use kernel::{AccountId, CharId, RegionId, SpaceId};
use proto::{WorldClientIntent as Intent, WorldServerEnvelope as Frame};
use server_db::{DbReactor, SavedPosition};
use sim_core::{BELFRY_DUNGEON, RoomView, WorldPeerState};
use tokio::time::{Duration, timeout};

async fn heroes(n: u64) -> Result<(Fixture, Server, Vec<String>)> {
    let fixture = Fixture::new()?;
    let app = fixture.start_with(false, &[("SOLVANE_REGION", "eu-west")])?;
    let mut tokens = vec![];
    for _ in 0..n {
        tokens.push(app.guest().await?);
    }
    drop(app);
    let db = DbReactor::open(fixture.0.join("test.db"), None)?;
    for i in 1..=n {
        db.story_action(AccountId(i), CharId(i), move |h| {
            h.level = 9;
            for flag in [
                "dawnbreak_board_skiff",
                "quest_done:Q1.3",
                "quest_done:Q2.2",
                "quest_done:Q2.4",
                "belfry_cleared",
                "quest_done:Q3.1",
            ] {
                h.milestones.insert(flag.into(), 1);
            }
            h.inventory.insert("key_bell_belfry".into(), 2);
            h.inventory
                .insert("mat_ley_herb".into(), u32::try_from(i).unwrap_or_default());
            Ok(())
        })
        .await?;
        let point = SavedPosition {
            space: SpaceId::Exterior,
            pos: sim_core::BELFRY_GATE_POS,
            yaw_mrad: 10,
            attuned: 7,
            mounted: false,
        };
        db.save_positions(vec![(AccountId(i), CharId(i), point, 0)])
            .await?;
    }
    db.close().await?;
    let app = fixture.start_with(false, &[("SOLVANE_REGION", "eu-west")])?;
    Ok((fixture, app, tokens))
}

async fn seat(app: &Server, token: &str, id: u64) -> Result<Socket> {
    let mut socket = app.socket(token).await?;
    let Frame::Welcome {
        char_id,
        satchel,
        players,
        ..
    } = join(&mut socket).await?
    else {
        return Err("welcome".into());
    };
    assert_eq!(char_id, CharId(id));
    assert_eq!(players[0].char_id, char_id);
    assert_eq!(u64::from(satchel[0]), id);
    Ok(socket)
}

async fn next(s: &mut Socket, accept: impl Fn(&Frame) -> bool) -> Result<Frame> {
    timeout(Duration::from_secs(3), async {
        loop {
            let message = s.next().await.ok_or("lost socket")??;
            if !message.is_binary() {
                return Err("unexpected close".into());
            }
            let frame = proto::decode_world_server(&message.into_data())?;
            if let Frame::Rejected { seq, reason } = &frame {
                return Err(format!("rejected {seq} {reason}").into());
            }
            if accept(&frame) {
                return Ok(frame);
            }
        }
    })
    .await?
}

async fn snapshot(s: &mut Socket, seq: u64, id: u64) -> Result<Vec<WorldPeerState>> {
    let Frame::Snapshot {
        players, satchel, ..
    } = next(
        s,
        |f| matches!(f,Frame::Snapshot{last_seq,..} if *last_seq>=seq),
    )
    .await?
    else {
        return Err("snapshot".into());
    };
    assert_eq!(players[0].char_id, CharId(id));
    let ids = players
        .iter()
        .map(|p| p.char_id)
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(ids.len(), players.len());
    assert_eq!(u64::from(satchel[0]), id);
    Ok(players)
}

async fn journey(s: &mut Socket, id: u64, clockwise: bool) -> Result {
    let (a, b) = if clockwise {
        (RegionId::Solmere, RegionId::Aethelwood)
    } else {
        (RegionId::Aethelwood, RegionId::Solmere)
    };
    let route = [
        Intent::WarpWaystone(a),
        Intent::WarpWaystone(b),
        Intent::WarpWaystone(RegionId::Valdoria),
        Intent::TravelDawnbreak { to_mainland: false },
        Intent::TravelDawnbreak { to_mainland: true },
    ];
    for (i, action) in route.into_iter().enumerate() {
        let seq = 2 + u64::try_from(i)? * 2;
        send(s, seq, action).await?;
        // Do not wait for the transfer. Ping must follow the seat into the new queue.
        send(s, seq + 1, Intent::Ping { client_ms: seq }).await?;
        next(s, |f| matches!(f,Frame::Pong{client_ms} if *client_ms==seq)).await?;
        let players = snapshot(s, seq + 1, id).await?;
        if i == 3 {
            assert_eq!(players[0].space, SpaceId::Dawnbreak);
        } else {
            assert_eq!(players[0].space, SpaceId::Exterior);
            assert_eq!(
                players[0].region,
                [
                    a,
                    b,
                    RegionId::Valdoria,
                    RegionId::Valdoria,
                    RegionId::Valdoria
                ][i]
            );
        }
    }
    Ok(())
}

#[tokio::test]
async fn concurrent_zone_transfers_keep_their_own_inventory_epoch_and_ordered_input() -> Result {
    let (fixture, app, tokens) = heroes(2).await?;
    let (mut a, mut b) = tokio::try_join!(seat(&app, &tokens[0], 1), seat(&app, &tokens[1], 2))?;
    tokio::try_join!(journey(&mut a, 1, true), journey(&mut b, 2, false))?;
    let health = app.json("/health", "", None).await?;
    assert_eq!(health["field_shards"], 4);
    assert_eq!(health["shard_handoffs"], 10);
    let mut replacement = seat(&app, &tokens[0], 1).await?;
    closed(&mut a).await?;
    let players = snapshot(&mut replacement, 1, 1).await?;
    assert_eq!(players.iter().filter(|p| p.char_id == CharId(2)).count(), 1);
    let db = rusqlite::Connection::open_with_flags(
        fixture.0.join("test.db"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )?;
    let (count, active, epochs): (u64, u64, u64) = db.query_row(
        "SELECT COUNT(*),SUM(shard=1 AND prepared=0),SUM(epoch) FROM character_lease",
        [],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )?;
    assert_eq!((count, active, epochs), (2, 2, 0));
    assert_eq!(
        db.query_row("SELECT COUNT(*) FROM travel_receipt", [], |r| r
            .get::<_, usize>(0))?,
        10
    );
    drop(db);
    drop(app);
    let restored = fixture.start_with(false, &[("SOLVANE_REGION", "eu-west")])?;
    let mut rejoined = seat(&restored, &tokens[1], 2).await?;
    let live = snapshot(&mut rejoined, 1, 2).await?;
    assert_eq!(live[0].pos, players[0].pos);
    println!(
        "10 concurrent crossings, 10 unique receipts, 2 committed seats, one replacement and restart"
    );
    Ok(())
}

async fn board(s: &mut Socket) -> Result<kernel::MatchId> {
    let Frame::BattleUpdate(Some(view)) =
        next(s, |f| matches!(f, Frame::BattleUpdate(Some(_)))).await?
    else {
        return Err("placement".into());
    };
    Ok(view.battle_id)
}

async fn floor(s: &mut Socket) -> Result<RoomView> {
    let Frame::Dungeon(Some(view)) = next(s, |f| matches!(f, Frame::Dungeon(Some(_)))).await?
    else {
        return Err("floor".into());
    };
    Ok(view)
}

async fn enter(s: &mut Socket) -> Result<RoomView> {
    send(
        s,
        2,
        Intent::Descend {
            mob: BELFRY_DUNGEON,
            tier: 1,
        },
    )
    .await?;
    board(s).await?;
    send(s, 3, Intent::CombatReady).await?;
    floor(s).await
}

#[tokio::test]
async fn two_private_runs_have_separate_motion_receipts_and_exit_routes() -> Result {
    let (fixture, app, tokens) = heroes(3).await?;
    let (mut a, mut b, mut outside) = tokio::try_join!(
        seat(&app, &tokens[0], 1),
        seat(&app, &tokens[1], 2),
        seat(&app, &tokens[2], 3)
    )?;
    let (left, right) = tokio::try_join!(enter(&mut a), enter(&mut b))?;
    assert_ne!(left.run, right.run);
    assert_eq!(app.json("/health", "", None).await?["dungeon_shards"], 2);
    let (first, second) = tokio::try_join!(snapshot(&mut a, 3, 1), snapshot(&mut b, 3, 2))?;
    assert_eq!((first.len(), second.len()), (1, 1));
    send(&mut outside, 2, Intent::Ping { client_ms: 3 }).await?;
    assert!(
        snapshot(&mut outside, 2, 3)
            .await?
            .iter()
            .all(|p| p.char_id.0 > 2)
    );
    send(&mut a, 4, Intent::CombatRetreat).await?;
    next(&mut a, |f| matches!(f, Frame::BattleUpdate(None))).await?;
    let back = snapshot(&mut a, 4, 1).await?;
    assert!(back.iter().any(|p| p.char_id == CharId(3)));
    assert_eq!(snapshot(&mut b, 3, 2).await?.len(), 1);
    drop(app);
    let restored = fixture.start_with(false, &[("SOLVANE_REGION", "eu-west")])?;
    let mut private = seat(&restored, &tokens[1], 2).await?;
    assert_eq!(floor(&mut private).await?.run, right.run);
    let mut public = seat(&restored, &tokens[0], 1).await?;
    assert!(
        snapshot(&mut public, 1, 1)
            .await?
            .iter()
            .all(|p| p.char_id != CharId(2))
    );
    send(&mut private, 2, Intent::CombatRetreat).await?;
    next(&mut private, |f| matches!(f, Frame::BattleUpdate(None))).await?;
    let reunited = snapshot(&mut private, 2, 2).await?;
    assert!(reunited.iter().any(|p| p.char_id == CharId(1)));
    assert_eq!(
        restored.json("/health", "", None).await?["shard_handoffs"],
        1
    );
    println!("Two paid runs isolated, exits restored both field seats across SIGTERM");
    Ok(())
}

#[tokio::test]
async fn party_seats_travel_together_and_reconnect_in_one_private_world() -> Result {
    let (_fixture, app, tokens) = heroes(3).await?;
    let mut host = seat(&app, &tokens[0], 1).await?;
    let mut ally = seat(&app, &tokens[1], 2).await?;
    let mut outside = seat(&app, &tokens[2], 3).await?;
    send(
        &mut host,
        2,
        Intent::Descend {
            mob: BELFRY_DUNGEON,
            tier: 1,
        },
    )
    .await?;
    let battle = board(&mut host).await?;
    send(&mut ally, 2, Intent::JoinDungeon(CharId(1))).await?;
    for turn in 1..=2 {
        assert_eq!(board(&mut host).await?, battle);
        assert_eq!(board(&mut ally).await?, battle);
        send(
            if turn == 1 { &mut host } else { &mut ally },
            3,
            Intent::CombatReady,
        )
        .await?;
    }
    let run = floor(&mut host).await?.run;
    assert_eq!(floor(&mut ally).await?.run, run);
    let mut renewed = seat(&app, &tokens[1], 2).await?;
    closed(&mut ally).await?;
    assert_eq!(floor(&mut renewed).await?.run, run);
    let inside = snapshot(&mut renewed, 1, 2).await?;
    assert_eq!(inside.len(), 2);
    assert_eq!(inside[1].char_id, CharId(1));
    send(&mut outside, 2, Intent::Ping { client_ms: 4 }).await?;
    assert!(
        snapshot(&mut outside, 2, 3)
            .await?
            .iter()
            .all(|p| p.char_id.0 > 2)
    );
    assert_eq!(app.json("/health", "", None).await?["shard_handoffs"], 2);
    Ok(())
}

#[tokio::test]
async fn a_blocked_field_commit_cannot_starve_the_private_actor() -> Result {
    let (fixture, app, tokens) = heroes(2).await?;
    let mut field = seat(&app, &tokens[0], 1).await?;
    let mut private = seat(&app, &tokens[1], 2).await?;
    enter(&mut private).await?;
    let db = rusqlite::Connection::open(fixture.0.join("test.db"))?;
    db.execute_batch("BEGIN IMMEDIATE")?;
    send(&mut field, 2, Intent::WarpWaystone(RegionId::Solmere)).await?;
    timeout(Duration::from_secs(2), async {
        let mut timer = tokio::time::interval(Duration::from_millis(20));
        while app.json("/health", "", None).await?["db"]["queued_writes"] == 0 {
            timer.tick().await;
        }
        Ok::<_, Box<dyn std::error::Error>>(())
    })
    .await??;
    send(&mut private, 4, Intent::Ping { client_ms: 88 }).await?;
    next(&mut private, |f| matches!(f, Frame::Pong { client_ms: 88 })).await?;
    assert_eq!(snapshot(&mut private, 4, 2).await?.len(), 1);
    db.execute_batch("ROLLBACK")?;
    assert_eq!(
        snapshot(&mut field, 2, 1).await?[0].region,
        RegionId::Solmere
    );
    Ok(())
}
